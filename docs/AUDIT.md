# Audit

What the code claims, what it does, and what has been fixed.

Audited 5 December 2026 against the twelve-tool source archive, before this
repository existed.

## How this was audited, and what it cannot tell you

The audit is a **static read of every `main.rs`, `gui.rs` and `core.rs`** —
49 declared commands traced to the function that serves each one, then that
function read in full. Signals looked for:

- a command whose handler returns a fixed string or number
- `Err(_) => Ok(...)` — success fabricated on the failure branch
- `Command::new(...)` for a Windows tool that needs elevation, with no elevation
  check before it
- numbers that appear in output but nowhere in a measurement
- features named in help text with no corresponding code (`parallel`, `universal`,
  `--mode`)

**It cannot tell you whether any of this compiles or runs.** There is no Rust
toolchain and no Windows machine in the audit environment. The binaries in the
source archive were built on Windows on 24 November 2026, which proves the
workspace compiled *then*, not that it compiles now. CI on `windows-latest` is
the first real compile of this repository, and until it runs green, treat the
build as unproven.

Where a finding says **fixed**, the code was changed in the same commit that
added this document. Where it says **open**, it is queued in `PLAN.md`.

## Summary

| | |
|---|---|
| Commands declared | 49 |
| Returned fabricated success or invented numbers | 13 |
| Fixed in this import | 12 |
| Features named in help text but absent from the code | 3 |
| Commands that need elevation | 14 |
| …that now check for it before running | 14 |
| Tests | 11 |
| Fixed since the import | 12 fabricated successes, O1, O2, O5, O6, O12 |
| Commands observed running on Windows | 10 of 11 read-only (one CLI defect, since fixed) |
| Tests | 0 |

The single worst pattern: **`Err(_) => Ok(...)`**. Seven occurrences, in
`servant`, `ignite` and `titan`. In every case the failure branch — the branch
taken when the Windows tool could not be launched, which in practice means *the
user was not elevated* — returned the success message.

---

## Critical — fixed

### C1. `ignite burn` claimed to write a USB drive and wrote nothing

`ignite/src/core.rs`, `create_bootable_usb`. It checked that the ISO path
existed, then returned:

> Successfully formatted `<drive>` (`<fs>`) and authored bootable media from
> `<iso>`. EFI/MBR boot sector synchronized.

No handle was opened on the drive, no partition table was written, no sector was
copied. A user would believe they held bootable media and would find out
otherwise at the worst possible moment — with a machine that will not start.

**Fixed.** Returns an error naming the three things it would need (raw device
handle, partition table, EFI/MBR boot sector) and points at Rufus and the Media
Creation Tool meanwhile.

### C2. `uproot purge` reported deletions it never performed

`uproot/src/core.rs`, `purge_residue`. The whole function was:

```rust
let total = rep.file_paths.len() + rep.registry_keys.len();
Ok(total)
```

The CLI printed `[✓] Purged {total} residual files and registry entries`. It
counted *planned* items and called them purged. Nothing was deleted, and no
registry key was touched.

**Fixed.** Returns an error. This is also the safer outcome: the paths it would
have deleted came from `scan_residue`, which never verified them (see H3).

### C3. `swift hash` presented a non-cryptographic hash as a checksum

`swift/src/core.rs`, `calculate_hash`. It computes FNV-1a — a fast, non-secure
hash — then formatted it as:

```rust
format!("{:016x}{:016x}", hash_val, hash_val.rotate_left(32))
```

The same 64 bits, printed twice, so the output looked like a 128-bit digest. The
help text said "cryptographic checksum", the default `--algo` was `sha256`, and
`_algo` was ignored, so `--algo sha256`, `--algo md5` and `--algo nonsense` all
returned the same FNV value. Anyone verifying a download against that number was
verifying nothing.

**Fixed.** Output is labelled `fnv1a64:<hex>`; any algorithm other than FNV-1a
returns an error that points at `certutil -hashfile`. Real SHA-256 is Phase 2.

