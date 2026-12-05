# Capability matrix

Every declared command, what it really does, and what it needs. 49 commands
across 12 tools.

Checked by `scripts/audit_claims.py`, which fails if this table and the code
disagree.

## Status words

| Status | Means |
|---|---|
| **works** | Real implementation. No elevation, no external tool. |
| **elevation** | Real, but runs a Windows tool or writes `HKLM`, so it needs an admin prompt. Without one it fails (and, since 1.0.0, says so). |
| **partial** | Does real work; a declared part of it is missing, ignored or invented. |
| **static** | Returns fixed reference data. Computes nothing. |
| **refuses** | Not implemented. Returns an error naming what is missing. Was a fabricated success before 1.0.0. |

Nothing in this table has been observed running. "works" means the code does what
the description says when read, on the evidence recorded in `AUDIT.md`. CI and
the first manual run on Windows are what turn that into a fact.

## frame — borderless windows

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `frame.list` | List running application windows | `EnumWindows` + `IsWindowVisible`, filters to titled top-level windows | — | works |
| `frame.borderless` | Make target window borderless fullscreen | `SetWindowLongPtrW` strips `WS_CAPTION`/`WS_THICKFRAME`, `SetWindowPos` to monitor bounds | — | works |
| `frame.topmost` | Toggle always-on-top | `SetWindowPos(HWND_TOPMOST/HWND_NOTOPMOST)` | — | works |
| `frame.restore` | Restore caption and borders | Re-applies the saved style bits | — | works |

## purge — debloater and privacy hardening

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `purge.status` | Inspect services, policies, packages | Reads ~20 telemetry policy values from `HKLM`/`HKCU` via `RegQueryValueExW` | — | works |
| `purge.profile` | Apply hardening profile (basic/balanced/strict) | Writes the policy values with `RegSetValueExW` | elevation | elevation |
| `purge.services` | Disable telemetry services | `sc.exe config <svc> start= disabled` per service | elevation | elevation |
| `purge.packages` | Remove sponsored AppX packages | `powershell Get-AppxPackage … \| Remove-AppxPackage` | elevation | elevation |

## titan — customisation and power

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `titan.status` | Report tweaks, timer, power plan | `powercfg /getactivescheme` + registry reads | — | works |
| `titan.godmode` | Create GodMode folder | `create_dir_all` with the `{ED7BA470-…}` name | — | works |
| `titan.tweak` | Apply or revert a tweak | `reg.exe add/delete` and `compact.exe` per tweak id | elevation (HKLM tweaks) | elevation |
| `titan.power` | Set active power plan | `powercfg /setactive` | elevation | elevation |
| `titan.timer` | Set 0.5 ms or 15.6 ms timer resolution | `winmm timeBeginPeriod`/`timeEndPeriod` | — | works |
| `titan.trim-ram` | Trim working sets and file cache | `EmptyWorkingSet` across processes (same path as `trim`) | — | works |

## trim — memory

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `trim.status` | RAM, working set, standby telemetry | `GlobalMemoryStatusEx` for RAM; `NtQuerySystemInformation` (class 80) for the standby and modified lists. Reports 0, not a guess, if the query fails | — | works |
| `trim.working-set` | Trim working sets | `EmptyWorkingSet` per process, reports MB freed | — | works |
| `trim.standby` | Flush standby list | `NtSetSystemInformation` + `MemoryPurgeStandbyList`, with the size freed measured before and after | elevation | elevation |
| `trim.cache` | Flush the modified page list | `NtSetSystemInformation` + `MemoryFlushModifiedList`. Flushes dirty pages, not the file-cache working set | elevation | elevation |

## servant — Windows servicing

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `servant.status` | Component store health | `dism /CheckHealth`, real WinSxS walk, `pending.xml` check | elevation | elevation |
| `servant.sfc` | SFC verification | `sfc.exe /scannow`, maps exit codes 0/1/2/3 | elevation | elevation |
| `servant.restore` | DISM RestoreHealth | `dism /Cleanup-Image /RestoreHealth` | elevation, internet for source files | elevation |
| `servant.appx` | Sideload AppX/MSIX | `powershell Add-AppxPackage -Path` | elevation | elevation |
| `servant.drivers` | Export third-party drivers | `pnputil /export-driver * <dir>`, counts real exports | elevation | elevation |
| `servant.cleanup` | Clean WinSxS, reset base | `dism /StartComponentCleanup`; reclaimed size reported as 0 (not measured) | elevation | elevation |

