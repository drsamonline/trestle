# medix

Clinical reference and accreditation checklist: fixed tables for laboratory
investigations by department, drug-conflict rules, a GST summary and a quality
standards checklist.

## What this is not

- **Not a records system.** There is no database, no patient file and no
  persistence of any kind. The earlier description ("Healthcare Records") was
  wrong and is corrected here.
- **Not clinical guidance.** The drug-conflict rules are a fixed table with no
  cited source. They must not be used to check a prescription — interactions
  depend on dose, route, duration, comorbidity and the individual patient.
- **Not tax advice.** The GST figures are illustrative.

Read [DISCLAIMER.md](../DISCLAIMER.md) before relying on any output.

## Interfaces

- **CLI:** `bin/medix.exe`
- **GUI:** `bin/medix-gui.exe` (Subsystem 2, pure Win32, no console flash)

```
medix status
medix lab --dept Hematology
medix conflict --drugs "warfarin,aspirin"
medix gst
medix audit
```

## Status

Every command in this tool is `static` in
[docs/CAPABILITY-MATRIX.md](../docs/CAPABILITY-MATRIX.md): it returns a fixed
table. Sourcing the interaction data, or removing it, is Phase 2 work in
[docs/PLAN.md](../docs/PLAN.md).

## Licence

PolyForm Noncommercial License 1.0.0 — see [LICENSE](../LICENSE).