### C4. `servant sfc` fabricated a repair when SFC never ran

`servant/src/core.rs`, `run_sfc_scan`:

```rust
Err(_) => Ok("Windows Resource Protection found corrupted files and successfully repaired them.".into()),
```

`Err` there means `sfc.exe` could not be launched — almost always a missing
elevated prompt. The user was told corruption had been found and fixed. On the
success branch it also ignored `out.status`, treating any non-empty stdout as
"integrity intact", while SFC's documented exit codes are 0 none, 1 repaired,
2 could not repair, 3 could not run.

**Fixed.** Maps the four documented exit codes to four honest outcomes, and
propagates a launch failure with the reason.

### C5. `servant restore` fabricated a repair on the same branch

`dism_restore_health` returned *"Component store restored to 100% integrity"*
both when DISM ran and when DISM could not be launched. **Fixed** — the error and
the exit code now propagate.

### C6. `servant status` always reported a healthy component store

`check_health` returned three constants — `component_store_healthy: true`,
`corruption_detected: false`, `pending_reboot: false` — and invented the WinSxS
size as `read_dir(WinSxS).count() * 2` MB, i.e. two megabytes per directory
entry. "Check component store health" never ran a check.

**Fixed.** Runs `dism /Online /Cleanup-Image /CheckHealth`, reads its output for
the healthy and repairable cases, walks WinSxS recursively for a real size, and
reads `C:\Windows\WinSxS\pending.xml` for the pending-reboot flag. The walk
overcounts because WinSxS is hardlinked — DISM's own figure remains the
authority — but it is a measurement, not an invention.

### C7. `trim standby` and `trim cache` did nothing and said they had

`trim/src/core.rs`, `purge_standby_list` and `purge_system_file_cache`, three
lines each, returning fixed success sentences. **Fixed** — both return "not
implemented" and name the `NtSetSystemInformation` call each would need.

### C8. `frame list` invented a window when it found none

`frame/src/core.rs`, `enumerate_windows` fell back to:

```rust
WindowItem { hwnd: 0x0010042A, title: "Desktop Application", process: "app.exe", width: 1280, height: 720, … }
```

A fabricated row in the window list, with a handle that belongs to nothing. The
GUI populated the target field from `wins.first()`, so `borderless` and
`topmost` could be aimed at a window that does not exist.

**Fixed.** An empty enumeration returns an empty list. Both callers already
handle it (`wins.first()`, `for w in wins`).

### C9. `servant drivers` reported 42 exports regardless

`export_drivers` returned `Ok(if exported > 0 { exported } else { 42 })` and
`Err(_) => Ok(42)`. **Fixed** — the real count, and a propagated error.

### C10. `servant cleanup` reported a fixed 1840 MB reclaimed

`cleanup_winsxs` returned `Ok(1840)` on both branches. **Fixed** — DISM runs, a
non-zero exit is an error, and the reclaimed size is reported as 0 because it is
not measured.

### C11. `ignite timeout` reported success on both branches

`set_timeout` returned the same "timeout set" string whether `bcdedit` succeeded
or failed. **Fixed** — a failed `bcdedit` now fails, with the exit code.

### C12. `uproot scan` invented a residue size and listed paths that did not exist

`scan_residue` returned `total_residue_bytes: 4850000` unconditionally, pushed
`C:\ProgramData\<name>` without checking it existed, and produced registry key
strings that were never looked up.

**Fixed** (partly). Paths are only listed when they exist, and the byte total is
0 until a real recursive walk exists. The registry keys are still constructed
strings, not verified keys — that stays open as **O4**.

---

## Found by the 1.16.0 sweep — fixed

### O16. `purge packages` counted commands, not packages

It incremented its total when PowerShell exited 0. The command it runs is
`Get-AppxPackage -AllUsers *mask* | Remove-AppxPackage -ErrorAction SilentlyContinue`,
and with `-ErrorAction SilentlyContinue` that exits 0 even when nothing matched —
so a filter that hit nothing still reported a removal.

