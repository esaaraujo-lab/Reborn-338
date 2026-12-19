"""Tests of tools/build_site.py: /usr/bin/python3 -m unittest tools/build_site_test.py
(the detection's test is `node site/detect_test.js`)."""
import json
import os
import re
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build_site  # noqa: E402

TAG = "v2026.1117.1748"


class Names(unittest.TestCase):
    def test_names_are_the_release_assets(self):
        # the 11 files of scripts/release-assets.sh (universal dmg/setup/linux), read from the script
        sh = open(os.path.join(build_site.ROOT, "scripts", "release-assets.sh")).read()
        expected = set()
        for m in re.finditer(r'^\s+"([^"]+)"$', sh, re.M):
            name = m.group(1).replace("$p", "OpenRB-338-$version")
            expected.add(name.replace("$version", "2026.1218.0000"))
        ours = {a["name"] for a in build_site.assets("2026.1218.0000") if a["name"] != "SHA256SUMS.txt"}
        self.assertEqual(ours, expected)
        self.assertEqual(len(expected), 11)


class UniversalPanels(unittest.TestCase):
    def test_one_universal_button_per_system(self):
        # one universal installer for x64 and ARM64: the panel shows it once, under a
        # single "x64 and ARM64" group, not one button per architecture for the same file
        page = build_site.panels("v2026.1218.1840", build_site.assets("2026.1218.1840"))
        self.assertEqual(page.count("universal-setup.exe"), 1)
        self.assertEqual(page.count("universal-apple-darwin.dmg"), 1)
        self.assertEqual(page.count("universal-linux.sh"), 1)
        self.assertEqual(page.count('data-arch="universal"'), 3)
        self.assertNotIn('data-arch="x64"', page)
        self.assertNotIn('data-arch="arm64"', page)
        self.assertIn("<h4>x64 and ARM64</h4>", page)


class Rolling(unittest.TestCase):
    # the rolling release's assets as of 2026-12-06: macOS and Linux at 1732, Windows at
    # 1733, plus an -experimental twin that must not shadow the plain package
    ASSETS = [
        {"name": "Rebirth-2026.1206.1732-x86_64-apple-darwin.tar.gz", "size": 49922629},
        {"name": "Rebirth-2026.1206.1732-aarch64-apple-darwin.tar.gz", "size": 48819662},
        {"name": "Rebirth-2026.1206.1732-x86_64-unknown-linux-gnu.tar.gz", "size": 31496039},
        {"name": "Rebirth-2026.1206.1732-aarch64-unknown-linux-gnu.tar.gz", "size": 30263703},
        {"name": "Rebirth-2026.1206.1732-x86_64-unknown-linux-gnu-experimental.tar.gz",
         "size": 31903154},
        {"name": "Rebirth-2026.1206.1733-x86_64-pc-windows-msvc.zip", "size": 34284173},
    ]

    def test_rolling_release_has_linux(self):
        version, items = build_site.rolling_version_items(self.ASSETS)
        self.assertEqual(version, "2026.1206.1733")
        by_id = {a["id"]: a for a in items}
        self.assertEqual(by_id["linux-x64-tar"]["name"],
                         "Rebirth-2026.1206.1732-x86_64-unknown-linux-gnu.tar.gz")
        self.assertEqual(by_id["linux-arm64-tar"]["name"],
                         "Rebirth-2026.1206.1732-aarch64-unknown-linux-gnu.tar.gz")
        # the -experimental twin is a different triple and does not replace the plain one
        self.assertNotIn("experimental", by_id["linux-x64-tar"]["name"])
        # the header version is the newest batch; each asset keeps its own version
        self.assertEqual(by_id["mac-x64-tar"]["version"], "2026.1206.1732")
        self.assertEqual(by_id["windows-x64-zip"]["version"], "2026.1206.1733")
        # the Linux panel renders, with both arch groups, and the list names Linux
        page = build_site.panels("standalone-latest", items)
        self.assertIn('<div class="os" id="os-linux" data-os="linux">', page)
        self.assertIn('data-arch="x64"', page)
        self.assertIn('data-arch="arm64"', page)
        rows = build_site.rows(items, "standalone-latest")
        self.assertEqual(rows.count('<use href="#i-linux"/>'), 2)
        self.assertIn("standalone, .tar.gz, 2026.1206.1732", rows)


