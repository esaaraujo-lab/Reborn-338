#!/usr/bin/env python3
"""Build controllers/index.json from controllers/maps/*.json.

The index is the master file the app downloads: recognition data
(port patterns) plus each map's file and SHA-256, so the app fetches
only the plugged device's map and verifies it. Adding a controller
is: drop its map in maps/, run this, commit — no program change.

Usage: build_index.py [controllers_dir]
"""

import hashlib
import json
import sys
from pathlib import Path


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("controllers")
    maps = []
    for path in sorted((root / "maps").glob("*.json")):
        data = path.read_bytes()
        m = json.loads(data)
        assert m["format"] == "reborn-controller-map", path
        assert m["id"] == path.stem, f"{path}: id != file name"
        maps.append({
            "id": m["id"],
            "name": m["name"],
            "manufacturer": m["manufacturer"],
            "model": m["model"],
            "kind": m["kind"],
            "port_patterns": m["match"]["port_patterns"],
            **({"priority": m["match"]["priority"]}
               if m["match"].get("priority") else {}),
            "file": f"maps/{path.name}",
            "sha256": hashlib.sha256(data).hexdigest(),
            "controls": len(m["controls"]),
            "confidence": m["source"]["confidence"],
        })
    maps.sort(key=lambda m: (m["manufacturer"].lower(), m["name"].lower()))
    index = {"format": "reborn-controller-index", "version": 1, "maps": maps}
    (root / "index.json").write_text(
        json.dumps(index, indent=1, ensure_ascii=False) + "\n")
    print(f"index: {len(maps)} devices, "
          f"{sum(m['controls'] for m in maps)} controls")


if __name__ == "__main__":
    main()
