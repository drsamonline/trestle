<div align="center">

# trestle

**One frame, twelve tools.**

Twelve Windows system-maintenance tools in one Rust workspace. One shared Win32
layer, two binaries per tool, no runtime, no installer, no telemetry — and every
command labelled with what it actually does.

**[Landing page](https://drsamonline.github.io/trestle/)** ·
**[Interface demo](https://drsamonline.github.io/trestle/demo/)** ·
**[Audit](docs/AUDIT.md)** ·
**[Capability matrix](docs/CAPABILITY-MATRIX.md)**

[![CI](https://github.com/drsamonline/trestle/actions/workflows/ci.yml/badge.svg)](https://github.com/drsamonline/trestle/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.75%2B-dea584?logo=rust&logoColor=white)
![Platforms](https://img.shields.io/badge/platform-windows%20x64-4b5563)
![Tools](https://img.shields.io/badge/tools-12-d8ff4f)
![Commands](https://img.shields.io/badge/commands-49-d8ff4f)
![Licence](https://img.shields.io/badge/licence-PolyForm%20NC%201.0.0-ffb340)

</div>

## The name

A trestle is the oldest bench there is: two frames and a board, up in a minute,
and it takes the weight of whatever you put on it. It does not care what the
work is.

That is the shape of this workspace. `common_ui` is the frame — 1,300 lines of
Win32 every tool stands on, so a fix to window creation, list views, the status
bar or DPI scaling lands once instead of twelve times. The twelve apps are the
work on top, and each keeps its own name, its own CLI, its own GUI and its own
domain logic, because a debloater and a subnet scanner share a bench, not a
purpose.

## What it is, honestly

Twelve apps that already build, carrying **49 declared commands**. Not all 49
do what their help text says — that is the point of this repository. Every
claim below was checked against the source, and the ones that were fabricated
have been made to fail instead of lying:

| | Count | Meaning |
|---|---|---|
| Works | 20 | Real implementation, no elevation, no external tool |
| Works with elevation | 16 | Runs a Windows tool (`dism`, `sfc`, `bcdedit`, `powercfg`, `sc`, `pnputil`) or a privileged kernel call — needs an admin prompt, and checks for one before starting |
| Partial | 6 | Does real work, but a declared part is missing or ignored |
| Static reference | 5 | Returns fixed tables; computes nothing |
| Refuses | 2 | Was a fabricated success; now returns "not implemented" |

Start with **[docs/AUDIT.md](docs/AUDIT.md)** for the evidence behind every
number, and **[docs/CAPABILITY-MATRIX.md](docs/CAPABILITY-MATRIX.md)** for the
per-command table. The four that refuse used to claim success:

- `ignite burn` said it formatted a USB drive and wrote a boot sector. It wrote nothing.
- `uproot purge` said it deleted N residues. It deleted none.
- `trim standby` and `trim cache` said the standby list and file cache were flushed. They were not.

Those now return an error naming what is missing. A tool that refuses is worth
more than one that reports work it did not do. Two still refuse — `ignite burn`
and `uproot purge` — because raw device writing and a verified registry sweep are
real work, not a flag flip.

## The tools

| Tool | Job | State |
|---|---|---|
| `vanish` | Deep storage cleaner on the Winapp2.ini rule set (4,105 entries) | Best covered — real INI parser, wildcards, safety checks |
| `purge` | Debloater, telemetry and privacy hardening | Real registry reads and writes |
| `titan` | Tweaks, GodMode folder, power plans, timer resolution | Real, mostly via `reg`/`powercfg` |
| `servant` | SFC, DISM, AppX sideload, driver export | Thin wrapper over Microsoft's own tools |
| `uproot` | Uninstaller and residue sweep | List works; scan guesses; purge refuses |
| `trim` | RAM working-set trim, standby purge, modified-list flush | All four work; the two flushes need an admin prompt |
| `ignite` | BCD editor and bootable USB writer | BCD works with elevation; burn refuses |
| `unveil` | Archive identify and extract | Real magic-byte detection; extraction is `tar.exe` only |
| `swift` | Copy, sync, checksum | Directory copies run across up to 8 workers; sync is recursive and honours `--mode`; the hash is FNV-1a and says so |
| `sonar` | Subnet scan and port probe | Real TCP, sequential |
| `frame` | Borderless fullscreen and always-on-top | Real `EnumWindows` + `SetWindowLong` |
| `medix` | Clinical reference and accreditation checklist | Static tables — not a records system |

## Build

Windows x64, Rust 1.75 or newer. There is no cross-platform story: `common_ui`
links `user32`, `gdi32`, `comctl32`, `advapi32`, `kernel32` and `psapi`
directly, and every tool reads `std::os::windows`.

```powershell
git clone https://github.com/drsamonline/trestle
cd trestle
cargo build --workspace --release
.\scripts\package.ps1          # copies the 24 binaries into <tool>\bin\
```

Each tool produces a console binary and a GUI binary (`frame.exe` and
`frame-gui.exe`). The GUI binaries are `#![windows_subsystem = "windows"]`, so
they open without a console flash.

`vanish` needs its rule databases. They are not in this repository — see
[database licences](#database-licences) — so fetch them first:

```powershell
.\scripts\fetch_databases.ps1
```

## A few commands

```
<tool> <command> [--flag value]
```

```powershell
purge status --json
purge profile --level strict
trim status
trim working-set
vanish analyze --category "Google Chrome"
unveil extract --path setup.zip --out .\out
sonar probe --host 192.168.1.1 --ports 22,80,443
swift copy --src .\image.iso --dst D:\image.iso --verify
swift hash --path .\setup.exe --algo fnv1a
frame list
uproot scan --name "SomeApp"
medix lab --dept Hematology
```

Run any tool with no arguments for its help, or `<tool> --help` for the
command list. Fourteen commands need an administrator prompt; they now say so
before they run rather than failing inside DISM with `Access is denied`.

### The demo

`demo/index.html` is an interface preview, not a sandbox. It accepts the real
command grammar and prints the help each tool would print, renders each window
from the real control labels in its `gui.rs`, and shows `medix`'s actual static
tables. It executes nothing, and says so. Both it and the landing page are
generated from the source by `scripts/build_site.py` and `scripts/build_demo.py`,
so neither can drift from the audit.

## Verify a claim

The repository ships a guard rather than a promise:

```sh
python scripts/audit_claims.py
```

It parses every `Commands` enum in the workspace, compares it against the
status table in `docs/CAPABILITY-MATRIX.md`, and fails if a command exists in
one and not the other — including a README example for a command that does not
exist. It runs on any OS, in under a second.

## Repository layout

```
common_ui/          the handle: Win32 wrappers, controls, list views, theming
frame/ … vanish/    the twelve tools, one crate each, CLI + GUI binaries
docs/AUDIT.md       every defect found, with evidence and current state
docs/CAPABILITY-MATRIX.md   all 49 commands and what each really does
docs/PLAN.md        the phased route from here to a single trestle binary
scripts/            claim audit, database fetch, packaging
databases/          where Winapp2.ini and friends go (git-ignored)
```

## Database licences

`vanish` is driven by the community rule set **Winapp2.ini** (4,105 entries)
and its aggressive sibling **Winapp3.ini** (855 entries), both from
[MoscaDotTo/Winapp2](https://github.com/MoscaDotTo/Winapp2).

- `Winapp2.ini` is **CC-BY-SA-4.0**. Redistributing it inside this repository
  would put a share-alike obligation on a PolyForm-Noncommercial project, so it
  is not committed. `scripts/fetch_databases.ps1` downloads it on demand.
- `Winapp3.ini` says *"please ask first"* before you redistribute or host it.
  Do not bundle it. Fetch it for your own machine if you want the aggressive
  entries.
- The two files in `vanish/Custom/` are this project's own and are committed.

See [NOTICE](NOTICE) for the attribution that must travel with the data.

<!-- support:sweep -->
## Support

| | |
|---|---|
| UPI (India) | `drsohilboi@ybl` — payee Dr Sohil Momin, open amount, or scan [the QR](docs/assets/upi-qr.svg) |
| GitHub Sponsors | [github.com/sponsors/drsamonline](https://github.com/sponsors/drsamonline) |
| Ko-fi | [ko-fi.com/matneo](https://ko-fi.com/matneo) |
| PayPal | [paypal.me/drsohilmomin](https://paypal.me/drsohilmomin?locale.x=en_GB&country.x=IN) |
| My books | [Amazon author store](https://www.amazon.com/stores/author/B08ZT331LY/allbooks?ccs_id=aed72b9f-71d9-41dc-adee-e9368a317acc) |
| More apps | [drsamonline.github.io](https://drsamonline.github.io/) |
| Email | [sohilmomin2000@gmail.com](mailto:sohilmomin2000@gmail.com) |

Sponsorship pays for the time, not for features: nothing here becomes paid-only,
and the source stays under the same licence either way.

## Licence

Code: **PolyForm Noncommercial License 1.0.0** — see [LICENSE](LICENSE).
Databases: CC-BY-SA-4.0, not included. Clinical content in `medix`: read
[DISCLAIMER.md](DISCLAIMER.md) before you rely on it for anything.
