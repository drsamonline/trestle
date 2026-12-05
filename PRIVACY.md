# PRIVACY

Version 1.0 · effective 5 December 2026 · owner: Dr Sohil Momin

Short version: these tools run on your machine, keep your data on your machine,
and send nothing anywhere. There is no account, no telemetry, no analytics, no
crash reporting and no update check.

## What the software does with data

| Data | What happens |
|---|---|
| Files you point a command at | Read, copied, moved or deleted locally, as the command says. Never transmitted. |
| Registry values | Read and, for commands that change settings, written locally. Never transmitted. |
| Window titles (`frame list`) | Read in memory to build the list. Not stored, not transmitted. |
| Installed software (`uproot list`) | Read from the local Uninstall registry keys. Not stored, not transmitted. |
| Machine specs (`vanish status`, `trim status`) | Read in memory for display. Not stored, not transmitted. |
| Cleaning history (`vanish history`) | Stored **on your disk** as a local history file, so the next run can show what was reclaimed. Nothing leaves the machine. Delete that file to erase the record. |
| Cleaner rule database | Read from your local `databases/` folder. Fetched by `scripts/fetch_databases.ps1`, not by the tools themselves. |

## Network activity

The only tool that opens a network connection is `sonar`, and only when you
run `sonar scan` or `sonar probe`. It opens ordinary TCP connections to the
addresses and ports you specify, to see whether they accept a connection. It
sends no payload and reports no results anywhere.

Nothing else in this repository makes a network request. `swift`, `vanish`,
`purge`, `titan`, `trim`, `servant`, `uproot`, `ignite`, `unveil`, `frame` and
`medix` work entirely offline.

## Personal data, and the DPDP Act

The tools do not collect, store, transmit, sell or share personal data as the
Digital Personal Data Protection Act 2023 defines it. There is no data fiduciary
relationship, because no personal data is processed by the author or by any third
party on the author's behalf.

Two consequences worth stating plainly:

- If you point a command at a file containing other people's data, that file is
  processed entirely on your machine. Whether you are permitted to do that is
  your obligation as the person handling it, not this software's.
- `medix` holds **no patient records** and has no patient database. It ships
  fixed reference tables. Do not enter patient data into it; there is nowhere to
  put it and nothing to protect.

## Children

Not directed at children and not designed for use by them.

## Changes

If a future version adds any network call, telemetry, or on-device storage of
anything a user would call personal data, this document changes in the same
commit as the code, and the change is recorded in `CHANGELOG.md`.

## Contact

Questions about this document: sohilmomin2000@gmail.com
