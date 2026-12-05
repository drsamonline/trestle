# Plan

From twelve apps that compile to one tool that tells the truth, then to one
command.

Written 5 December 2026. Every phase ends with a check that can fail — a command
whose output decides whether the phase is done.

---

## Decisions taken at import

Recorded because each one closes an option, and the reasoning matters more than
the choice.

| # | Decision | Why |
|---|---|---|
| D1 | **Name: `trestle`.** One frame, twelve tools. | A trestle is the simplest bench there is — two frames and a board, and it takes the weight of whatever you put on it. It describes the architecture (one `common_ui` frame, twelve independent domains) and reads correctly as a CLI prefix: `trestle trim status`. Chosen over the working name `ratchet` because the metaphor is the *frame everything stands on*, not another tool in the rack — and because `savehorse` already owns the bench-that-holds-work idea, so the difference has to be visible in the name. |
| D2 | **Keep twelve crates. Do not merge into one binary yet.** | The workspace already compiles. A half-finished unification would be unverifiable — there is no Windows toolchain in the environment this plan was written in. Unification is Phase 3, after CI is green and the commands are honest. |
| D3 | **Do not commit Winapp2.ini or Winapp3.ini.** | CC-BY-SA-4.0 share-alike against a PolyForm-Noncommercial codebase; Winapp3 says "please ask first". Fetch at runtime instead. See `NOTICE`. |
| D4 | **Fix fabricated success now, not in Phase 2.** | Twelve commands reported work they had not done. Shipping one commit of a known lie on a destructive path — a USB drive that was never written — is not a defensible staging decision. Signature-preserving fixes only. |
| D5 | **Reframe `medix`, do not rebuild it.** | It holds no records and has no database. Calling it "Healthcare Records" is the defect. The name stays (it is a tool), the description and the disclaimer change, and sourcing the interaction table becomes Phase 2 work. |
| D6 | **Windows x64 only.** | `common_ui` is raw Win32 FFI and every tool uses `std::os::windows`. A cross-platform story would mean rewriting all of it. Say so in the README rather than implying otherwise. |
| D8 | **`trestle` dispatches, it does not reimplement.** | The fifty command handlers live in the twelve `main.rs` files and print their own output. A single binary that reimplemented them would drift from the tools the first time either changed. `trestle` finds the right binary, passes the arguments through and returns the exit code, so there is one implementation and it is the one being tested. |
| D7 | **Version 1.0.0, no pre-release suffix.** | These are the version numbers the crates already carry. Bumping to 0.x would imply a rewrite that has not happened. |

---

## Phase 1 — Make the build and the claims true

**Goal:** CI green on `windows-latest`, and no command that needs elevation
failing with a raw exit code.

| # | Work | Done when |
|---|---|---|
| 1.1 | Push, let CI run | `cargo build --workspace --release` succeeds and all 24 binaries exist. The manifest restructure (workspace inheritance) is the first thing that can break. |
| 1.2 | Fix whatever CI finds | Every job green, including `scripts/audit_claims.py`. |
| 1.3 | Elevation helper in `common_ui` | `common_ui::is_elevated()` via `IsUserAnAdmin`; every command that needs admin checks it first and returns *"needs an elevated prompt — re-run from an Administrator terminal"* instead of a DISM exit code. Add `--elevate` to relaunch via `ShellExecuteW(…, "runas", …)`. |
| 1.4 | First tests | `cargo test` runs at least: `vanish` INI parsing against a 20-entry fixture, `unveil`'s Zip-Slip check against a crafted `../` entry, `swift`'s hash against a known FNV-1a vector, `frame`'s style-bit arithmetic. |
| 1.5 | Smoke report as an artefact | CI runs every binary's `--help` and every read-only command (`status`, `list`, `analyze`, `detect`), writes `smoke-report.md`, uploads it. A command that panics or exits non-zero on `--help` fails the job. |
| 1.6 | Per-tool READMEs | Each says what the tool does, what it needs, and links its row in `CAPABILITY-MATRIX.md`. No tool README claims more than its matrix row. |

**Phase 1 progress (1.1.0)**

| # | State |
|---|---|
| 1.1 push and watch CI | not yet — the repository has not compiled under CI |
| 1.2 fix what CI finds | not yet |
| 1.3 elevation helper | **done** — `is_elevated`, `elevation_message`, `require_elevation`; all 14 sites guarded |
| 1.3b `--elevate` relaunch | open — `ShellExecuteW(…, "runas")` |
| 1.4 first tests | **started** — 11 tests (vanish parser, unveil guard); no test has run yet |
| 1.5 smoke artefact | written, not yet observed producing a report |
| 1.6 per-tool READMEs | open (medix done) |