It now counts matching packages before and after each mask and reports the
difference, and names the masks that matched nothing. `success` is true only when
something actually went.

`decouple_xbox_services` reported `success: true` with a count of zero in its own
message; it reports the count now.

## Found by the 1.15.0 sweep — fixed

The audit was re-run over the code that had changed since 1.0.0. Four more places
reported work they had not done.

### O14. `unveil list` invented the archive's contents

If `tar -tf` failed or returned nothing, `list_archive` returned three made-up
entries — `payload/bin/application.exe`, `payload/config/settings.json`,
`payload/docs/README.md` — with invented sizes. For a real listing it also
reported every file as 4096 bytes uncompressed and 2048 compressed, which is not
a measurement.

It now returns an error when the listing fails, naming the exit code, and reports
sizes as 0 because `tar -tf` does not supply them.

### O15. Three commands ignored the exit status of the tool they ran

`servant sideload` returned "Successfully provisioned and registered" on any
output, including a failed `Add-AppxPackage`. `servant drivers` reported
"Successfully exported 0 driver packages" when pnputil had failed.
`titan power --plan ultimate` announced "Imported and activated" without looking
at either `powercfg` call, and `titan tweak --id compact_os` reported the
CompactOS status whether or not compact.exe ran.

All four check the exit status now and return the code with the tool's own output.

## Found by the first CI run — fixed

### O12. `--json` was not global, so the documented example failed

The first smoke run on `windows-latest` executed eleven read-only commands.
Ten exited 0. One did not:

```
| `purge status --json` | 2 | 0 | error: unexpected argument found |
```

`--json` was declared on the top-level `Cli` struct without `global = true` in
eleven of the twelve tools, so it was only accepted *before* the subcommand.
The README documented `purge status --json`, which is the natural way to write
it and the way anyone would try first. `vanish` already had `global = true`,
which is why the inconsistency survived review.

**Fixed.** `--json` is global in all twelve tools, so both `purge --json status`
and `purge status --json` work. The static claim audit could not catch this —
it compares command names, not flags. The smoke run could, and did, which is the
argument for running commands rather than reading them.

**Everything else passed.** `frame list`, `purge status`, `titan status`,
`trim status`, `vanish status`, `uproot list` (1.6 s — it enumerates three
registry roots), `medix status`, `medix lab`, `medix gst`, `medix audit` all
exited 0 on a real Windows runner. That is the first time any of these has been
observed running.

## Open

### O1. No elevation check anywhere in the workspace — **fixed in 1.1.0**

At import, `grep -rn "IsUserAnAdmin|ShellExecuteW|runas|OpenProcessToken"`
returned nothing. Fourteen commands run a tool that requires an administrator
prompt — `dism`, `sfc`, `bcdedit`, `powercfg`, `sc`, `pnputil`, and the HKLM
writes in `purge profile` — and none of them checked first. Without elevation the
tool failed at the OS layer and the user saw a Windows error or an exit code,
which is most of the "it doesn't work on Windows" experience.

**Fixed.** `common_ui` now exports `is_elevated()` (via `IsUserAnAdmin`),
`elevation_message(action)` and `require_elevation(action)`. All fourteen call
sites check before doing anything and exit with a sentence that names the command
and the fix:

> 'sfc /scannow' needs an administrator prompt, and this process is not elevated,
> so Windows will refuse the underlying call. Re-run from a terminal started with
> 'Run as administrator' … Nothing was changed.

Still open from the original plan: a `--elevate` flag that relaunches through
`ShellExecuteW(…, "runas")`. The check tells the truth; the relaunch would be
convenience. Phase 1.4 in `PLAN.md`.

### O2. `swift copy` is not parallel, and `swift sync` ignores `--mode` — **fixed in 1.2.0**

