<div align="center">

# trestle

<!-- shot:start -->

![Screenshot](docs/shot.png)

<!-- shot:end -->

<!-- visual:start -->
<p align="center">
  <img src="assets/readme/card.svg" alt="trestle: Twelve Windows system-maintenance tools in one Rust workspace. One shared Win32 layer, two binaries per tool, no runtime, no installer, no telemetry - and every command labelled with what it actually does." width="100%">
</p>
<!-- visual:end -->

Twelve Windows maintenance tools in one Rust workspace. Two binaries each, no
runtime, no installer, no telemetry.

**[Landing page](https://drsamonline.github.io/trestle/)** ·
**[Interface demo](https://drsamonline.github.io/trestle/demo/)** ·
**[Audit](docs/AUDIT.md)** ·
**[Command table](docs/CAPABILITY-MATRIX.md)**

[![CI](https://github.com/drsamonline/trestle/actions/workflows/ci.yml/badge.svg)](https://github.com/drsamonline/trestle/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.75%2B-dea584?logo=rust&logoColor=white)
![Platforms](https://img.shields.io/badge/platform-windows%20x64-4b5563)
![Tools](https://img.shields.io/badge/tools-12-d8ff4f)
![Commands](https://img.shields.io/badge/commands-50-d8ff4f)
![Licence](https://img.shields.io/badge/licence-PolyForm%20NC%201.0.0-ffb340)

</div>

## Why this exists

I had twelve small Windows utilities that were built one at a time. They shared
about 1,300 lines of window code between them, and every bug in that shared
layer had to be fixed twelve times, or forgotten in eleven places.

`common_ui` is that shared layer pulled out into a crate. It handles window
creation, list views, the log pane, the status bar and theming. The twelve tools
sit on top and keep their own names, their own CLI and their own GUI, because a
debloater and a subnet scanner have nothing to say to each other.

A trestle is the frame you put a board on. The tools are the work.

## The tools

| Tool | What it does |
|---|---|
| `vanish` | Cleans disk using the Winapp2 rule set, and refreshes that rule set from upstream |
| `purge` | Turns off telemetry, removes sponsored apps |
| `titan` | System tweaks, GodMode folder, power plans, timer resolution |
| `trim` | Trims process working sets, empties the standby list, flushes modified pages |
| `servant` | Runs SFC and DISM, sideloads AppX, exports drivers |
| `uproot` | Lists installed software, hunts uninstall residue |
| `ignite` | Reads and edits boot configuration |
| `unveil` | Identifies archives and extracts them |
| `swift` | Copies files and directory trees, compares and syncs them |
| `sonar` | Scans a subnet, probes TCP ports |
| `frame` | Strips window borders, pins windows on top |
| `medix` | Reference tables: lab investigations, drug conflicts, GST, accreditation |

Each tool builds a console binary and a GUI binary. The GUI ones use
`#![windows_subsystem = "windows"]`, so they open without a console window
flashing first. They draw at the display's native resolution, so a 125% or 150%
screen gets sharp text rather than a stretched bitmap.

## Where it actually stands

Fifty commands are declared across the twelve tools. I went through all of them
in December 2026 and found thirteen that returned a success message without doing
the work. Those now return an error that names what is missing. The table below
is the current state, and `docs/AUDIT.md` has the evidence for every row.

| | Count | Meaning |
|---|---|---|
| Works | 28 | Real implementation, no admin rights, no external tool |
| Needs admin | 16 | Runs `dism`, `sfc`, `bcdedit`, `powercfg`, `sc` or `pnputil`, or a privileged kernel call. Checks for the rights first |
| Partial | 0 | Does real work, but part of what its help text promises is missing |
| Reference data | 5 | Returns fixed tables and computes nothing |
| Not implemented | 2 | Returns an error. Both used to claim success |

The one that refuses is `ignite burn`. Writing a boot sector to a raw device is a
real piece of work, and until it exists the command says so rather than claiming
the drive was written.

## Build

Windows 10 or 11, x64. Rust 1.75 or newer, plus the MSVC build tools. There is no
macOS or Linux build: `common_ui` links `user32`, `gdi32`, `comctl32`, `advapi32`,
`kernel32` and `psapi` directly, and every tool reads `std::os::windows`.

```powershell
git clone https://github.com/drsamonline/trestle
cd trestle
cargo build --workspace --release
.\scripts\package.ps1
```

`package.ps1` copies the 24 binaries into `<tool>\bin\`. Releases carry the same
zips, one per tool.

## Running it

```
trestle <tool> <command> [--flag value]
```

`trestle` is a dispatcher. It finds the tool's binary in its own folder, passes
the arguments through untouched and returns its exit code. Every tool still runs
on its own — `trim status` works exactly as `trestle trim status` — so nothing
depends on the launcher.

`trestle-gui.exe` is the same thing as a window: twelve buttons that open each
tool, a Doctor button, and a log of what was launched. Each tool keeps its own
window and its own process.

```
trestle                     the twelve tools
trestle ops                 every command, with its state
trestle ops --state refuses just the ones that do not work
trestle <tool> --help       that tool's own help
trestle doctor              what the tools need, before one fails
trestle --elevate purge services   one UAC prompt, then run
```

```powershell
vanish status
vanish analyze --category "Google Chrome"
vanish update
purge status --json
trim status
trim working-set
servant status
swift copy --src .\photos --dst D:\backup --verify
swift sync --src .\src --dst .\mirror --mode diff
sonar probe --host 192.168.1.1 --ports 22,80,443
unveil extract --path setup.zip --out .\out
frame list
medix lab --dept Hematology
```

Run a tool with no arguments to see its commands. Sixteen of the fifty need an
Administrator prompt; they tell you before they try, rather than failing inside
DISM with `Access is denied`.

## Rule databases

`vanish` is driven by Winapp2.ini, a rule set maintained by other people at
[github.com/MoscaDotTo/Winapp2](https://github.com/MoscaDotTo/Winapp2). It is not
in this repository, for two reasons. Winapp2.ini is CC-BY-SA-4.0, which does not
sit comfortably inside a PolyForm Noncommercial project. Winapp3.ini asks that you
contact its maintainers before you redistribute it.

`vanish update` downloads the current file and puts it in `databases/` beside the
executable. It checks for the CC-BY-SA header before replacing anything, so a
proxy error page does not become your rule set. In the GUI the same thing is the
Update Rules button, and the group box says where the files come from.

```powershell
vanish update               # Winapp2.ini
vanish update --aggressive  # also Winapp3.ini
```

Winapp3.ini is not fetched by default. Its own header calls those entries
dangerous, and it is right.

## The demo

`demo/index.html` shows the interface without running anything. The terminal
accepts the real command grammar and prints the help each tool would print. The
Interface tab draws each window from the control labels in its `gui.rs`. For
`medix` it shows the actual tables, because those are fixed data in the source.

Both the demo and the landing page are generated by scripts in `scripts/`, and CI
fails if either has drifted from the code.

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

PolyForm Noncommercial 1.0.0, in [LICENSE](LICENSE). Personal, academic, hobby
and non-profit use. Read [DISCLAIMER.md](DISCLAIMER.md) before running anything
that writes to the machine.