class Build(unittest.TestCase):
    def test_build(self):
        with tempfile.TemporaryDirectory() as d:
            out = os.path.join(d, "site")
            build_site.main(["--tag", TAG, "--out", out])
            page = open(os.path.join(out, "index.html"), encoding="utf-8").read()
            self.assertNotIn("{{", page)
            # what a search engine and a link preview read
            site = build_site.SITE_URL
            self.assertIn(f'<link rel="canonical" href="{site}">', page)
            self.assertIn(f'<meta property="og:image" content="{site}img/og.jpg">', page)
            self.assertEqual(page.count("<h1"), 1)
            # the visitor counter (GoatCounter), as given by its dashboard
            self.assertIn('<script data-goatcounter="https://openrb338.goatcounter.com/count"\n'
                          '        async src="https://gc.zgo.at/count.js"></script>', page)
            self.assertLessEqual(len(build_site.DESCRIPTION), 160)
            ld = re.search(r'<script type="application/ld\+json">(.*?)</script>', page, re.S)
            self.assertEqual(json.loads(ld.group(1))["softwareVersion"], TAG[1:])
            self.assertIn(f"<loc>{site}</loc>", open(os.path.join(out, "sitemap.xml")).read())
            self.assertIn(f"releases/download/{TAG}/OpenRB-338-{TAG[1:]}-x64-setup.exe", page)
            for f in ("style.css", "app.js", "detect.js", "img/standalone.webp",
                      "img/plugin.webp", "img/logo.svg", "img/plate.webp", "img/og.jpg",
                      "fonts/Inter-Bold.woff", ".nojekyll", "schema/song-v1.json",
                      "schema/pattern-v1.json"):
                self.assertTrue(os.path.exists(os.path.join(out, f)), f)

    def test_live_pa_build(self):
        # --live copies the Live PA web app's build to OUT/live/ and
        # redirects the old DJ app's route OUT/live-pa/ to it (D-LIVE-1)
        with tempfile.TemporaryDirectory() as d:
            live = os.path.join(d, "live")
            os.makedirs(os.path.join(live, "pkg"))
            for rel, text in (("index.html", "<html>Live PA</html>"),
                              ("pkg/orb_live.js", "// live"),
                              ("orb_worklet.wasm", "wasm")):
                with open(os.path.join(live, rel), "w") as f:
                    f.write(text)
            out = os.path.join(d, "site")
            build_site.main(["--tag", TAG, "--out", out, "--live", live])
            for f in ("live/index.html", "live/pkg/orb_live.js",
                      "live/orb_worklet.wasm", "live-pa/index.html"):
                self.assertTrue(os.path.exists(os.path.join(out, f)), f)
            self.assertIn("Live PA",
                          open(os.path.join(out, "live", "index.html")).read())
            redirect = open(os.path.join(out, "live-pa", "index.html")).read()
            self.assertIn('content="0; url=../live/"', redirect)
            self.assertIn('<link rel="canonical" href="../live/">', redirect)
            self.assertIn("the Live PA", redirect)
            # without --live there is no live/ folder and no live-pa/ folder
            out2 = os.path.join(d, "site2")
            build_site.main(["--tag", TAG, "--out", out2])
            self.assertFalse(os.path.exists(os.path.join(out2, "live")))
            self.assertFalse(os.path.exists(os.path.join(out2, "live-pa")))

    def test_sizes_and_formats(self):
        sizes = {a["name"]: 13859023 for a in build_site.assets(TAG[1:])}
        page, _ = build_site.render("{{PANELS}}{{ALL_LIST}}{{MODS_BUTTON}}", TAG, sizes)
        # the list has every asset of the release, each system's with its mark
        self.assertEqual(page.count('<li>'), 15)  # TAG antiga: DMG por arch
        for os_, n in (("mac", 4), ("windows", 4), ("linux", 6)):
            self.assertEqual(page.count(f'<li><svg class="osi" aria-hidden="true" width="16" '
                                        f'height="16"><use href="#i-{os_}"/>'), n)
        for text in (".dmg, 13.9 MB", ".exe, 13.9 MB", "AppImage, 13.9 MB",
                     ".tar.gz, 13.9 MB", "portable archive, .zip, 13.9 MB",
                     build_site.MODS_ZIP):
            self.assertIn(text, page)
        self.assertEqual(build_site.size_text(1640), "2 kB")
        self.assertEqual(build_site.size_text(950_000_000), "950 MB")
        del sizes["SHA256SUMS.txt"]
        with self.assertRaises(SystemExit):
            build_site.render("{{PANELS}}", TAG, sizes)

    def test_bad_tag(self):
        with self.assertRaises(SystemExit):
            build_site.main(["--tag", "v1", "--out", "/nonexistent/x"])


if __name__ == "__main__":
    unittest.main()
