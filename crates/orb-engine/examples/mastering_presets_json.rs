//! Gera os arquivos da biblioteca online de presets de masterização
//! (Elton, 14/12): os 14 presets de estilo embutidos como JSON + o
//! `mastering/index.json`, para o repositório `reborn-338-samples`.
//!
//! Uso: `cargo run -p orb-engine --example mastering_presets_json -- <dir>`
//! escreve `<dir>/mastering/presets/<id>.json` e `<dir>/mastering/index.json`.
//! Os nomes gerados são os dos presets embutidos de propósito: no app, o
//! remoto com o mesmo nome substitui o embutido (override), então
//! republicar este índice atualiza os presets de estilo de todo app
//! instalado. Preset novo: acrescentar o arquivo e a entrada no índice do
//! repositório (SHA-256 + tamanho) — nenhum app muda. O nome tem no
//! máximo 64 bytes (o limite do chunk `MBUS` da música).

use orb_engine::mastering::MasterBusSettings;
use sha2::{Digest, Sha256};

fn slug(name: &str) -> String {
    name.to_lowercase().replace(' ', "-")
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("uso: mastering_presets_json <dir-do-repo-samples>");
    let presets_dir = std::path::Path::new(&dir).join("mastering/presets");
    std::fs::create_dir_all(&presets_dir).unwrap();
    let mut entries = Vec::new();
    for preset in MasterBusSettings::PRESETS {
        let name = preset.name();
        assert!(
            name.len() <= 64,
            "preset \"{name}\": nome com {} bytes passa do limite de 64 bytes \
             do chunk MBUS; encurte o nome",
            name.len()
        );
        let id = slug(name);
        let body = serde_json::json!({
            "format": "reborn-mastering-preset",
            "version": 1,
            "id": id,
            "name": name,
            "style": id,
            "master_bus": MasterBusSettings::preset(preset),
        });
        let text = serde_json::to_string_pretty(&body).unwrap() + "\n";
        std::fs::write(presets_dir.join(format!("{id}.json")), &text).unwrap();
        let sha256: String = Sha256::digest(text.as_bytes())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        entries.push(serde_json::json!({
            "id": id,
            "name": name,
            "style": id,
            "file": format!("mastering/presets/{id}.json"),
            "sha256": sha256,
            "size": text.len(),
        }));
        println!("{id}: {} bytes", text.len());
    }
    let index = serde_json::json!({
        "format": "reborn-mastering-preset-index",
        "version": 1,
        "presets": entries,
    });
    let index_path = std::path::Path::new(&dir).join("mastering/index.json");
    std::fs::write(
        &index_path,
        serde_json::to_string_pretty(&index).unwrap() + "\n",
    )
    .unwrap();
    println!("índice: {}", index_path.display());
}
