# Pilot cost record v0 (ricemath-psychro)

Cost record of the five rows of the pilot (file 24 section 8, control C7 of file 22). Machine-readable
copy: `docs/pilot-cost-record.json` (same numbers). Date of all rows: 2026-11-28. Model of all rows:
`claude-sonnet-5-5`.

## What this record does and does not prove

All five rows were authored **by hand subtasks on the build machine, not by the SkyBuild factory**. Factory box
hours are 0. There was no factory review, no factory gate and no factory merge. So this record
does **not** show what these rows would cost in the factory. It shows what the same work cost when
a coordinating session briefed one hand subtask for each row.

- Tokens come from the session transcripts of each row's hand subtask.
- There is **no money figure**: the plan gives no price per million tokens to use. Multiply the
  token columns by the price of the day when the owner chooses one.
- Owner minutes: not measured (the owner ordered the work in one night and was away).
- PSY-3 and PSY-4 ran at the same time, so the wall times do not add up to elapsed time.

## Rows

| Row | Content | Start to end (UTC) | Wall time | Model turns | Tool calls | Input | Output | Cache read | Cache write |
|---|---|---|---|---|---|---|---|---|---|
| PSY-1 | Spec checker, 45 specs, fixtures, gate | 19:04:40 to 19:47:12 | 42 min 32 s | 168 | 102 | 340 | 379,155 | 21,614,246 | 683,061 |
| PSY-2 | Rust implementation | 19:48:03 to 20:08:23 | 20 min 20 s | 126 | 81 | 252 | 239,576 | 15,368,538 | 586,915 |
| PSY-3 | Python package | 20:15:12 to 20:27:46 | 12 min 34 s | 76 | 45 | 152 | 130,599 | 9,759,287 | 343,300 |
| PSY-4 | Docs pages, validation report, wasm calculator | 20:15:12 to 20:26:48 | 11 min 36 s | 61 | 38 | 124 | 127,155 | 6,767,331 | 282,935 |
| PSY-5 | Release 0.1 dry run, checklist, this record | 20:29:05 to 20:38:49 | 9 min 44 s | 70 | 40 | 140 | 83,433 | 6,619,043 | 225,487 |
| **PSY-1 to PSY-4** | | | 87 min 2 s (sum of the rows) | 431 | 266 | 868 | 876,485 | 53,509,402 | 1,896,211 |

The PSY-5 numbers were added by the coordinating session after the row ended (the row cannot
measure its own transcript). They are not in the sum line, which covers PSY-1 to PSY-4.

## Other fields

| Row | Factory box hours | Hand box use | Attempts | Rework | Interventions after the brief | Findings recorded |
|---|---|---|---|---|---|---|
| PSY-1 | 0 | none | 1 | none | 0 | 14 plan deviations (`PLAN.md`) |
| PSY-2 | 0 | none | 1 | none | 0 | F1 to F9 (`docs/psy-2-spec-findings.md`) |
| PSY-3 | 0 | box the build machine: wheel build, pytest, mypy; a few minutes at nice 10, not measured | 1 | none | 0 | 3 findings (`python/README.md`) |
| PSY-4 | 0 | none | 1 | none | 0 | G1 to G5 as counted for the row; the file lists G1 to G7 (`docs/psy-4-findings.md`) |
| PSY-5 | 0 | box the build machine: one sdist check, a few minutes at nice 10, scratch folder removed | 1 | one change by the coordinator after the row ended: the publish guard `publish = false` was put back and checklist steps 1 and 5 were changed | 1 | see `docs/release-checklist-0.1.md` |

Result of each row: authored by hand and committed on a local branch (PSY-1 on `main`, PSY-2 to PSY-5
on `psy-2` to `psy-5`). Not merged by the factory. Not published: no release exists, so released
functions = 0.

## Derived figures

- Output tokens, PSY-1 to PSY-4: 876,485. Divided by the 45 functions implemented: about 19,500
  output tokens for each function. This is a division of a total, not a measurement for each
  function, and the 45 functions are implemented, not released.
- Cost per released function: undefined (0 functions released).
- Cost per crate: the crate and the Python package come from one set of rows; the rows are not
  split by crate. PSY-3 is the Python package; PSY-2 is the Rust crate; PSY-1 and PSY-4 serve both.

## Rework, interventions, deviations

- Rework: none of the rows was sent back.
- Interventions by the coordinating session after each brief: 0. The coordinator verified PSY-4's
  Node replay by running it again: 10,300 rows passed.
- **Deviation from the plan:** the owner checkpoints of the plan (after PSY-1, file 25) were
  **not** held. The owner ordered the work in one night. Rows PSY-2 to PSY-5 were therefore
  authored on specs that the owner has not read. The open decision list is in
  `docs/release-checklist-0.1.md`, Part A.

## Dry run of the release (PSY-5, measured here)

- `cargo publish --dry-run` ran for `ricemath-psychro` 0.1.0 (the registry was reachable, so
  this is the online form; `cargo package --offline` gave the same result). Result: "Packaged 173
  files, 3.9MiB (362.5KiB compressed)", verification build passed, "aborting upload due to dry
  run". Nothing was uploaded.
- File list: `src/` (5 files), `tests/` (including 104 fixture files and `tests/common`), `spec/psychro/`
  (45 specs), `examples/` (2), the licences, `NOTICE`, `PROVENANCE.md`, `README.md`, `CHANGELOG.md`,
  `Cargo.toml`. Not in the crate: `site/`, `wasm/`, `python/`, `tools/`, `docs/`, `.github/`,
  `validation-report.json`, `target/`. The tests of the crate need the fixtures and the specs, so
  those two folders are in (about 1.3 MB of 3.9 MB unpacked). The unpacked crate, built and
  tested in a scratch folder, passed all its tests (`cargo test --offline`).
- Python: `maturin sdist` in the development form fails ("File ... LICENSE-MIT was already
  added"). In the release form (core crate from crates.io, no path) the sdist has 24 files and
  about 50 KB (tested on the build machine with a stand-in registry crate; the real release form needs the
  published crate). The wheel build and pytest were not repeated (PSY-3 proved the wheel; no
  pytest on the build machine).
