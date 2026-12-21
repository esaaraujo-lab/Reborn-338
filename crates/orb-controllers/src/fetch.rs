//! Downloading the index and the maps from GitHub, with an on-disk
//! cache for offline use (native only, the `fetch` feature).
//!
//! The flow the app runs when a device is plugged in: [`load_index`]
//! (fresh from GitHub when online, the cached copy when not),
//! [`crate::identify`] the port name, [`load_map`] for that entry
//! only (hash-verified against the index before it is cached or
//! applied). A new controller in the repository's `controllers/`
//! folder is recognized by every installed app on the next refresh —
//! the program never changes.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::{ControllerMap, INDEX_URLS, Index, IndexEntry, MapError};

/// The URLs to try for one repository file, in the same order the
/// radio/collection downloads use (`orb_ui::collection::download_urls`):
/// a commit ref (7 to 40 hex digits) tries the jsDelivr CDN mirror
/// first, raw GitHub as fallback (Elton, 15/12); a branch ref (the
/// controllers index at `main`) tries raw GitHub first, jsDelivr as
/// fallback, because jsDelivr caches a branch for up to 12 hours and
/// a stale index served with a 200 hides a just-published map
/// (21/12/2026). A non-GitHub URL (the tests' local server) is tried
/// as itself.
fn mirror_urls(url: &str) -> Vec<String> {
    if let Some(rest) = url.strip_prefix("https://raw.githubusercontent.com/")
        && let Some((owner, rest)) = rest.split_once('/')
        && let Some((repo, rest)) = rest.split_once('/')
        && let Some((reference, path)) = rest.split_once('/')
    {
        let cdn = format!("https://cdn.jsdelivr.net/gh/{owner}/{repo}@{reference}/{path}");
        let is_commit =
            (7..=40).contains(&reference.len()) && reference.bytes().all(|b| b.is_ascii_hexdigit());
        return if is_commit {
            vec![cdn, url.to_string()]
        } else {
            vec![url.to_string(), cdn]
        };
    }
    vec![url.to_string()]
}