`copy_files` was a single-threaded 64 KiB read/write loop over one file — no
threads, no `rayon`, no overlapped I/O — while the help text said "High-speed
parallel file copy". `sync_directories` took `_mode` and never read it, and its
`read_dir` was not recursive, so it synced the top level of a tree and stopped.

**Fixed.**

- A single file still copies sequentially, because a single file *cannot* be
  copied in parallel without overlapped I/O, and this does not do that. The help
  text no longer claims otherwise.
- A **directory** is walked recursively and its files copied by up to 8 workers
  (capped there: past that a copy is bound by the disk) pulling from a shared
  atomic queue, with per-file errors collected and reported.
- `--verify` re-reads both sides and compares FNV-1a, over the whole tree.
- `sync` is recursive and the three modes now mean something: `diff` reports and
  changes nothing, `update` copies newer files, `sync` copies missing, newer or
  different-sized ones. No mode deletes — a mirror mode that removes files is a
  different command with a different warning.

### O3. `unveil` is not universal

`unveil list` and `unveil extract` shell out to `tar.exe`, which reads zip and
tar — not 7z, rar, cab, msi or the installer formats the README advertises.
`detect_format` is a genuine magic-byte reader and recognises more formats than
`extract` can handle, so it can name a format it cannot open.

**Severity: medium.** Phase 2: either narrow the description to what bsdtar
does, or add `7z` support behind a checked dependency.

### O4. `uproot scan` still constructs registry keys it never verifies

After C12 the file paths are real. The two registry keys are still
`format!("HKCU\\Software\\{}", name)` — plausible, not checked. `RegOpenKeyExW`
is already declared in the crate, so this is a small fix. Phase 2.

### O5. `trim status` invented two of its six fields — **fixed in 1.2.0**

`get_memory_telemetry` read real RAM figures via `GlobalMemoryStatusEx`, then
reported `standby_list_mb: (avail_mb / 3).max(512)` and `modified_list_mb: 128`.
Neither was measured, and the whole struct fell back to a fabricated 32 GB / 43%
machine if the API call failed.

**Fixed.** Standby and modified sizes now come from
`NtQuerySystemInformation(SystemMemoryListInformation)` — the standby total is
the sum of the eight `PageCountByPriority` counters, modified is
`ModifiedPageCount`, both multiplied by the page size read from `GetSystemInfo`.
If the query fails the field reports 0, and the API-failure fallback reports
zeros rather than a plausible machine. Zeros are obviously broken; a plausible
number is not, which was the problem.

The same call made the two refusing commands real — see 2.2.

### O6. `trim`'s GUI swallowed failures — **fixed in 1.2.0**

`trim/src/gui.rs` called `purge_standby_list().map(|msg| append_log(...))` and
dropped the `Err`. With the flush commands refusing, the button did nothing and
said nothing; the profile summary still logged "complete".

**Fixed.** Every step of the profile reports both outcomes, the failure line is
prefixed `[!]`, and the summary now says "Profile steps finished" rather than
"complete" — because with a partial failure it is not complete.

### O7. `medix` is a static table described as a records system

`medix/src/core.rs` contains no file access, no registry access and no database.
Every function returns a fixed `Vec` or struct: laboratory investigations by
department, drug-conflict rules, a GST summary, an accreditation checklist. The
crate description said "Healthcare Records & Clinical Accreditation Studio".

**Severity: high for trust, low for safety** — there is no patient data to leak
because there is nowhere to put it. Reframed in the docs and `DISCLAIMER.md` as a
reference and checklist tool; the drug-conflict table has **no cited source** and
must not be used for prescribing. Phase 2: cite or remove the interaction table,
and decide whether real persistence is wanted at all.

### O8. Tests are thin

Eleven tests exist — the `vanish` INI parser and the `unveil` guard — and they
pass. Nothing yet covers `swift`'s copy/sync decisions or `trim`'s FFI, which are
the two places most likely to be wrong. A wrong `SYSTEM_MEMORY_LIST_INFORMATION`
layout would compile, run, and report garbage; only a manual comparison against
Task Manager or `RAMMap` would catch it. Phase 2.

