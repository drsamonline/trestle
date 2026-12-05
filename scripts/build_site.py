#!/usr/bin/env python3
"""Generate the landing page's command data from docs/CAPABILITY-MATRIX.md.

The matrix is the single source of truth for what each command does and what
state it is in. This script reads it and writes the JSON blob embedded in
index.html, so the site cannot drift from the audit.

    python scripts/build_site.py            # rewrite index.html
    python scripts/build_site.py --check    # exit 1 if index.html is stale

CI runs --check. If it fails, run the script and commit the result.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MATRIX = ROOT / "docs" / "CAPABILITY-MATRIX.md"
SITE = ROOT / "index.html"

START = '<script id="command-data" type="application/json">'
END = "</script>"

STATUS = {"works", "elevation", "partial", "static", "refuses"}

# One line per tool for the bench rail. Kept short on purpose; the matrix row is
# where the detail lives.
JOBS = {
    "frame": "Borderless fullscreen, always-on-top, restore",
    "ignite": "BCD boot entries, timeout, bootable USB",
    "medix": "Clinical reference and accreditation checklist",
    "purge": "Debloater, telemetry and privacy hardening",
    "servant": "SFC, DISM servicing, AppX, driver export",
    "sonar": "Subnet scan and TCP port probe",
    "swift": "Copy, sync and checksum",
    "titan": "Tweaks, GodMode, power plans, timer",
    "trim": "RAM working-set trim, standby, cache",
    "unveil": "Archive identify, list and extract",
    "uproot": "Uninstaller and residue sweep",
    "vanish": "Deep storage cleaner on Winapp2 rules",
}

ORDER = ["frame", "ignite", "medix", "purge", "servant", "sonar",
         "swift", "titan", "trim", "unveil", "uproot", "vanish"]


def parse_matrix() -> list[dict]:
    text = MATRIX.read_text(encoding="utf-8")
    commands = []
    for line in text.splitlines():
        if not line.startswith("|"):
            continue
        # `\|` is an escaped pipe inside a cell (e.g. a shell pipeline in a
        # `does` column). Protect it before splitting, restore it after.
        safe = line.replace("\\|", "\x00")
        cells = [c.strip().replace("\x00", "|") for c in safe.strip().strip("|").split("|")]
        if len(cells) < 5:
            continue
        m = re.fullmatch(r"`([a-z]+)\.([a-z0-9-]+)`", cells[0])
        if not m:
            continue
        tool, cmd = m.group(1), m.group(2)
        status = cells[-1].lower()
        if status not in STATUS:
            continue
        needs = cells[-2]
        if needs in {"—", "-", ""}:
            needs = ""
        commands.append({
            "tool": tool,
            "cmd": cmd,
            "claims": cells[1],
            "does": cells[2],
            "needs": needs,
            "status": status,
        })
    return commands


def payload(commands: list[dict]) -> dict:
    present = {c["tool"] for c in commands}
    tools = [{"name": t, "job": JOBS.get(t, "")} for t in ORDER if t in present]
    tools += [{"name": t, "job": ""} for t in sorted(present - set(ORDER))]
    return {"tools": tools, "commands": commands}


def render(html: str, data: dict) -> str:
    if START not in html:
        raise SystemExit(f"error: marker {START!r} not found in {SITE.name}")
    head, rest = html.split(START, 1)
    _, tail = rest.split(END, 1)
    blob = json.dumps(data, separators=(",", ":"), ensure_ascii=False)
    out = f"{head}{START}\n{blob}\n{END}{tail}"

    # The hero counters are generated too, so the page cannot claim 17 working
    # commands while the matrix says 20.
    counts = {}
    for c in data["commands"]:
        counts[c["status"]] = counts.get(c["status"], 0) + 1
    figures = {
        "stat-tools": len(data["tools"]),
        "stat-commands": len(data["commands"]),
        "stat-works": counts.get("works", 0),
        "stat-refuses": counts.get("refuses", 0),
    }
    for element_id, value in figures.items():
        pattern = re.compile(r'(<b id="' + element_id + r'">)\d+(</b>)')
        if not pattern.search(out):
            raise SystemExit(f"error: hero counter {element_id} not found in {SITE.name}")
        out = pattern.sub(lambda m: f"{m.group(1)}{value}{m.group(2)}", out, count=1)
    return out


def main() -> int:
    commands = parse_matrix()
    if not commands:
        raise SystemExit(f"error: no commands parsed from {MATRIX}")

    html = SITE.read_text(encoding="utf-8")
    updated = render(html, payload(commands))

    # A referenced file that is not in the repository ships as a broken image.
    # The Pages workflow has its own check against the upload; this one catches a
    # mistyped path before it ever gets that far.
    missing = []
    for ref in re.findall(r'(?:src|href)="([^"]+)"', html):
        if ref.startswith(("http://", "https://", "#", "mailto:", "data:")):
            continue
        clean = ref.split("#")[0].split("?")[0]
        if clean and not (ROOT / clean).exists():
            missing.append(ref)
    if missing:
        for ref in missing:
            print(f"index.html references {ref}, which does not exist", file=sys.stderr)
        return 1

    if "--check" in sys.argv:
        if html != updated:
            print("index.html is stale. Run: python scripts/build_site.py", file=sys.stderr)
            return 1
        print(f"OK: index.html matches the matrix ({len(commands)} commands).")
        return 0

    if html != updated:
        SITE.write_text(updated, encoding="utf-8")
        print(f"updated {SITE.name}: {len(commands)} commands, "
              f"{len(payload(commands)['tools'])} tools")
    else:
        print(f"{SITE.name} already current: {len(commands)} commands")
    return 0


if __name__ == "__main__":
    sys.exit(main())