## ignite — boot configuration

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `ignite.status` | BCD entries and USB drives | `bcdedit /enum` parsed, plus drive enumeration | elevation | elevation |
| `ignite.timeout` | Set boot menu timeout | `bcdedit /timeout <n>`, reports the exit code when it fails | elevation | elevation |
| `ignite.burn` | Author bootable USB from ISO | **Nothing.** Validates the ISO exists, then refuses | raw device I/O, partition table, boot sector | refuses |

## vanish — storage cleaning

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `vanish.status` | Hardware, loaded databases, entry count | `GlobalMemoryStatusEx` + registry, reports which INI files loaded | — | works |
| `vanish.analyze` | Non-destructive junk analysis | Parses Winapp2/Winapp3/built-in rules (4,105 + 855 + built-in), expands env vars and wildcards, sizes matches | `databases/` populated | works |
| `vanish.clean` | Purge detected junk | Same scan, then deletes through `is_safe_to_delete` guards | `databases/`, elevation for machine paths | elevation |
| `vanish.cookies` | Manage browser cookies and whitelist | Finds the Chrome, Edge, Brave, Vivaldi, Opera and Firefox cookie stores, reports each one's size and age, and lists the preserve whitelist. Deleting cookies is not implemented | — | works |
| `vanish.custom` | List custom INI rules | Lists `Custom/*.ini` | — | works |
| `vanish.history` | Cleaning history and total reclaimed | Reads the local history JSON | — | works |
| `vanish.update` | Refresh the cleaner rule set | Downloads Winapp2.ini (and Winapp3.ini with `--aggressive`) from github.com/MoscaDotTo/Winapp2 through `Invoke-WebRequest`, rejects anything without the CC-BY-SA header, then swaps it in | network, write access beside the executable | works |

## uproot — uninstaller

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `uproot.list` | Installed Win32 and UWP apps | Enumerates the three `Uninstall` registry roots | — | works |
| `uproot.scan` | Scan filesystem and registry for residue | Checks four locations under `%LOCALAPPDATA%`, `%APPDATA%` and `%PROGRAMDATA%`, opens five registry keys and reports only the ones that exist, and walks the matches for a real byte total | — | works |
| `uproot.purge` | Purge residue | Deletes only the paths the scan verified, and only inside `%LOCALAPPDATA%`, `%APPDATA%` or `%PROGRAMDATA%`. Dry run unless `--yes`; the GUI asks first. Registry keys are reported, never removed | — | works |

## unveil — archives

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `unveil.detect` | Identify archive or installer format | Reads magic bytes and names the format | — | works |
| `unveil.list` | List contents without extracting | `tar.exe -tf`. Reads zip and tar; not 7z, rar or cab. Sizes are reported as 0 because `tar -tf` does not give them | `tar.exe` (Windows 10 1803+) | works |
| `unveil.extract` | Extract with Zip-Slip protection | Lists the archive with `tar -tf` first and refuses if any entry resolves outside `--out`, then extracts. A failed `tar` is an error, not a count | `tar.exe` | works |

## swift — transfer

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `swift.copy` | Copy a file, or a tree across parallel workers | One file: a 256 KiB buffered loop (a single file cannot be parallel without overlapped I/O). A tree: up to 8 workers on a shared queue; `--verify` re-reads both sides and compares FNV-1a | — | works |
| `swift.sync` | Compare or sync trees, modes diff/update/sync | Recursive. `diff` reports and changes nothing; `update` copies newer files; `sync` copies missing, newer or different-sized ones. No mode deletes | — | works |
| `swift.hash` | Cryptographic checksum | SHA-256 (the default, streamed in 64 KiB chunks) and FNV-1a, each labelled in the output. Anything else is refused | — | works |

## sonar — network

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `sonar.scan` | Scan subnet for live hosts | Sweeps all 254 addresses across 32 threads, times each connect, and reports only hosts that accepted a connection or are this machine | — | works |
| `sonar.probe` | Probe a host for open ports | Same, against one host and the given port list | — | works |

## medix — clinical reference

| Command | Claims | Does | Needs | Status |
|---|---|---|---|---|
| `medix.status` | Complete clinical report | Returns a fixed struct | — | static |
| `medix.lab` | Laboratory investigations by department | Fixed table, filterable by department name | — | static |
| `medix.conflict` | Drug-drug conflict analysis | Three fixed rules, substring match on drug names. Prints `UNVERIFIED_NOTICE` before any output: the rules were not transcribed from a cited source | — | static |
| `medix.gst` | Pharmaceutical GST summary | Fixed figures | — | static |
| `medix.audit` | Accreditation checklist | Fixed checklist items | — | static |

## Counts

| Status | Commands |
|---|---|
| works | 28 |
| elevation | 16 |
| partial | 0 |
| static | 5 |
| refuses | 1 |
| **total** | **50** |
