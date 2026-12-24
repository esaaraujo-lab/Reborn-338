# The MCP server (`orb-mcp`)

`orb-mcp` lets an AI agent (any client of the
[Model Context Protocol](https://modelcontextprotocol.io)) compose
complete Reborn 338 tracks: generate patterns, arrange a song, read
and write `.rbs` files, and consult the production library. It is a
stdio server, offline-first: the generator is local and seeded, no
network and no API key are ever needed. Songs go through the same
JSON document as `orb to-json` / `orb from-json`
(`docs/song_json.md`), so everything a tool writes is validated the
same way, and a written song is parsed back before success is
reported.

The idea of an MCP composing server for this engine comes from the
`orb-mcp` of the johnhunt/OpenRB-338 fork (GPL-3.0, credited here);
this implementation is written for Reborn 338, connected to its
production library and skills, with the house anti-predictability
arrangement rules built into the generator.

## Build and connect

```sh
cargo build --release -p orb-mcp
```

The server is `target/release/orb-mcp`. Register it with the agent
client as a stdio server with that command, for example:

```json
{
  "mcpServers": {
    "reborn-338": {
      "command": "/path/to/Reborn-338/target/release/orb-mcp",
      "args": ["--dir", "/path/to/songs"],
      "env": {
        "REBORN_MCP_LIBRARY": "/path/to/reborn-338-samples",
        "REBORN_MCP_SKILLS": "/path/to/production-skills"
      }
    }
  }
}
```

| Setting | Meaning |
|---|---|
| `--dir FOLDER`, `REBORN_MCP_DIR` | Songs folder for names without a full path |
| `REBORN_MCP_LIBRARY` | reborn-338-samples checkout: `drum-kits/` + index, `Midi/midi` stems, `Midi/skills`, MIDI indexes. Read-only |
| `REBORN_MCP_SKILLS` | Folder of production skills (`ia-*`, `producao-*`, …). Read-only |

Without the library settings the composing tools still work;
`list_library` says what is not connected.

## Tools

| Tool | What it does |
|---|---|
| `get_guide` | Composing guide: song document, arrangement rules, library use |
| `list_styles` | Styles the generator knows, with tempo |
| `generate_pattern` | One seeded pattern: 303 line in the style's scale, or 808/909 euclidean lanes |
| `alter_pattern`, `shift_pattern` | Vary or rotate a 303 pattern |
| `create_track` | Compose a complete track, write `.rbs` + JSON document, return the measured pattern-change bars per machine |
| `list_library`, `search_library` | Production library: kit/MIDI index sizes, search kits, MIDI stems and skills by name or description |
| `list_songs`, `read_song`, `write_song`, `validate_song` | Songs folder; `.rbs` ⇄ JSON document; round-trip validation with the measured arrangement |

Resources: `reborn://guide`, `reborn://library`. Prompt:
`make_track`.

## Arrangement rules the generator enforces

Pattern changes land on irregular phrase lengths (3/5/7/11/13 bars),
desynchronized per machine — never a plain 8-bar grid, never all
machines changing on the same bar. The 303 knobs (cutoff, resonance)
ride asymmetrically every 1–3 bars. `create_track` and
`validate_song` return the pattern-change bars read back from the
document, so the arrangement is measured, not declared.

`create_track` and `write_song` refuse to overwrite a file unless
`overwrite=true`. The library is reference only: tools return names
and paths, never sample or melody content.

Tests: `cargo test -p orb-mcp`.
