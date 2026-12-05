#!/usr/bin/env python3
"""Generate demo/index.html's data from the source.

The demo runs nothing. It is a preview assembled from the code:

  * the command tree and help text, read from each tool's `enum Commands`
  * the window anatomy — group boxes, buttons, checkboxes, list-view columns,
    status-bar text — read from each tool's `gui.rs`
  * the static reference tables `medix` actually ships, read from its `core.rs`

Nothing is invented. Where a command cannot be previewed honestly, the demo says
so instead of printing plausible-looking output.

    python scripts/build_demo.py            # rewrite demo/index.html
    python scripts/build_demo.py --check    # exit 1 if stale
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEMO = ROOT / "demo" / "index.html"
MATRIX = ROOT / "docs" / "CAPABILITY-MATRIX.md"

START = '<script id="demo-data" type="application/json">'
END = "</script>"

TOOLS = ["frame", "ignite", "medix", "purge", "servant", "sonar",
         "swift", "titan", "trim", "unveil", "uproot", "vanish"]


def kebab(name: str) -> str:
    return re.sub(r"(?<!^)(?=[A-Z])", "-", name).lower()


def rust_str(s: str) -> str:
    """Undo Rust string escaping for the subset used in this source."""
    return s.replace('\\"', '"').replace("\\\\", "\\")


def parse_commands(tool: str) -> list[dict]:
    text = (ROOT / tool / "src" / "main.rs").read_text(encoding="utf-8", errors="ignore")
    m = re.search(r"enum\s+Commands\s*\{(.*?)\n\}", text, re.S)
    if not m:
        return []
    body = m.group(1)
    out = []
    for v in re.finditer(
        r"\n\s{4}((?:///[^\n]*\n|\s*)*)\s*(?:#\[command\(about\s*=\s*\"([^\"]*)\"\)\]\s*\n\s*)?"
        r"([A-Z][A-Za-z0-9_]*)\s*(\{(.*?)\n\s{4}\}|,)", body, re.S):
        doc, about, name, block, inner = v.group(1), v.group(2), v.group(3), v.group(4), v.group(5) or ""
        if not about:
            lines = [l.strip().lstrip("/").strip() for l in doc.splitlines() if l.strip().startswith("///")]
            about = " ".join(l for l in lines if l)
        fields = []
        for f in re.finditer(r"#\[arg\(([^\]]*)\)\]\s*\n\s*([a-z_][a-z0-9_]*)\s*:\s*([A-Za-z0-9_<>, ]+)", inner):
            attrs, fname, ftype = f.group(1), f.group(2), f.group(3).strip()
            flag = "--" + fname.replace("_", "-")
            short = re.search(r"short\s*=\s*'(\w)'", attrs)
            if not short and re.search(r"\bshort\b", attrs):
                short = type("M", (), {"group": lambda self, n: fname[0]})()
            ftype_short = re.sub(r"Option<(.+)>", r"\1", ftype).replace(" ", "")
            fields.append({
                "flag": flag,
                "short": "-" + short.group(1) if short else "",
                "type": ftype_short,
                "required": not ftype.startswith("Option") and "bool" not in ftype,
                "switch": ftype.strip() == "bool",
            })
        out.append({"name": kebab(name), "about": about, "args": fields})
    return out


def parse_gui(tool: str) -> dict:
    text = (ROOT / tool / "src" / "gui.rs").read_text(encoding="utf-8", errors="ignore")

    def grab(pattern: str) -> list[str]:
        return [rust_str(s.strip()) for s in re.findall(pattern, text)]

    return {
        "buttons": grab(r'create_win10_button\(hwnd,\s*"([^"]+)"'),
        "groups": grab(r'create_groupbox\(hwnd,\s*"([^"]+)"'),
        "checks": grab(r'create_checkbox\(hwnd,\s*"([^"]+)"'),
        "labels": grab(r'create_label\(hwnd,\s*"([^"]+)"'),
        "columns": grab(r'add_listview_column\([^,]+,\s*\d+,\s*"([^"]+)"'),
        "status": grab(r'create_statusbar\(hwnd,\s*\d+,\s*"([^"]+)"'),
        "combos": grab(r'create_combobox\(hwnd,\s*&\[([^\]]*)\]'),
    }


def parse_medix() -> dict:
    """The static tables medix ships. These are real rows from core.rs.

    Every literal in that file is on one line, e.g.
        LabInvestigation { code: "BIO-01".into(), name: "...", ... },
    so a line-oriented read is exact and cannot over-match.
    """
    text = (ROOT / "medix" / "src" / "core.rs").read_text(encoding="utf-8", errors="ignore")

    def rows(struct: str) -> list[dict]:
        out = []
        for m in re.finditer(r"\b" + struct + r"\s*\{", text):
            # skip the type definition (`pub struct Name {`); we want literals only
            if re.search(r"struct\s+$", text[: m.start()]):
                continue
            start, i, depth = m.end(), m.end(), 1
            while i < len(text) and depth > 0:
                if text[i] == "{":
                    depth += 1
                elif text[i] == "}":
                    depth -= 1
                i += 1
            body = text[start : i - 1]
            row: dict = {}
            for f in re.finditer(r'(\w+):\s*"((?:[^"\\]|\\.)*)"\.into\(\)', body):
                row[f.group(1)] = rust_str(f.group(2))
            for f in re.finditer(r"(\w+):\s*(-?[0-9]+\.?[0-9]*)\s*[,}]", body):
                row.setdefault(f.group(1), float(f.group(2)))
            for f in re.finditer(r"(\w+):\s*(true|false)", body):
                row.setdefault(f.group(1), f.group(2) == "true")
            if row:
                out.append(row)
        return out

    return {
        "labs": rows("LabInvestigation"),
        "conflicts": rows("DrugConflictRule"),
        "accreditation": rows("AccreditationItem"),
        "gst": rows("GstTaxSummary"),
    }


def parse_status() -> dict[str, str]:
    text = MATRIX.read_text(encoding="utf-8")
    out = {}
    for line in text.splitlines():
        m = re.match(r"\|\s*`([a-z]+)\.([a-z0-9-]+)`\s*\|(?:[^|]*\|){2}\s*([^|]*)\|\s*([a-z]+)\s*\|", line)
        if m:
            out[f"{m.group(1)}.{m.group(2)}"] = {"needs": m.group(3).strip(), "status": m.group(4)}
    return out


def build() -> dict:
    status = parse_status()
    tools = []
    for t in TOOLS:
        entry = {
            "name": t,
            "commands": parse_commands(t),
            "gui": parse_gui(t),
        }
        for c in entry["commands"]:
            meta = status.get(f"{t}.{c['name']}", {})
            c["status"] = meta.get("status", "works")
            c["needs"] = "" if meta.get("needs") in {"—", "-"} else meta.get("needs", "")
        tools.append(entry)
    return {"tools": tools, "medix": parse_medix()}


def render(html: str, data: dict) -> str:
    if START not in html:
        raise SystemExit(f"error: marker {START!r} not found in {DEMO}")
    head, rest = html.split(START, 1)
    _, tail = rest.split(END, 1)
    blob = json.dumps(data, separators=(",", ":"), ensure_ascii=False)
    return f"{head}{START}\n{blob}\n{END}{tail}"


def main() -> int:
    data = build()
    html = DEMO.read_text(encoding="utf-8")
    updated = render(html, data)

    n_cmds = sum(len(t["commands"]) for t in data["tools"])
    n_labs = len(data["medix"]["labs"])

    if "--check" in sys.argv:
        if html != updated:
            print("demo/index.html is stale. Run: python scripts/build_demo.py", file=sys.stderr)
            return 1
        print(f"OK: demo matches the source ({n_cmds} commands, {n_labs} medix lab rows).")
        return 0

    if html != updated:
        DEMO.write_text(updated, encoding="utf-8")
        print(f"updated demo/index.html: {n_cmds} commands, {len(data['tools'])} tools, "
              f"{n_labs} lab rows, {len(data['medix']['conflicts'])} conflict rules")
    else:
        print(f"demo/index.html already current: {n_cmds} commands")
    return 0


if __name__ == "__main__":
    sys.exit(main())
