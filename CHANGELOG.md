# Changelog

All notable changes to this project. Dates are dd/mm/yyyy.

## 1.3.0 — 05/12/2026

The UI pass: one modern theme for all twelve tools, keyboard access everywhere,
and real progress feedback on the operations that run for minutes.

### Changed — the shared theme

`Win10Theme` keeps every field it had, so no `gui.rs` had to change to pick this
up, and gains a flat Fluent light palette, a DPI scale, a secondary text colour,
semantic colours (ok / warn / bad) and two more brushes.

- DPI plumbing, not yet applied. The theme reads the display DPI from
  `GetDeviceCaps(LOGPIXELSY)` and exposes `theme.px(24)`, but nothing is scaled
  by it yet. That is deliberate: the process is DPI-unaware, so Windows already
  bitmap-scales the whole window, and scaling the font on top would multiply
  twice — 13 px text rendering at ~29 px inside a 26 px button, clipping every
  caption. Doing this properly means making the process DPI-aware and scaling the
  layout in the same change. Recorded in `docs/PLAN.md` rather than half-done.
- High-contrast fallback. If the user has a high-contrast theme on,
  `SystemParametersInfoW(SPI_GETHIGHCONTRAST)` is checked and the palette is
  replaced with the system colours. A hand-picked palette is the wrong thing to
  draw with when someone has told Windows what they need.
- ClearType quality and a proper default charset instead of `DEFAULT_GUI_FONT`
  fallbacks.

### Changed — keyboard access

Every GUI hand-rolled `while GetMessageW { TranslateMessage; DispatchMessage }`,
which delivers every keystroke to the window and none to the next control: **Tab
did nothing**. All twelve now call `common_ui::run_message_loop`, which routes
each message through `IsDialogMessageW` first. Tab, Shift-Tab, arrow keys within
a group and Enter on the default button now work. Interactive controls also carry
`WS_TABSTOP`, without which the traversal has nothing to visit.

### Added — progress, status and previews

- `begin_busy` / `end_busy`: indeterminate bar, status text, and a repaint
  *before* the blocking call, so the bar is visible while the user waits instead
  of appearing after the work is done. The bar is coloured by outcome on exit.
- `set_progressbar_marquee`, `set_progressbar_state`, `set_progressbar_percent`.
- `create_preview_pane`: a read-only, selectable multi-line pane for previews.
  Read-only rather than disabled, so the text can be copied out.
- `set_accessible_name`: Win32 exposes a control's window text as its accessible
  name, so a progress bar with no text is announced as nothing.
- `draw_rule` for hairline separators.

**`servant` got a progress bar**, because DISM and SFC run for minutes and
reported nothing until they returned. All six of its operations now show an
indeterminate bar and a status line, and colour the bar red on failure.
`sonar`, `swift` and `unveil` report the same way through the status bar.

### Fixed

- `swift`'s GUI asked for `sync --mode mirror`. Mirror was never implemented —
  the mode string was ignored — and since 1.2.0 an unknown mode is an error, so
  the button would have started failing. It now asks for `sync`.
- `servant` said "Component store restored to 100% integrity" whenever DISM
  exited zero. It says "finished successfully", which is what the exit code
  actually tells you.

## 1.6.1 — 05/12/2026

CI now opens all twelve GUI binaries once. It found a startup hang in the first
run.

### Fixed — `servant` could not paint until DISM returned

Its `WM_CREATE` called `check_health()`, which since 1.0.0 runs
`dism /Online /Cleanup-Image /CheckHealth` and walks WinSxS. The window waited
for DISM before drawing, and on a non-elevated account that is not quick. The
smoke run caught it as a 20-second timeout while the other eleven opened in under
a second; it now opens in 0.1s.

The status bar also read "Component Store State: Healthy" before anything had
been checked. Both now say the store has not been read yet, and the Scan Health
button is what reads it.

### Added — a GUI smoke test

Each GUI honours a `<TOOL>_TEST_MODE` variable that posts `WM_CLOSE` immediately
after creation. CI sets it and runs each binary, which exercises `WM_CREATE`,
every control, the DPI path and the message loop. Twelve binaries that had never
been executed are now executed on every push.

## 1.6.0 — 05/12/2026

The window now draws at the display's real resolution instead of being stretched.

