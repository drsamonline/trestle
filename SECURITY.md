# Security policy

## Reporting a vulnerability

Email **sohilmomin2000@gmail.com** with `trestle security` in the subject line.
Do not open a public issue for anything that could damage a user's machine or
data.

Please include:

- the tool and command (`ignite burn --iso ... --drive ...`)
- what you expected, and what happened
- the Windows build, and whether the prompt was elevated
- output with `--json` where the command supports it

You should get a reply within seven days. There is no bug bounty.

## What counts as a security issue here

This is not a network service and has no authentication, so the usual categories
are mostly absent. What matters instead:

| Category | Example |
|---|---|
| Destructive action without confirmation | A command deleting more than it reported |
| Fabricated success on a destructive path | Reporting a USB drive written when it was not |
| Path traversal on extraction | `unveil extract` writing outside `--out` |
| Unsafe rule evaluation | A cleaner rule that resolves to a system directory |
| Elevation abuse | Silently requesting admin, or running elevated commands the user did not ask for |
| Command injection | User input reaching a shell without quoting |
| Licence or data violation | A build that bundles a database it may not redistribute |

The last two are worth naming because both have already happened in this
project's history: `docs/AUDIT.md` records a fabricated `Ok()` on a destructive
path, and the Winapp2 database had to be removed from the repository for licence
reasons.

## Supported versions

The project is pre-release. Only the tip of `main` is supported. Fixes ship
there, not as backports.

## Scope notes for anyone reviewing

- `common_ui` contains `unsafe` FFI declarations. Every one is a direct binding
  to a documented Win32 function; the risk lives in how callers use them.
- `unveil extract` shells out to `tar.exe`. The Zip-Slip check runs before
  extraction; if you are auditing that path, start there.
- `purge`, `servant` and `titan` build PowerShell and command lines from user
  input. Quoting is the area to check.
- `vanish clean` deletes files matched by an externally maintained rule set. The
  safety check is `is_safe_to_delete` in `vanish/src/core.rs`.