/// GET with the mirror order above and two attempts on each URL;
/// returns the URL that answered (maps resolve relative to it, so a
/// jsDelivr index downloads its maps from jsDelivr too).
fn get(url: &str) -> Result<(String, Vec<u8>), MapError> {
    let config = ureq::Agent::config_builder()
        .timeout_connect(Some(std::time::Duration::from_secs(10)))
        .timeout_global(Some(std::time::Duration::from_secs(60)))
        .build();
    let agent = ureq::Agent::new_with_config(config);
    let mut last = MapError(format!("GET {url}: no attempt"));
    for (i, candidate) in mirror_urls(url).iter().enumerate() {
        for attempt in 0..2 {
            if i + attempt > 0 {
                std::thread::sleep(std::time::Duration::from_millis(
                    400 * (i + attempt) as u64,
                ));
            }
            match agent.get(candidate.as_str()).call() {
                Ok(mut resp) => match resp.body_mut().read_to_vec() {
                    Ok(bytes) => return Ok((candidate.clone(), bytes)),
                    Err(e) => last = MapError(format!("GET {candidate}: {e}")),
                },
                Err(e) => last = MapError(format!("GET {candidate}: {e}")),
            }
        }
    }
    Err(last)
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The library: where the index came from and where maps cache.
pub struct Library {
    /// The index URL that answered (maps resolve relative to it), or
    /// the first known URL when everything came from cache.
    index_url: String,
    cache_dir: PathBuf,
    pub index: Index,
}

impl Library {
    /// Load the index: try each known URL, cache the first that
    /// answers; when none answers (offline), use the cached index.
    /// `urls` is [`INDEX_URLS`] in the app; tests point it at a local
    /// server.
    pub fn load(cache_dir: &Path, urls: &[&str]) -> Result<Self, MapError> {
        std::fs::create_dir_all(cache_dir)
            .map_err(|e| MapError(format!("cache dir {}: {e}", cache_dir.display())))?;
        let cached = cache_dir.join("index.json");
        let mut last_err = None;
        for url in urls {
            match get(url).and_then(|(answered, bytes)| {
                let text = String::from_utf8(bytes.clone())
                    .map_err(|e| MapError(format!("index is not UTF-8: {e}")))?;
                Index::from_json(&text).map(|index| (answered, bytes, index))
            }) {
                Ok((answered, bytes, index)) => {
                    // Best effort: a read-only cache must not block use.
                    let _ = std::fs::write(&cached, &bytes);
                    return Ok(Self {
                        index_url: answered,
                        cache_dir: cache_dir.to_path_buf(),
                        index,
                    });
                }
                Err(e) => last_err = Some(e),
            }
        }
        let text = std::fs::read_to_string(&cached).map_err(|_| {
            last_err.unwrap_or_else(|| MapError("no index URL and no cache".into()))
        })?;
        Ok(Self {
            index_url: urls.first().copied().unwrap_or_default().to_string(),
            cache_dir: cache_dir.to_path_buf(),
            index: Index::from_json(&text)?,
        })
    }

    /// The map for one index entry: the cached file when its hash
    /// still matches the index, else a fresh download (verified
    /// before caching). Offline with a stale cache is an error the
    /// caller shows — the generic path keeps the device usable.
    pub fn load_map(&self, entry: &IndexEntry) -> Result<ControllerMap, MapError> {
        let cached = self.cache_dir.join(format!("{}.json", entry.id));
        if let Ok(bytes) = std::fs::read(&cached)
            && sha256_hex(&bytes) == entry.sha256
        {
            return ControllerMap::from_json(&String::from_utf8_lossy(&bytes));
        }
        let base = self
            .index_url
            .rsplit_once('/')
            .map(|(dir, _)| dir)
            .unwrap_or_default();
        let url = format!("{base}/{}", entry.file);
        let (_, bytes) = get(&url)?;
        let hash = sha256_hex(&bytes);
        if hash != entry.sha256 {
            return Err(MapError(format!(
                "{}: downloaded map hash {hash} does not match the index {}",
                entry.id, entry.sha256
            )));
        }
        let map = ControllerMap::from_json(&String::from_utf8_lossy(&bytes))?;
        if map.id != entry.id {
            return Err(MapError(format!(
                "index entry {} downloaded map {}",
                entry.id, map.id
            )));
        }
        let _ = std::fs::write(&cached, &bytes);
        Ok(map)
    }
}

/// The default load: the GitHub index URLs, the caller's cache dir.
pub fn load_default(cache_dir: &Path) -> Result<Library, MapError> {
    Library::load(cache_dir, INDEX_URLS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    const MAP: &str = r#"{
        "format": "reborn-controller-map", "version": 1,
        "id": "test-pad", "name": "Test Pad", "manufacturer": "Test",
        "model": "Pad", "kind": "controller",
        "match": {"port_patterns": ["test pad"]},
        "source": {"name": "test", "url": "https://example.invalid",
                   "license": "GPL-3.0-only", "credit": "test",
                   "confidence": "community"},
        "controls": [
            {"id": "play_a", "label": "PLAY", "type": "button",
             "midi": {"type": "note", "channel": 1, "number": 18},
             "target": {"function": "transport.play_toggle", "instance": "a"}}
        ]
    }"#;

    /// A one-shot HTTP server on localhost serving the index and the
    /// map (the GitHub raw layout), so the download path is tested
    /// without the network.
    fn serve(index: String) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut sock, _) = listener.accept().unwrap();
                let mut req = [0u8; 1024];
                let n = sock.read(&mut req).unwrap();
                let req = String::from_utf8_lossy(&req[..n]);
                let body = if req.contains("index.json") {
                    index.as_str()
                } else {
                    MAP
                };
                let _ = write!(
                    sock,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
            }
        });
        format!("http://{addr}/controllers/index.json")
    }

    #[test]
    fn mirror_urls_put_jsdelivr_first_and_raw_as_fallback() {
        // A branch ref (the controllers index at main): raw first, so
        // a just-published index is not hidden by jsDelivr's branch
        // cache; the CDN stays as fallback.
        assert_eq!(
            mirror_urls(
                "https://raw.githubusercontent.com/esaaraujo-lab/Reborn-338/main/controllers/index.json"
            ),
            vec![
                concat!(
                    "https://raw.githubusercontent.com/esaaraujo-lab/",
                    "Reborn-338/main/controllers/index.json"
                )
                .to_string(),
                concat!(
                    "https://cdn.jsdelivr.net/gh/esaaraujo-lab/",
                    "Reborn-338@main/controllers/index.json"
                )
                .to_string(),
            ]
        );
        // A map file under the index mirrors the same way.
        assert_eq!(
            mirror_urls("https://raw.githubusercontent.com/o/r/main/controllers/maps/x.json")[0],
            "https://raw.githubusercontent.com/o/r/main/controllers/maps/x.json"
        );
        // A commit ref is immutable: CDN first, raw as fallback.
        assert_eq!(
            mirror_urls("https://raw.githubusercontent.com/o/r/20cc7ec/controllers/maps/x.json"),
            vec![
                "https://cdn.jsdelivr.net/gh/o/r@20cc7ec/controllers/maps/x.json".to_string(),
                "https://raw.githubusercontent.com/o/r/20cc7ec/controllers/maps/x.json".to_string(),
            ]
        );
        // Anything else (local test server) is tried as itself.
        assert_eq!(
            mirror_urls("http://127.0.0.1:1/index.json"),
            vec!["http://127.0.0.1:1/index.json".to_string()]
        );
    }

    #[test]
    fn download_recognize_cache_and_offline() {
        let index = format!(
            r#"{{"format": "reborn-controller-index", "version": 1, "maps": [
                {{"id": "test-pad", "name": "Test Pad", "manufacturer": "Test",
                  "model": "Pad", "kind": "controller",
                  "port_patterns": ["test pad"], "file": "maps/test-pad.json",
                  "sha256": "{}", "controls": 1, "confidence": "community"}}
            ]}}"#,
            sha256_hex(MAP.as_bytes())
        );
        let url = serve(index);
        let cache =
            std::env::temp_dir().join(format!("orb-controllers-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&cache);

        let lib = Library::load(&cache, &[&url]).unwrap();
        let entry = crate::identify(&lib.index, "Test Pad MIDI 1").unwrap();
        let map = lib.load_map(entry).unwrap();
        assert_eq!(map.id, "test-pad");
        assert!(cache.join("index.json").exists());
        assert!(cache.join("test-pad.json").exists());

        // Offline: a dead URL falls back to the cached index and map.
        let lib = Library::load(&cache, &["http://127.0.0.1:1/index.json"]).unwrap();
        let entry = crate::identify(&lib.index, "test pad").unwrap();
        assert_eq!(lib.load_map(entry).unwrap().id, "test-pad");

        // Unknown device: no entry, the generic path (not an error).
        assert!(crate::identify(&lib.index, "Mystery Keys").is_none());
        let _ = std::fs::remove_dir_all(&cache);
    }
}