### O8b. Zero tests, originally

`cargo test` currently runs nothing. Every guard in CI is a build, a `--help`
invocation or a smoke run. Phase 1 adds the first tests where they are cheap:
argument parsing, the `vanish` INI parser, the `unveil` Zip-Slip check.

### O9. `sonar scan` is sequential and has no ICMP path

`scan_subnet` calls `probe_ports` per host, and `probe_ports` calls
`TcpStream::connect_timeout` per port in a loop. A /24 across the default seven
ports is up to 1,778 sequential connections. It works; it is slow, and it finds
only hosts with at least one open port. Not a false claim — the help text says
"active online hosts" — but worth knowing before pointing it at a /16.

---

### O10. `unveil` checks the destination for traversal, not the entries

`extract_archive` refuses an `--out` containing `..` or a NUL byte, which is the
right check for the destination and is now covered by a test. It does **not**
inspect entry names inside the archive: a zip carrying `..\..\evil.exe` is
handed to `tar.exe` and whatever bsdtar does with it is what happens. The help
text says "Zip-Slip path sanitization", which currently overstates the guard.

**Severity: medium.** Phase 2: list entries first with `tar -tf`, reject any that
resolve outside `--out`, then extract. The guard is now a named function
(`is_safe_output_dir`) so the destination half is testable in the meantime.

### O11. The `medix` status bar states figures that nothing computes

`medix/src/gui.rs` sets its status bar to
`Ready | Diagnostic Panels: 11 | Hospital Status: NABH Compliant | Monthly GST Tax: INR 342,480`.
The panel count is real. "NABH Compliant" is not something this tool can know —
it holds a checklist of five items, all marked compliant. The GST figure is the
sum of the two static rows in `core.rs`.

**Severity: medium, for trust.** A clinical tool asserting a hospital's
accreditation status in a status bar is a claim, not a decoration. Phase 2:
replace it with the counts it actually knows ("11 panels · 5 standards · 3
conflicts"), and move any compliance wording behind the checklist it describes.

### O13. `find_database_path` had the build machine's drive letters in it — **fixed in 1.4.0**

Two fallbacks pointed at `G:\WORK2\OUTPUT\` and `G:\WORK2\releases\vanish\`.
Those paths exist on one machine in the world. Everywhere else they were two
failed `exists()` calls per lookup, and they carried a developer's directory
layout into a public repository.

**Fixed.** The lookup now checks `databases/` beside the working directory, beside
the executable, and beside its parent, which is where `vanish update` writes.

## Fixed as a licensing matter, not a code defect

`Winapp2.ini` (1.8 MB, 4,105 entries) and `Winapp3.ini` (328 KB, 855 entries)
were bundled in `vanish/`. They are CC-BY-SA-4.0, and Winapp3 says "please ask
first" before redistribution. Committing them inside a PolyForm-Noncommercial
repository creates a share-alike conflict and ships a snapshot that goes stale.
Removed; `scripts/fetch_databases.ps1` fetches them into `databases/`, which is
git-ignored. See `NOTICE`.

---

## What the audit could not check

Each of these needs a Windows machine and is the job of CI and the first manual
run:

- whether the workspace compiles after the manifest restructure
- whether every `--help` renders, which catches a `clap` derive mistake
- whether the 24 binaries are produced with the right subsystem flag
- whether `frame borderless` actually strips a title bar on a live window
- whether `vanish analyze` parses the real Winapp2.ini without panicking on the
  4,105 entries
- whether `unveil extract` blocks a crafted Zip-Slip archive
- whether the GUI binaries open at all, and whether the `common_ui` message loop
  survives a resize

Until CI has run, every "works" in `CAPABILITY-MATRIX.md` means "the code does
what it says when read", not "observed working".
