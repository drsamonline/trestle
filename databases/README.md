# databases

Drop the Winapp2 cleaner databases here. `vanish` looks for them in this folder
at runtime.

```
vanish update               # Winapp2.ini
vanish update --aggressive  # also Winapp3.ini
```

The same thing is the Update Rules button in the `vanish` GUI. Both download from
github.com/MoscaDotTo/Winapp2, check for the CC-BY-SA header, and only then
replace the file.

`scripts\fetch_databases.ps1` does the same job for a source checkout, where
there is no built binary to run.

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
