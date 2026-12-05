# DISCLAIMER

Version 1.0 · effective 5 December 2026 · owner: Dr Sohil Momin

These tools change the machine they run on. Some of those changes are hard to
undo. Read this before you run anything from this repository.

## 1. These tools modify your system

`purge`, `titan`, `trim`, `servant`, `uproot`, `vanish` and `ignite` are
maintenance tools, not read-only inspectors. Depending on the command, they can:

- disable Windows services and scheduled telemetry
- write policy values to `HKLM` and `HKCU`
- remove provisioned AppX packages
- delete files and, once implemented, registry keys
- change boot configuration and power plans
- change kernel timer resolution

You run them at your own risk. Take a restore point, or a full image, before
using anything that writes. Windows System Restore does not cover every change
these tools make — boot configuration and service states in particular.

## 2. Administrative rights

Most commands that change something need an elevated prompt. Where a command
cannot run, the tools are meant to say so. If a tool reports success, it is
because the underlying operation reported success — but the repository is young,
and `docs/AUDIT.md` records every place that has not yet been verified on a real
Windows machine.

## 3. The cleaner deletes files

`vanish clean` deletes whatever its rule set matches, subject to its own safety
checks. The Winapp2 database contains entries contributed by many people, some
of them aggressive; `Winapp3.ini` is explicitly documented upstream as
containing dangerous entries. Preview with `vanish analyze` first. The tool
cannot tell you that a file mattered to you.

## 4. Nothing here is a security product

`purge` reduces telemetry and sponsored content. It is not antivirus, it is not
a firewall, and it does not make an unsupported or unpatched Windows install
safe. Disabling services can break features you rely on — Windows Update,
Microsoft Store, Xbox, search, notifications — and can break them silently.

## 5. `medix` is not clinical software

`medix` presents reference tables: laboratory investigation names, drug-drug
conflict rules, a GST summary and an accreditation checklist.

- It stores **no patient records**. It has no database, no patient file and no
  persistence of any kind. The name overstates what it does, and
  `docs/PLAN.md` records the decision to fix that.
- The drug-conflict rules are a fixed table with **no cited source**. They are
  incomplete by construction and must not be used to check a prescription.
  Interactions depend on dose, route, duration, comorbidity, renal and hepatic
  function, and the individual patient — none of which this tool knows.
- The GST summary and the accreditation checklist are illustrative. They are not
  tax advice and not an accreditation standard.

**Do not use `medix` to make a clinical, prescribing, billing or accreditation
decision.** Use your own professional judgement, the current edition of the
relevant reference, and a qualified colleague. For any real prescribing
decision, consult a licensed physician or pharmacist and the current product
literature.

This tool is not a medical device and has not been reviewed or approved by CDSCO
or any other regulator.

## 6. No warranty

The software is provided "as is", without warranty of any kind, express or
implied, including but not limited to the warranties of merchantability, fitness
for a particular purpose and non-infringement. In no event shall the author be
liable for any claim, damages or other liability arising from, out of or in
connection with the software or its use.

Under the PolyForm Noncommercial License 1.0.0 this software is for
noncommercial use only. See `LICENSE`.

## 7. Not legal, financial or tax advice

Nothing in this repository, including the GST figures in `medix`, is legal,
financial or tax advice. Consult a qualified professional.

## 8. Reporting a problem

If a command damages data, changes something it should not, or reports success
without doing the work, that is a bug worth reporting — see `SECURITY.md` for how
to report it privately, and include the exact command and the output.