**Phase 1 is done when** the CI badge is green, `smoke-report.md` exists as a
downloadable artefact, `cargo test` runs the tests and they pass, and every tool's
README matches its matrix rows.

---

## Phase 2 — Finish what the help text already promises

Nine commands are `partial`. This phase makes the description true or shortens
the description.

| # | Work | Tool | Done when |
|---|---|---|---|
| 2.1 | Real SHA-256 (and MD5, SHA-1) | `swift` | `swift hash --path x --algo sha256` matches `certutil -hashfile x SHA256` byte for byte. FNV-1a stays as an explicit extra. |
| 2.2 | Real standby and cache flush | `trim` | `trim standby` drops the standby list; before/after from `SystemMemoryListInformation` shows it. Same for `trim cache`. Then `trim status` reports measured values instead of `avail/3`. |
| 2.3 | Parallel copy | `swift` | `swift copy` on a 200-file tree is measurably faster than the serial loop, and `--verify` re-reads and compares digests. |
| 2.4 | Recursive sync honouring `--mode` | `swift` | `diff` reports and changes nothing; `update` copies newer only; `sync` mirrors. Test: a nested fixture tree, three runs, three expected file counts. |
| 2.5 | More archive formats | `unveil` | At least 7z and rar via a checked external binary, or the description narrowed to "zip and tar". No silent failure on an unsupported format. |
| 2.6 | Verified residue sweep | `uproot` | Registry keys actually opened before being listed; a recursive size walk; `purge` deletes only what `scan` verified, with a `--dry-run` default. |
| 2.7 | Source or remove the interaction table | `medix` | Every drug-conflict rule cites a source and a date, or the command is removed. No middle ground: an uncited interaction table in clinical software is a liability. |
| 2.8 | `ignite burn` for real, or delete the command | `ignite` | Either raw device write via `CreateFileW(\\.\PhysicalDriveN)` with a partition table and boot sector, tested on a disposable stick, or the command is removed and the README says bootable media is out of scope. |
| 2.9 | GUI error branches | `trim`, others | No `.map()` that drops an `Err`. A failing button shows the error in the log pane. |
| 2.10 | Entry-level Zip-Slip | `unveil` | `tar -tf` first, reject any entry resolving outside `--out`, then extract. O10. |
| 2.11 | Stop asserting accreditation | `medix` | The status bar states counts it knows, not "NABH Compliant". O11. |
| 2.12 | DPI-aware layout | `common_ui` | **Done in 1.6.0.** `SetProcessDPIAware` at startup, `scale()` applied to every control rectangle, the window size and the header band, fonts scaled to match. Still to confirm on a real 150% display. |
| 2.13 | Progress bars in `sonar`, `swift`, `unveil` | GUI | They report through the status bar now. A visible bar needs the lower panel re-laid out — the log currently runs under the status bar in all three. |

**Phase 2 is done when** `CAPABILITY-MATRIX.md` contains no `partial` and no
`refuses` row that is not a deliberate, documented removal.

---

## Phase 3 — One handle

**Done in 1.9.0 and 1.10.0.** `trestle` dispatches to the tool binaries and reads
the command table out of `docs/CAPABILITY-MATRIX.md` at compile time. `ops --json`
gives the machine-readable manifest, and `doctor` reports what is missing before a
command fails.

3.4 is settled by D8: the per-tool binaries stay. The launcher runs them, so
dropping them would leave `trestle` with nothing to dispatch to, and they are what
the GUIs and the release zips are built around.

The point of the name. Twelve binaries become one command, the way `savehorse`
did it.

```
trestle <tool> <command> [--flag value]
trestle trim status
trestle vanish analyze --category "Google Chrome"
trestle ops                       # generated from the manifest
```