### Changed — DPI

The process called neither `SetProcessDPIAware` nor any equivalent, so Windows
rendered every window at 96 DPI and bitmap-scaled the result. At 125% and 150%
that is why the text looked soft.

`enable_dpi_awareness()` now runs before the first window is created, in all
twelve GUIs. Every `create_*` helper passes its rectangle through `scale()`, so
layouts are still written in 96-DPI numbers and land correctly at any scaling.
The window sizes are scaled to match, and so is the header band — a fixed 62 px
band next to a group box that moved to 87 px would leave a gap.

Fonts scale with the layout. In 1.3.0 the font was deliberately left alone,
because scaling it while the process was DPI-unaware would have multiplied the
scale twice and clipped every caption inside its button. Both halves are in place
now.

The header painter also stopped using hardcoded colours and reads the theme's
text, dim, accent and border instead.

### Still to check

None of this has been seen on a display above 100%. The acceptance test is a 150%
screen with no clipped captions and no soft edges, and that needs a Windows
machine with the scaling turned up.

## 1.5.0 — 05/12/2026

Two commands that were marked partial now do the work they describe, and one
security guard covers the case it was named for.

### Fixed — `unveil` checks the archive, not just the destination

`extract_archive` refused an `--out` containing `..`, which is the right check
for where files land. It did not look at the names *inside* the archive, so a zip
carrying `..\..\evil.exe` went straight to `tar.exe`. The help text said
"Zip-Slip path sanitization" and half of it was missing.

It now lists the archive with `tar -tf` first and refuses the whole extraction if
any entry resolves outside the destination, naming the entry. Six unit tests
cover `is_safe_entry`: parent traversal, absolute paths, drive letters, and the
ordinary names that must still pass.

The same function returned `Ok(3)` when extraction failed, so a broken archive
looked like three files had been written. A failed `tar` is an error now, and the
count is a real walk of what landed on disk.

### Fixed — `uproot scan` looks instead of guessing

It checked two paths and reported a hardcoded 4,850,000 bytes. It also built two
registry key strings with `format!` and returned them as findings without ever
opening them — a key that does not exist is not residue.

It now checks four locations under `%LOCALAPPDATA%`, `%APPDATA%` and
`%PROGRAMDATA%`, opens five registry keys and reports only the ones that open, and
walks the matched folders for a real byte total.

### Fixed — `medix` no longer asserts an accreditation status

The status bar read "Hospital Status: NABH Compliant". Five checklist items all
marked compliant is not a hospital's accreditation status, and the tool has no way
to know one. It shows counts now.

## 1.4.3 — 05/12/2026

Three fixes to the new `vanish update`, all found by running it in CI against the
real endpoint rather than by reading it.

- `main.rs` called `update_databases` unqualified; that file imports the module,
  not its contents.
- The update arm read `args.json`; `vanish` binds the parsed arguments as `cli`.
- The section count was taken from the first 4 KB, the same slice used for the
  header check, so a 4,000-section database was reported as 8 entries.

CI now runs `vanish update` for real and checks that the file arrives, is not a
proxy error page, still carries the CC-BY-SA header, and has thousands of
sections. The first successful run downloaded 4,068 sections, 1,787 KB.

## 1.4.0 — 05/12/2026

`vanish` can now fetch its own rule set, and the prose across the repository was
rewritten to read like a person wrote it.

### Added — `vanish update`

The rule databases are not shipped with the app: Winapp2.ini is CC-BY-SA-4.0 and
Winapp3.ini asks before it is redistributed. Downloading them for your own machine
is what the licence allows, so `vanish update` does that from
github.com/MoscaDotTo/Winapp2.

- `vanish update` fetches Winapp2.ini; `vanish update --aggressive` also fetches
  Winapp3.ini.
- The file is downloaded to a staging name, checked for the CC-BY-SA header, and
  only then moved into place. A proxy error page or a redirect never replaces a
  working database.
- Downloads go through `Invoke-WebRequest`. The workspace has no HTTP client and
  adding one would pull a TLS stack into a tool that otherwise has none.
- The GUI has an Update Rules button, and the group box it sits in says where the
  files come from. Both the CLI and the GUI print the source and the licence, and
  the GUI notes that Winapp3.ini is not fetched by default.

### Fixed — a developer path in the database lookup

