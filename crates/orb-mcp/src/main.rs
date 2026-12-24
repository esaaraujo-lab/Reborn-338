//! `orb-mcp`: the Reborn 338 MCP server (stdio). See docs/mcp.md.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut dir: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--dir" => match args.next() {
                Some(d) => dir = Some(PathBuf::from(d)),
                None => {
                    eprintln!("orb-mcp: --dir needs a folder");
                    return ExitCode::from(2);
                }
            },
            "--help" | "-h" => {
                println!(
                    "orb-mcp [--dir FOLDER]\n\
                     MCP server over stdio for composing Reborn 338 tracks.\n\
                     REBORN_MCP_DIR     songs folder (same as --dir)\n\
                     REBORN_MCP_LIBRARY reborn-338-samples checkout (kits, MIDI, skills)\n\
                     REBORN_MCP_SKILLS  production skills folder"
                );
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("orb-mcp: unknown argument {other:?} (try --help)");
                return ExitCode::from(2);
            }
        }
    }
    let cfg = orb_mcp::Config::from_env(dir);
    let stdin = std::io::stdin().lock();
    let stdout = std::io::stdout().lock();
    match orb_mcp::serve(&cfg, stdin, stdout) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("orb-mcp: {e}");
            ExitCode::FAILURE
        }
    }
}
