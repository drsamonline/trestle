# databases

Drop the Winapp2 cleaner databases here. `vanish` looks for them in this folder
at runtime.

```
.\scripts\fetch_databases.ps1              # Winapp2.ini
.\scripts\fetch_databases.ps1 -Aggressive  # also Winapp3.ini
```

## Why these files are not in the repository

| File | Entries | Licence | Committed? |
|---|---|---|---|
| `Winapp2.ini` | ~4,105 | CC-BY-SA-4.0 | **No** — share-alike conflicts with this project's PolyForm-Noncommercial licence |
| `Winapp3.ini` | ~855 | CC-BY-SA-4.0 | **No** — its header asks you to contact the maintainers before redistributing |
| `vanish/Custom/*.ini` | — | this project's | Yes, in `vanish/Custom/` |

Both files are maintained upstream at
[MoscaDotTo/Winapp2](https://github.com/MoscaDotTo/Winapp2). Fetching them for
your own machine is fine. Shipping them inside a build you hand to someone else
is not, without meeting the attribution and share-alike terms in `NOTICE`.

`databases/*.ini` is git-ignored, so a copy that lands here will not be
committed by accident.

## Without the databases

`vanish` still runs. `vanish status` reports which databases loaded, and
`vanish analyze` uses only the built-in core rules plus whatever is in
`vanish/Custom/`. Expect far fewer matches than the full rule set.
