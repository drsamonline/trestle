#!/usr/bin/env python3
"""Check that the code's commands and the documented commands agree.

Three checks, all static, all fast, no Windows needed:

1. Every command declared in a tool's `enum Commands` appears in
   docs/CAPABILITY-MATRIX.md, and every command in the matrix exists in code.
2. Every CLI example in README.md names a tool that exists and a command that
   tool actually accepts.
3. The command total in the matrix matches the number found in code.

Exit code 0 when everything agrees, 1 otherwise. Run from the repository root:

    python scripts/audit_claims.py
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MATRIX = ROOT / "docs" / "CAPABILITY-MATRIX.md"
README = ROOT / "README.md"

SOCKETS = [
    "frame", "ignite", "medix", "purge", "servant", "sonar",
    "swift", "titan", "trim", "unveil", "uproot", "vanish",
]


def kebab(name: str) -> str:
    """TrimRam -> trim-ram, Gst -> gst, Sfc -> sfc."""
    out = re.sub(r"(?<!^)(?=[A-Z])", "-", name).lower()
    return out


def declared_commands(tool: str) -> list[str]:
    """Read `enum Commands` out of a tool's main.rs and return its variants."""
    path = ROOT / tool / "src" / "main.rs"
    if not path.exists():
        raise SystemExit(f"error: {path} not found — run from the repository root")
    text = path.read_text(encoding="utf-8", errors="ignore")
    m = re.search(r"enum\s+Commands\s*\{(.*?)\n\}", text, re.S)
    if not m:
        raise SystemExit(f"error: no `enum Commands` in {path}")
    body = m.group(1)
    names = []
    for v in re.finditer(r"\n\s{4}([A-Z][A-Za-z0-9_]*)\s*(?:\{|\s*,)", body):
        names.append(kebab(v.group(1)))
    if not names:
        raise SystemExit(f"error: `enum Commands` in {path} parsed to nothing")
    return names


def documented_commands() -> dict[str, set[str]]:
    """Parse `tool.command` cells out of the matrix's tables."""
    if not MATRIX.exists():
        raise SystemExit(f"error: {MATRIX} not found")
    found: dict[str, set[str]] = {s: set() for s in SOCKETS}
    for cell in re.findall(r"`([a-z]+)\.([a-z0-9-]+)`", MATRIX.read_text(encoding="utf-8")):
        tool, command = cell
        if tool in found:
            found[tool].add(command)
    return found


def readme_examples() -> list[tuple[int, str, str]]:
    """Every line in README fenced blocks that starts with a tool name."""
    examples = []
    in_fence = False
    for lineno, line in enumerate(README.read_text(encoding="utf-8").splitlines(), 1):
        if line.strip().startswith("```"):
            in_fence = not in_fence
            continue
        if not in_fence:
            continue
        stripped = line.strip()
        if not stripped or stripped.startswith("#") or stripped.startswith("<"):
            continue
        parts = stripped.split()
        if parts and parts[0] in SOCKETS and len(parts) > 1:
            examples.append((lineno, parts[0], parts[1]))
    return examples


def main() -> int:
    code = {s: set(declared_commands(s)) for s in SOCKETS}
    docs = documented_commands()
    problems: list[str] = []

    for tool in SOCKETS:
        only_code = code[tool] - docs[tool]
        only_docs = docs[tool] - code[tool]
        for cmd in sorted(only_code):
            problems.append(
                f"{tool}.{cmd}: declared in code, missing from {MATRIX.name}"
            )
        for cmd in sorted(only_docs):
            problems.append(
                f"{tool}.{cmd}: documented in {MATRIX.name}, not declared in code"
            )
        if not code[tool]:
            problems.append(f"{tool}: no commands found")

    for lineno, tool, command in readme_examples():
        if command.startswith("-"):
            continue
        if command not in code[tool]:
            problems.append(
                f"README.md:{lineno}: `{tool} {command}` — "
                f"{tool} has no `{command}` command"
            )

    total = sum(len(v) for v in code.values())
    declared_total = re.search(r"\*\*total\*\*\s*\|\s*\*\*(\d+)\*\*", MATRIX.read_text(encoding="utf-8"))
    if declared_total and int(declared_total.group(1)) != total:
        problems.append(
            f"matrix says {declared_total.group(1)} commands, code declares {total}"
        )

    print(f"tools:  {len(SOCKETS)}")
    print(f"commands: {total} declared in code, "
          f"{sum(len(v) for v in docs.values())} documented in the matrix")

    if problems:
        print(f"\n{len(problems)} mismatch(es):", file=sys.stderr)
        for p in problems:
            print(f"  - {p}", file=sys.stderr)
        return 1

    print("\nOK: code and documentation agree.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
