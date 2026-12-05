# Changelog

All notable changes to this project. Dates are dd/mm/yyyy.

## 1.1.0 — 05/12/2026

The repository gets its name, a landing page, an interface demo, and the first
real code improvements.

### Added

- **`index.html`** — the landing page. Blueprint aesthetic, a technical elevation
  of the trestle, and a **status ledger of all 49 commands** that is generated
  from `docs/CAPABILITY-MATRIX.md` rather than written by hand.
- **`demo/index.html`** — an interface preview with two modes. The terminal
  accepts the real command grammar and prints real help text; the Interface tab
  renders each tool's window from the real control labels in its `gui.rs`
  (group boxes, button captions, checkbox labels, list-view columns, status bar).
  It runs nothing, and says so in a banner that cannot be scrolled away.
- **`scripts/build_site.py`** — generates the landing page's command data from
  the matrix. `--check` fails if the page has drifted.
- **`scripts/build_demo.py`** — generates the demo's data from the source:
  commands, GUI anatomy, and the static tables `medix` ships. `--check` likewise.
- **`.github/workflows/pages.yml`** — publishes the landing page and demo to
  GitHub Pages.
- **11 tests**, the first in the project: seven for the `vanish` INI parser,
  four for the `unveil` traversal guard.
- `common_ui::is_elevated()`, `elevation_message()` and `require_elevation()`.

### Changed — elevation is checked before it is needed

All fourteen commands that drive a Windows tool requiring an administrator token
now check first and exit with a sentence naming the command and the fix, instead
of surfacing `Access is denied` from DISM or a bare exit code. `servant` (6),
`purge` (3), `ignite` (2), `titan` (2), `vanish` (1).

This closes `docs/AUDIT.md` O1, the finding behind most of the "it does not work
on Windows" reports.

### Changed — `unveil`'s traversal guard is now a function

`is_safe_output_dir()` replaces an inline condition, so the destination half of
the Zip-Slip guard can be tested. The entry-name half is still missing and is
recorded as O10.

### Fixed — found by the first CI run

- `--json` was declared per tool without `global = true` in eleven of twelve
  tools, so `purge status --json` — the form the README documents — failed with
  `error: unexpected argument found`. It is global everywhere now, and both
  positions work. The static audit could not see this; the smoke run did.

### Verified

The first CI run on `windows-latest` passed every gate: the fabricated-success
guard, the docs guard, the site and demo drift guards, `cargo test` (11 tests),
the release build, all 24 binaries present, `--help` on all 12 CLI binaries, and
a smoke run of 11 read-only commands. Ten exited 0.

### Known issues

Unchanged from 1.0.0, plus O10 (entry-level Zip-Slip) and O11 (`medix` asserts
an accreditation status in its status bar). Nine commands remain `partial`.

## 1.0.0 — 05/12/2026

First import of the twelve-tool workspace, and the first pass that makes the
tools stop reporting work they did not do.

### Added

- Workspace metadata in one place: `[workspace.package]` and
  `[workspace.dependencies]` in the root `Cargo.toml`. Version, edition, licence
  and the three shared crates are declared once, and every tool inherits them.
- `README.md`, `LICENSE`, `NOTICE`, `PRIVACY.md`, `SECURITY.md`,
  `DISCLAIMER.md`, `CHANGELOG.md`, `.gitignore`, `.gitattributes`,
  `rust-toolchain.toml`.
- `docs/AUDIT.md` — every defect found during the import, with the file, the
  evidence and the current state.
- `docs/CAPABILITY-MATRIX.md` — all 49 declared commands, what each really does,
  and whether it needs elevation.
- `docs/PLAN.md` — the phased route to a single `trestle` binary.
- `.github/workflows/ci.yml` — builds the workspace on `windows-latest`, runs
  every binary's `--help`, and records a smoke report.
- `.github/workflows/release.yml` — tags build 24 binaries and attach them to a
  GitHub Release.
- `scripts/audit_claims.py` — fails if the code's commands and the documented
  commands disagree.
- `scripts/fetch_databases.ps1` — fetches the Winapp2 rule set at the user's
  request, instead of committing it.
- `scripts/package.ps1` — builds and copies the binaries into `<tool>\bin\`.

### Changed — fabricated success replaced with honest failure

Six commands returned a success message without doing the work. Each now returns
an error that names what is missing.

- `ignite burn` reported *"Successfully formatted `<drive>` and authored bootable
  media… EFI/MBR boot sector synchronized"*. It checked that the ISO existed and
  returned. It never opened the drive. Now returns "not implemented".
- `uproot purge` returned the number of *planned* items as the number purged, and
  deleted nothing. Now returns "not implemented".
- `trim standby` and `trim cache` returned fixed success strings. Now return "not
  implemented", naming the two `NtSetSystemInformation` calls they would need.
- `servant sfc` returned *"found corrupted files and successfully repaired them"*
  when `sfc.exe` could not even be launched. It now maps SFC's documented exit
  codes (0 none, 1 repaired, 2 could not repair, 3 could not run) and reports
  what happened.
- `servant restore` returned *"restored to 100% integrity"* on the same failure.
  It now propagates the error and the exit code.
- `ignite timeout` reported the timeout set on both branches. It now fails when
  `bcdedit` fails, which in practice means "you are not elevated".

### Changed — invented numbers replaced with measured ones

- `frame list` fell back to a fabricated window (`hwnd 0x0010042A`,
  "Desktop Application", 1280×720) when enumeration found none, so `borderless`
  and `topmost` could act on a window that did not exist. An empty list is now
  returned as an empty list.
- `uproot scan` reported a hardcoded `4_850_000` bytes of residue and listed
  `C:\ProgramData\<name>` whether or not it existed. It now lists only paths that
  exist, and reports 0 bytes until a real size walk exists.
- `servant status` returned `component_store_healthy: true` unconditionally and
  invented the WinSxS size as *"directory entry count × 2 MB"*. It now runs
  `dism /CheckHealth`, reads the result, walks WinSxS for a real size, and reads
  `pending.xml` for the pending-reboot flag.
- `servant drivers` returned a fixed `42` when nothing was exported. It now
  returns the real count.
- `servant cleanup` returned a fixed `1840` MB reclaimed. It now runs DISM,
  fails on a non-zero exit, and reports 0 MB because the size is not measured.
- `titan status` invented "High Performance" as the active power plan when
  `powercfg` could not be read. It now says unknown.
- `swift hash` computed FNV-1a, printed the same 64-bit value twice to look like
  a 128-bit digest, and was described as a "cryptographic checksum". It now
  labels the output `fnv1a64:…` and refuses any algorithm other than FNV-1a with
  a message pointing at `certutil -hashfile`. **Do not use it to verify a
  download.**

### Removed

- `target/` directories (243 MB of build output) and 22 committed `.exe` files.
  Binaries belong in Releases.
- `Winapp2.ini` (1.8 MB) and `Winapp3.ini` (328 KB) from the repository, for the
  licence reasons in `NOTICE`. `vanish` reads them from `databases/`, which
  `scripts/fetch_databases.ps1` fills.

### Known issues

See `docs/AUDIT.md`. The ones that matter most: `swift copy` is not parallel
despite its description, `swift sync` ignores `--mode` and is not recursive,
`unveil` extracts only what `tar.exe` can read, `trim status` still invents the
standby and modified list sizes, `medix` is a static table rather than a records
system, and nothing checks for elevation before calling a tool that needs it.
