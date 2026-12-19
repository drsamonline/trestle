# One Windows engine: the overlap map, and which engine

**Recorded 2026-12-19 by the integration plan (P2-07). Owner: DR SOHIL MOMIN.**
**Status: mapped and decided. No code was ported by this pass — the porting order is below.**

## What P2-07 asked

> Windows-care overlap mapped; one engine chosen.

The plan's phrasing (Part 2.5) was "one engine behind `trestle`, ULTIMATE-WINDOWS-OPTIMIZER and
GENTOOL instead of three overlapping tool sets". Read against the three repositories, **two of
them overlap and one does not**. That correction is the first result.

## The three, as they actually are

| | `trestle` | `ULTIMATE-WINDOWS-OPTIMIZER` (UWO) | `GENTOOL` |
|---|---|---|---|
| Language | **Rust**, one binary | **PowerShell**, 25 scripts | Python + docs, a CLI |
| Surface | **12 tools, 49 commands** (`docs/CAPABILITY-MATRIX.md`, checked by `scripts/audit_claims.py`) | 25 standalone scripts, `UWO.psm1` module | profiles, recipes, `apply-profile`, `apply-recipe`, `audit-deps`, binary patching |
| Contract | one subcommand grammar, one test suite | each script its own entry point; a shared `Common-Functions.ps1` | JSON profiles and recipes, `--dry-run`, `--json` |
| Job | Windows care: clean, debloat, tweak, trim, repair, inspect | Windows care: clean, debloat, optimise, **rollback** | **patch and package applications** |

## The overlap, command by command

| Capability | `trestle` | UWO | Verdict |
|---|---|---|---|
| Temp/prefetch/disk clean | `vanish` (Winapp2 rule set) | `Cleanup-System.ps1`, `Cleanup-Backups.ps1` | **duplicate** — trestle's rule set is data, UWO's is scripted |
| Debloat, sponsored apps | `purge` | `Optimize-Debloat.ps1`, `Permanent-Debloat.ps1` | **duplicate** |
| Tweaks, power plans, timer | `titan` | `Optimize-Daily-Home.ps1`, `Optimize-Extreme.ps1`, `Optimize-Streaming.ps1` | **duplicate**, three profiles against one command |
| Repair (SFC/DISM) | `servant` | `Verify-System.ps1` | **duplicate** |
| Memory trim | `trim` | `Performance-Monitor.ps1` (observes) | partial — different verbs |
| Uninstall residue | `uproot` | — | trestle only |
| Boot config | `ignite` | — | trestle only |
| Archives | `unveil` | — | trestle only |
| File sync | `swift` | — | trestle only |
| Subnet/port scan | `sonar` | — | trestle only |
| Window borders/topmost | `frame` | — | trestle only |
| Reference tables (lab, GST…) | `medix` | — | trestle only |
| **Rollback / undo** | **planned only** — `docs/PLAN.md` E2, "an undo journal" | **built** — `System-Rollback.ps1`, `Undo-All-Changes.ps1` | **UWO only, and it is the one thing worth keeping** |
| Compatibility check, hardware detection | — | `Compatibility-Check.ps1`, `Hardware-Detection.ps1` | UWO only |
| Profile/recipe patching, binary patching | — | — | **GENTOOL only — a different job** |

## The decision

**`trestle` is the engine.** Reasons, in the order they decided it:

1. **One binary with one grammar.** 49 commands behind one subcommand surface and one test suite,
   against 25 PowerShell entry points that each begin again. A single engine is what makes a
   shared safety model possible.
2. **The overlap is already on trestle's side.** Every capability UWO has that trestle also has,
   trestle has as a command in a grammar; the reverse is not true for the eight trestle-only
   capabilities.
3. **The capability matrix is machine-checked.** `docs/CAPABILITY-MATRIX.md` is verified by
   `scripts/audit_claims.py`, which fails when the table and the code disagree. An engine whose
   claims are checked is the one to extend.

**What UWO contributes, and it is not nothing:** the **undo journal is already planned in
trestle** (`docs/PLAN.md` E2 — "every change writes `{action, before, after, timestamp}` to a
local journal, and `trestle undo <id>` reverts"), and UWO has the working behaviour to port:
`System-Rollback.ps1` and `Undo-All-Changes.ps1`. So the port runs **from UWO into trestle's E2**,
and E2 is promoted from a nice-to-have to the first thing to build, because a Windows tweaker with
no undo is the tool this whole consolidation exists to avoid shipping twice.

## GENTOOL is not part of this

GENTOOL applies profiles and recipes to an *application directory* and patches binaries. That is
not Windows care; it overlaps trestle on nothing but the word "Windows". Folding it in would put
an installer patcher inside a system tweaker, which is a worse tool than either. **It stays
separate, and the plan's "three overlapping tool sets" is corrected to two.**

## The porting order

| Step | What | Why first |
|---|---|---|
| 1 | `trestle` E2 — the undo journal and `trestle undo` | every other port needs it to be safe |
| 2 | UWO's rollback behaviour into E2, with a test that reverts a registry write | the only UWO capability trestle lacks |
| 3 | `titan` absorbs the three UWO optimise profiles as named profiles of one command | three scripts become one grammar |
| 4 | `vanish` takes `Cleanup-Backups.ps1`'s target list if it is not already covered | data, not code |
| 5 | UWO archived with a pointer here, once 1–4 pass | the record survives the repository |

## What this pass did not do, and why

Nothing was ported: every step above is Rust in `src/`, and the machine that wrote this had no
Rust toolchain. **A port that cannot be compiled is not a port**, and this plan has already
recorded that lesson three times. What it did do is the part that needed reading rather than
building: the map, the decision, the order, and the correction to the premise.

## Done when

- `trestle undo <id>` reverts a registry write, a service change and a file move, each with a test.
- `titan` runs the three UWO profiles as profiles, and the old scripts are gone.
- `ULTIMATE-WINDOWS-OPTIMIZER`'s README says where its behaviour went, and points here.