`find_database_path` had two hardcoded fallbacks, `G:\WORK2\OUTPUT` and
`G:\WORK2\releases\vanish`. They were the build machine's paths, they could not
match on any other machine, and they did nothing except look odd in the source.
Replaced with `databases/` beside the working directory, beside the executable,
and beside its parent.

### Changed — the writing

The README, the landing page and the module docs were rewritten in a plainer
voice. Removed: staged openers, "not X but Y" contrasts used for weight,
one-line closers that repeated the point, "honestly" as an intensifier, and a
five-step instruction list in PLAN.md that had been written as a task brief and
had gone stale. Every number and claim is unchanged.

## 1.12.0 — 05/12/2026

A window over the twelve tools.

### Added — `trestle-gui`

One window with a button per tool, a Doctor button and a log. Each button starts
that tool's own GUI, in its own process — a crash in one does not take the rest
down, and nothing about a tool's layout depends on this window.

Doctor runs `trestle.exe doctor` and prints what it says, so the window and the
command line cannot report different things about the same machine.

It uses the shared theme, the DPI scaling and `run_message_loop` like the other
twelve, so Tab moves between the buttons and the log.

### Changed

- CI builds 26 binaries and opens 13 GUI windows: the twelve tools and the
  launcher.
- Releases put `trestle.exe` and `trestle-gui.exe` in every zip.

### Not done

The tool windows are not embedded in the shell. `SetParent` would give a genuinely
single-window app, and it would also make every tool's layout depend on the
shell's window size. That is a separate change with a different failure mode, and
it is recorded in `docs/PLAN.md` rather than half-built here.

## 1.11.0 — 05/12/2026

`uproot purge` deletes, carefully. That was the last command that refused for a
reason other than "the work is genuinely not built".

### Added — `uproot purge`

It only removes paths that `scan_residue` reported, and only if they sit inside
`%LOCALAPPDATA%`, `%APPDATA%` or `%PROGRAMDATA%` and are not the root folder
itself. Anything else is listed under "refused" rather than deleted.

It is a dry run unless `--yes` is passed. The GUI asks a Yes/No question naming
the path count before it touches anything. Registry keys are reported and never
removed: that needs elevation and a recursive delete, and neither is implemented,
so the command says so instead of pretending.

CI builds a fixture under `%LOCALAPPDATA%`, runs the purge without `--yes` and
checks the file is still there, then runs it with `--yes` and checks the folder is
gone.

## 1.10.0 — 05/12/2026

`trestle doctor` reports what is missing before a command fails on it.

### Added — `trestle doctor`

Every check is something that has already cost somebody an afternoon:

- whether the twelve tool binaries are beside the launcher
- whether this process is elevated, since 16 of the 50 commands need it
- whether `tar.exe`, `dism.exe`, `powershell.exe` and `bcdedit.exe` are on PATH
- whether Winapp2.ini and Winapp3.ini have been downloaded, and how many sections
  each has
- whether a servicing operation is already waiting for a restart

It exits non-zero only when something essential is missing — the tool binaries.
Everything else is a warning, because a tool that needs a rule set you have not
downloaded yet still works. `--json` gives the same list to a script.

### Changed — Phase 3 is closed

The per-tool binaries stay. The launcher runs them, so removing them would leave
`trestle` with nothing to dispatch to. Recorded as decision D8 in `docs/PLAN.md`.

## 1.9.0 — 05/12/2026

One entry point. `trestle <tool> <command>` runs any of the fifty commands, and
`trestle ops` lists them.

### Added — the `trestle` binary

It is a dispatcher, not a reimplementation. It finds the tool's binary in its own
folder, passes the arguments through untouched and returns that binary's exit
code. The alternative — copying fifty command handlers into one `main.rs` — would
have produced two implementations of every command that drift apart the first
time either changes.

- `trestle` with no arguments lists the twelve tools and their command counts.
- `trestle ops` prints every command with its state, `--tool` and `--state` filter
  it, and `--json` emits the same data for a script.
- `trestle <tool> <command> [flags]` runs that command. The tools still work on
  their own, so nothing depends on the launcher.
- An unknown tool name is refused with the list, and a missing binary says which
  file it expected and where.

The command table is read from `docs/CAPABILITY-MATRIX.md` at compile time with
`include_str!`, so the launcher, the landing page and the audit script all read
the same document.

