#!/usr/bin/env python3
"""Add curated USB VID/PID pairs (usb_ids.py) to existing maps.

Only maps named in the usb_ids table are touched, only their
`match.usb` field changes, and a map that already carries USB ids is
left alone. The table itself is verified against a usb.ids file
(https://linux-usb.sourceforge.net/usb-ids.html, GPL-2.0-or-later or
BSD-3-Clause) before anything is written.

Usage: enrich_usb.py CONTROLLERS_DIR USB_IDS_FILE
"""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import usb_ids  # noqa: E402


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__.splitlines()[-2])
    root, ids_file = Path(sys.argv[1]), sys.argv[2]
    problems = usb_ids.verify(ids_file)
    for problem in problems:
        print("USB PROBLEM", problem)
    if problems:
        sys.exit(1)
    changed = []
    for map_id in sorted(usb_ids.USB_IDS):
        path = root / "maps" / f"{map_id}.json"
        if not path.exists():
            print(f"absent, skipped: {map_id}")
            continue
        controller_map = json.loads(path.read_text())
        if controller_map["match"].get("usb"):
            continue
        controller_map["match"]["usb"] = usb_ids.usb_match(map_id)
        path.write_text(json.dumps(controller_map, indent=1,
                                   ensure_ascii=False) + "\n")
        pairs = ", ".join(f"{v}:{p}" for v, p, _ in usb_ids.USB_IDS[map_id])
        changed.append(map_id)
        print(f"enriched {map_id}: {pairs}")
    print(f"usb enrichment: {len(changed)} maps updated")


if __name__ == "__main__":
    main()