| # | Work | Done when |
|---|---|---|
| 3.1 | `trestle-core` crate | Holds the operation manifest: tool, command, args, status, elevation requirement. Single source of truth, generated from the same data `CAPABILITY-MATRIX.md` renders. |
| 3.2 | `apps/trestle-cli` | One binary dispatching through the manifest. The twelve `main.rs` files become thin `impl` blocks. |
| 3.3 | Unimplemented commands refuse by name | `trestle ignite burn` says "not implemented" from the manifest, not from a deep `Err` — the same contract `savehorse` uses. |
| 3.4 | Keep the 24 binaries or drop them | Decision at 3.3: either `<tool>.exe` stays as a compatibility shim, or the GUI binaries remain per-tool and only the CLI unifies. Recommend the latter — the GUIs are the product. |
| 3.5 | `trestle ops --json` | A machine-readable manifest, so the site, the docs and the matrix are all generated rather than written by hand. |

**Phase 3 is done when** `trestle ops` lists exactly the commands in the matrix,
and `scripts/audit_claims.py` checks the manifest instead of parsing twelve
`main.rs` files.

---

## Phase 4 — The desktop app

**Started in 1.12.0.** `trestle-gui` is a launcher: one window, twelve buttons,
Doctor, and a log. Each tool keeps its own window and process, so one crashing
does not take the rest with it. Embedding the tool windows in a single shell via
`SetParent` is the next step and a different risk — it makes every tool's layout
depend on the shell's.

The original sketch of this phase follows.

Twelve Win32 GUIs that each reimplement a list view, a log pane and a status bar
become one shell with a tool rail.

- One window, a left rail of twelve tools, a right pane that is either a
  generated form or a purpose-built panel.
- Keep `common_ui` as the widget layer; it is already 1,300 lines of exactly this.
- A job dock: long operations (`sfc`, `dism`, `vanish clean`) run with progress,
  cancel and a log that can be copied.
- Elevation as a visible state, not a surprise: a badge on the tools that need
  admin, and a single UAC prompt at launch rather than one per action.

---

## Enhancements worth having, in the order they earn their keep

| # | Enhancement | Why it earns its place |
|---|---|---|
| E1 | **`--dry-run` on every destructive command, on by default** | `vanish clean`, `uproot purge`, `swift sync`, `ignite burn`. The single biggest trust win available, and cheap once the manifest exists. |
| E2 | **An undo journal** | Every change writes `{action, before, after, timestamp}` to a local journal, and `trestle undo <id>` reverts registry writes, service states and power plans. `savehorse`'s `morph` already has this pattern for renames. |
| E3 | **Restore point before a writing command** | `Checkpoint-Computer` or `SRSetRestorePoint` before `purge profile`, `titan tweak`, `servant cleanup`. Slow, so opt-in with a flag, but it converts "risky" into "reversible". |
| E4 | **`trestle doctor`** | Reports what is missing before the user finds out the hard way: elevation, `tar.exe` version, `dism` presence, `databases/` populated, pending reboot. |
| E5 | **Profiles** | `trestle apply balanced` across tools — the privacy profile from `purge`, the power plan from `titan`, the trim from `trim`. One command, a named intent, a journal entry. |
| E6 | **Signed binaries** | Unsigned maintenance tools that want admin will be flagged by SmartScreen and by every cautious user. A code-signing certificate and a signed release pipeline is what makes distribution real. |
| E7 | **A landing page and a demo** | `savehorse` has both, generated from the manifest. Same pattern once Phase 3 lands. |

---

## The site and the demo are generated, not written

`index.html` and `demo/index.html` are checked in, but their data is not
hand-written:

| File | Source | Guard |
|---|---|---|
| `index.html` | `docs/CAPABILITY-MATRIX.md` via `scripts/build_site.py` | `build_site.py --check` in CI |
| `demo/index.html` | the source tree via `scripts/build_demo.py` — commands, `gui.rs` controls, `medix` tables | `build_demo.py --check` in CI |

That is deliberate: a landing page that advertises 17 working commands must fail
to build when the matrix says 15. Editing the page by hand is a bug; edit the
matrix and regenerate.

## Where this stands

Phases 1 and 2 are partly done. The elevation guard is in, there are tests for the
`vanish` INI parser and the `unveil` guard, and `swift` copy/sync plus the `trim`
memory calls were rebuilt. What is left is in the tables above, and each row has
a condition that says when it is finished.

## Standing rules for this repository

- A command that cannot do its work returns an error naming what is missing. It
  never returns a success string.
- A number in the output comes from a measurement or is 0. No plausible defaults.
- `Err(_) => Ok(...)` is a bug, in any form.
- Every row in `CAPABILITY-MATRIX.md` names the evidence for its status, and the
  status drops when the evidence does.
- If a feature cannot be verified in CI, the README says so next to the feature.