### Changed

- Releases now put `trestle.exe` in every zip, beside that tool's two binaries.
- CI builds 25 binaries instead of 24 and runs `trestle ops` and
  `trestle trim status` against them.

## 1.8.0 — 05/12/2026

`swift hash` computes SHA-256, which was the last command marked partial. Nothing
is partial now.

### Added — SHA-256

Written out in `swift/src/core.rs` rather than pulled in: the workspace depends on
clap and serde and nothing else, and a checksum is not a reason to add a TLS-sized
tree. It streams in 64 KiB chunks, so hashing an ISO does not mean loading it into
memory.

`swift hash` defaults to `sha256` and prints `sha256:<64 hex>`. `--algo fnv1a`
still gives the fast non-cryptographic hash, labelled as such. Anything else is
refused with a pointer at `certutil`.

Five tests cover it: the published vectors for empty input and for "abc", that the
digest is identical however the input is chunked, the 55/56/63/64/65-byte padding
boundaries, and the FNV-1a vector.

### Changed — the `medix` interaction table says what it is

Three drug-conflict rules were written from memory with no source recorded, and
the tool called itself a "conflict analysis engine". `UNVERIFIED_NOTICE` is now
printed before any interaction output, in both the CLI and the GUI, and the rules
are described as sample data. Whether to license a real dataset and cite it, or
remove the command, is still open — this makes the current state honest in the
meantime.

## 1.7.0 — 05/12/2026

The last two commands marked partial were not partial. They were fabricated, and
both are real now.

### Fixed — `sonar scan` never scanned the subnet

It probed five hardcoded addresses, invented hostnames for them
("Gateway-Router", "host-2.lan"), reported a fixed 2 ms latency, and added port 80
to any host that looked alive without one. It reported five hosts scanned out of
a /24 and never touched the other 249.

It now sweeps all 254 addresses across 32 threads, times each connect, and reports
only hosts that accepted a connection or are this machine. A malformed subnet is
an error instead of a silent fallback to 192.168.1.

### Fixed — `vanish cookies` never read a cookie

It checked whether a Cookies file existed and then returned thirteen hardcoded
domain names — or five different hardcoded names labelled "System Browser" if no
browser was installed. None of it came from the machine. The `--purge` flag
printed "purged N tracking cookies" and deleted nothing.

It now finds the real stores for Chrome, Edge, Brave, Vivaldi, Opera and Firefox,
reports each one's size and how long since it changed, and lists the preserve
whitelist. Reading the domains inside a store needs SQLite, which this build does
not link, so `--purge` refuses and says why.

### Changed — `unveil list` is marked as working

It reads zip and tar through `tar.exe` and always did. The matrix said partial
because "list contents" was read as "list any archive"; the description now names
the formats it handles.

### Changed — Pages publishes only the assets

The whole of `docs/` was being uploaded after the QR fix. Only `docs/assets/` is
published now; the markdown stays on GitHub.

## Unreleased

### Fixed

- The Pages workflow assembled `_site` from `index.html`, `demo/` and the licence
  files, and never copied `docs/`. The support block's UPI QR lives at
  `docs/assets/upi-qr.svg`, so the published page pointed at a file that was not
  uploaded and the image came out broken. `docs/` is copied now.
- The landing page's install panel said 14 commands need an admin prompt. It is
  16 since `trim standby` and `trim cache` were implemented.

### Added

- Support block, matching the pattern the other drsamonline repositories use:
  `<!-- support:sweep -->` plus a table in `README.md`, and a Support section on
  the landing page with the UPI QR, GitHub Sponsors, Ko-fi, PayPal, the book
  store, the project index and email. The QR is `docs/assets/upi-qr.svg`.

## 1.2.1 — 05/12/2026

A patch release for the compile error in 1.2.0, plus the first functional test in
CI.

### Fixed

- `swift/src/core.rs` used `dst.display()` in the directory branch of
  `copy_files`, where `dst` is a `&str`; only `dst_root` is a `Path`. Caught by CI
  on the first run of 1.2.0 — the build environment here has no Rust toolchain, so
  CI is the only place this could have been caught.

### Added — CI proves the copy code works

`ci.yml` now runs a functional step after the build. It builds a nested fixture,
copies it with `--verify`, and asserts:

- all three files, including `a\b\three.txt`, arrived with the right contents
- `sync --mode diff` on the identical tree reports `0 of 3 files would be copied`
  and changes nothing
- `sync --mode update` copies a file that is newer at the source, and only that one
- an unknown mode exits non-zero
- FNV-1a is identical across a copy and labelled `fnv1a64:<16 hex>`
- `--algo sha256` is refused rather than answered with an FNV value

Two bugs in the test itself were found and fixed the same way it catches code
bugs: comparing printed lines instead of digests, and letting the deliberate
`sha256` refusal leak its exit code into the step.

## 1.2.0 — 05/12/2026

Four of the nine `partial` commands become real, and the two that refused for a
missing kernel call now work.

### Changed — `swift` actually copies in parallel

- `swift copy` on a **directory** walks the tree recursively and copies the files
  across up to 8 worker threads pulling from a shared queue, with per-file errors
  collected and reported. A single file is still copied sequentially, because a
  single file cannot be parallelised without overlapped I/O — and the help text
  now says so instead of claiming otherwise.
- `swift copy --verify` re-reads both sides and compares FNV-1a across the whole
  tree, and fails naming the first file that does not match.
- `swift sync` is recursive and honours `--mode`: `diff` reports what would change
  and touches nothing, `update` copies files that are newer at the source, `sync`
  copies missing, newer or different-sized ones. An unknown mode is an error, not
  a silent default.

### Changed — `trim` measures memory instead of inventing it

- `trim status` reads the standby and modified list sizes from
  `NtQuerySystemInformation(SystemMemoryListInformation)`. They were
  `available / 3` and a flat 128 MB. On a failed query the fields report 0, and
  the API-failure fallback reports zeros rather than a fabricated 32 GB machine.
- `trim standby` is implemented: `NtSetSystemInformation` +
  `MemoryPurgeStandbyList`, reporting the megabytes actually returned to the free
  pool, measured before and after.
- `trim cache` is implemented as `MemoryFlushModifiedList` — it flushes dirty
  pages to disk. The old help text said "system file cache", which is a different
  thing; the command now says what it does and the summary line notes that the
  file-cache working set is not separately purged.
- Both flushes need `SeProfileSingleProcessPrivilege`, so both now check for an
  elevated prompt first, taking the guard count from 14 to 16.

### Fixed — `trim`'s GUI stopped swallowing errors

The profile buttons used `.map(|msg| log(msg))`, which dropped the `Err`. A
failing step logged nothing and the summary still said "complete". Every step now
reports both outcomes, and the summary says "Profile steps finished".

### Changed — the landing page counters are generated

The hero figures (tools, commands, working, refusing) are written by
`scripts/build_site.py` from the matrix, so the page cannot claim 17 working
commands while the matrix says 20.

### Known issues

`swift hash` is still FNV-1a (O3-adjacent, labelled), `unveil` still extracts only
what `tar.exe` reads, `uproot scan` still constructs registry keys it does not
open, `unveil` still checks the destination rather than the entry names (O10), and
`medix` still asserts an accreditation status in its status bar (O11) and ships an
uncited interaction table (O7).

## 1.1.0 — 05/12/2026

The repository gets its name, a landing page, an interface demo, and the first
real code improvements.

### Added

- `index.html` — the landing page. Blueprint aesthetic, a technical elevation
  of the trestle, and a **status ledger of all 49 commands** that is generated
  from `docs/CAPABILITY-MATRIX.md` rather than written by hand.
- `demo/index.html` — an interface preview with two modes. The terminal
  accepts the real command grammar and prints real help text; the Interface tab
  renders each tool's window from the real control labels in its `gui.rs`
  (group boxes, button captions, checkbox labels, list-view columns, status bar).
  It runs nothing, and says so in a banner that cannot be scrolled away.
- `scripts/build_site.py` — generates the landing page's command data from
  the matrix. `--check` fails if the page has drifted.
- `scripts/build_demo.py` — generates the demo's data from the source:
  commands, GUI anatomy, and the static tables `medix` ships. `--check` likewise.
- `.github/workflows/pages.yml` — publishes the landing page and demo to
  GitHub Pages.
- 11 tests, the first in the project: seven for the `vanish` INI parser,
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
