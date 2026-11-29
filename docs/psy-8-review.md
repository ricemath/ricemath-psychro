# PSY-8: second review round, three leftovers of PSY-7

Date: 2026-11-28. Branch `psy-8`, cut from `psy-7` (head 0a3be95). Nothing is pushed or published.
The reader and author is one model (`claude-fable-5-2`). It is not the review of a person, and it is not a
factory review. The first round (PSY-6) was by the same model family, so this round looked for what a
round with the same blind spots would miss: it ran PsychroLib 2.5.0 (commit in `PROVENANCE.md`, from its
Python source, without pytest) against the Rust code on many inputs, and it read the generators, the
binding, the wasm table and the gate as code that can be wrong.

Order of authority for each fix: PsychroLib, then the stated range of the spec, then the conventions of the
repository. Where the oracle differed from PsychroLib for an input, the oracle was changed first, then the
fixtures and the specs were made again by the generators, then the code. No fixture or spec number was typed
by hand.

## Summary

| Id | Severity | Area | Finding | State |
|---|---|---|---|---|
| J1 | medium | code, oracle, specs | Six functions took any dry bulb; PsychroLib raises for a dry bulb outside -100 to 200 degC (-148 to 392 degF) | fixed |
| J2 | medium | specs | No spec said where `inconsistent_inputs` occurs; 15 functions can return it (item A1) | fixed (spec text) |
| J3 | low | specs | 21 specs (48 places) name `CheckTRange`, a function PsychroLib does not have | fixed (generator text) |
| J4 | low | tests | An exception of `findings.rs` is keyed by row id and was not checked to be needed | fixed (replay guard) |
| J5 | low | code, specs | Float 0.01 (and 32.018) is on the liquid side in ricemath, on the ice side in PsychroLib | owner point O1, spec text added |
| J6 | low | tests | `station_and_sea_level_pressure_are_inverse` had no count of states checked | fixed |
| J7 | medium | gate | The pyo3 step of the gate could pass without reading the tree | fixed |
| J8 | low | tests, docs | The row and file counts were typed by hand in 5 places | fixed (read from `measurements.json`) |
| J9 | info | binding, wasm | Nothing checked the argument order of the binding and the wasm table against the specs | check added; no mismatch found |
| J10 | info | generator | Route U row ids follow the number of O rows, so they move when O rows are added | recorded; the guard of J4 covers the risk |

Counts: 10 findings; medium 3, low 5, info 2. Fixed 8, check added 1 (J9), owner point 1 (J5, with spec text),
recorded 1 (J10). The PSY-6 test `h4_wet_bulb_at_the_end_of_the_float_range_is_finite` expected an answer
where PsychroLib raises; it was corrected (see J1).

What was checked and found right (no finding): the IP paths of all 45 functions against PsychroLib (the
differential run below), the argument order of the Python binding, the stubs, the PsychroLib-name shim and
the wasm table (J9), the site calculator pages against the specs, non-finite inputs (no panic, no non-finite
`Ok`), and the property tests other than J6 (each has a count assert).

## Method

1. Differential run. A script (scratch folder, not committed) read the signature of every function from
   `src/si.rs` and `src/ip.rs`, made inputs from the grids of `tools/oracle/functions.py` plus edge values
   (range ends, one step outside, the triple point, the freezing point, equal temperatures), and called
   PsychroLib and the Rust code (through a small probe crate) for SI and IP. It compared the values within
   the spec tolerances and the error kinds. Deviations found: J1; the float side of the triple point (J5);
   the known additions that the specs document (the pressure guard of 14 functions, the check of the dew
   point against the dry bulb).
2. Extreme inputs (very large and very small finite values, subnormals, the ends of the float range) for
   all functions: no panic, no non-finite `Ok` value. J1 changed which error the very negative dry bulb
   gives.
3. Static comparison of the binding, the stubs, the shim, the wasm table and the site pages with the specs
   (a scratch script, then the committed test of J9).
4. Reading of the generators for stable row ids, and of the property tests and the gate for steps that can
   pass without doing their work (J4, J6, J7, J8, J10).

## J1 (medium): the dry bulb of six functions has no range check

Functions: `t_dew_point_from_vap_pres`, `t_dew_point_from_hum_ratio`, `t_wet_bulb_from_hum_ratio`,
`t_wet_bulb_from_t_dew_point`, `t_dew_point_from_t_wet_bulb`, `calc_from_t_wet_bulb`. (The wet bulb from the
relative humidity and the bundles from the relative humidity or the dew point already took the saturation
pressure of the dry bulb, which checks the range.)

PsychroLib starts its Newton iteration for the dew point at the dry bulb and calls `GetSatVapPres` there. It
raises `ValueError` ("Dry bulb temperature must be in range [-100, 200]" in SI) for a dry bulb outside the
range. The functions above all reach the dew point solver, so PsychroLib raises for all of them. The Rust
code and the oracle did not check the dry bulb, because the bisection runs over the range of the saturation
pressure and the result is clamped by `min(t_dew, t_dry_bulb)`. Example: `t_dew_point_from_vap_pres(250.0,
1000.0)` gave 6.97 degC; PsychroLib raises. Only a wrong input is affected: for a dry bulb inside the range
the numbers did not change.

Order of the checks, as in PsychroLib: the vapour pressure range first, then the dry bulb. The error names
`t_dry_bulb` (the input the caller gave). For the three functions that take a dew point or wet bulb, a dry
bulb below the range comes with a dew point or wet bulb that is below it too, and the first error is about
that input (as in PsychroLib, which checks dew point against dry bulb first); the test says so.

Fix, in the order of the rules:

1. Oracle (`tools/oracle/psychro_model.py`): `t_dew_point_from_vap_pres` checks the dry bulb after the vapour
   pressure.
2. Generator: a new input kind `TD` in `functions.py` for these six dry bulbs. The early parts of
   `gen_fixtures.py` treat `TD` as before (so the S09 rows and all earlier ids stay), and a block at the end
   makes the S01 rows (the two ends of the range) and the S02 rows (one step outside, `out_of_range` naming
   `t_dry_bulb`). `specgen.py` writes the stated range and a note for kind `TD`.
3. Generated files: fixtures (+50 rows: 34 oracle rows and 16 PsychroLib rows; all old rows and ids of routes O, X, L, I are unchanged),
   the 6 specs (the dry bulb now has `range` and `range_source`), `STATUS.md`, `validation-report.json`,
   the Python sources (`generated.rs`, `_core.pyi`: docstrings), `site/`.
4. Code: `System::dew_point_from_pw` checks the dry bulb after the vapour pressure.
5. Tests (`tests/psy8.rs`): `j1_dry_bulb_outside_the_range_is_out_of_range_for_the_dew_point_chain` (the two
   ends plus and minus one float step and 50 degrees outside, SI and IP, six functions),
   `j1_the_ends_of_the_dry_bulb_range_are_accepted`, `j1_the_specs_state_the_dry_bulb_range_of_the_dew_point_chain`.
   The first and the third failed before the change.

The PSY-6 test `h4_wet_bulb_at_the_end_of_the_float_range_is_finite` said the wet bulb is the dry bulb for a
dry bulb of -1e300, "as in PsychroLib". PsychroLib raises for it (run on 2026-11-28: `ValueError`). The test
now expects `out_of_range` naming `t_dry_bulb`; its point (no panic, no infinity) is kept. The overflow of the
midpoint that H4 fixed cannot be reached by the public functions any more; the fix stays in the solver.

## J2 (medium): the specs did not say where `inconsistent_inputs` occurs (item A1)

15 functions can return `inconsistent_inputs`; no spec said so. The oracle names the input in each case:

| Input named | Functions |
|---|---|
| `pressure` (the saturation pressure of the air is not below the total pressure, so the saturated humidity ratio is not defined; PsychroLib has no check) | `hum_ratio_from_vap_pres`, `hum_ratio_from_rel_hum`, `hum_ratio_from_t_dew_point`, `hum_ratio_from_t_wet_bulb`, `sat_hum_ratio`, `sat_air_enthalpy`, `degree_of_saturation`, `t_wet_bulb_from_rel_hum`, `t_wet_bulb_from_t_dew_point`, `t_dew_point_from_t_wet_bulb`, `rel_hum_from_t_wet_bulb`, `calc_from_rel_hum`, `calc_from_t_dew_point`, `calc_from_t_wet_bulb` |
| `t_dew_point` (dew point above the dry bulb) | `rel_hum_from_t_dew_point`, `t_wet_bulb_from_t_dew_point`, `calc_from_t_dew_point` |
| `t_wet_bulb` (wet bulb above the dry bulb) | `hum_ratio_from_t_wet_bulb`, `rel_hum_from_t_wet_bulb`, `t_dew_point_from_t_wet_bulb`, `calc_from_t_wet_bulb` |

The pressure sentence is the one that item A1 asked for. `specgen.py` now finds the inputs by running the
oracle over a small pool of values (`inconsistent_names`), so the text cannot disagree with the oracle, and
writes `behaviour.inconsistent_inputs` for exactly these functions. `docs/spec-format.md` lists the new key.
The Rust test `j2_the_specs_state_exactly_where_inconsistent_inputs_can_occur` runs the real functions over the
same kind of pool and fails if a function can return the error and the spec is silent, or the spec states it
and the function cannot. It failed for 15 functions before the change.

Decision (no question to the owner): the dew-above-dry check in `calc_from_t_dew_point` and the pressure guard
stay as they are; they are now written down. See owner point O2.

## J3 (low): `CheckTRange` is not a PsychroLib function

`specgen.py` wrote "as checked by PsychroLib (CheckTRange)" for every temperature range. PsychroLib 2.5.0 has
no function of that name; the range is checked inside `GetSatVapPres`. 21 specs carried the text in 48
places. The generator now writes "inside GetSatVapPres". Test:
`j3_the_specs_name_no_function_that_psychrolib_lacks`.

## J4 (low): an exception of `findings.rs` was not checked to be needed

`tests/common/findings.rs` gives a measured bound to some rows, keyed by row id. Ids count the rows of a file,
so when rows are added before such a row the bound lands on another row, and nothing failed. The replay now
fails an exception row that already meets the tolerance of the spec ("the measured bound ... is not needed").
After the regeneration of J1 all exceptions are still needed (the replay passes). Test:
`j4_an_exception_that_the_row_does_not_need_fails_the_replay`.

## J5 (low): float 0.01 and 32.018 are on the liquid side (owner point O1)

The decimal triple point is not a binary64 number: the nearest float to 0.01 (and to 32.018) is above it.
The oracle and the Rust code use the decimal value, so the float 0.01 uses the liquid equation (eqn 6).
PsychroLib compares the float with `<=`, so it takes the ice equation (eqn 5) there. The two equations differ
by a relative step that the spec states (`branch_points`). The difference affects exactly the inputs 0.01 and
32.018 (and the dew point found for a vapour pressure between the two values at the step). The decision was
taken in an earlier row (comment in `pws_unchecked`) and the spec did not say it. No behaviour was changed;
the spec now says it (generated text). See O1 for the recommendation.

## J6 (low): a property test without a count

`station_and_sea_level_pressure_are_inverse` skipped states with `continue` and had no `done` counter, so it
passed if every state was skipped. It now counts the states and asserts more than 2000 of 3000 (it checks about
all of them). The other property tests already had the counter.

## J7 (medium): a gate step that could pass without looking

`tools/gate.sh` ran `if cargo tree ... | grep -qi pyo3`. With `pipefail`, a `cargo tree` that fails (or dies
of SIGPIPE when `grep -q` stops at the first match) makes the pipe fail, the `if` is false, and the step
passes. A failing `cargo tree` also gave no match. The step now reads the tree into a variable (the script
stops if `cargo tree` fails), checks that the output starts with the crate name, and then greps. Test:
`j7_the_gate_does_not_pipe_cargo_into_grep_q` in `tools/speccheck/tests/sources.rs` (it failed on the old
gate.sh at line 31). The other skip-able steps are named in "Gate" below.

## J8 (low): counts typed by hand

The fixture file and row counts were typed in `tests/fixtures_replay.rs` (twice), `tools/wasm-replay/replay.js`,
`python/tests/test_fixtures.py` (twice) and `README.md`. The three tests now read `totals` of
`tests/fixtures/measurements.json` (written by the generator), so they still fail when a file or row is lost
but nobody types the number. The README number is checked by
`the_readme_states_the_number_of_fixture_rows_that_the_generator_wrote` (it must match `totals.rows`). The
README number was changed from 10,354 to 10,404 by hand, as the test requires; it is text, not a fixture value.

## J9 (info): a static check of the binding and the wasm table

Argument order is typed by hand in `src/si.rs`, `src/ip.rs` and `wasm/src/table.rs`, and generated into
`python/src/generated.rs`, `_core.pyi` and the shim. Nothing compared them with the specs. A scratch script did
(no mismatch in 45 functions, 86 native functions). The committed test
`rust_python_and_wasm_sources_follow_the_specs` in `tools/speccheck/tests/sources.rs` does it in the gate (a
text check; it lives in the speccheck crate because the crate file of `ricemath-psychro` holds neither
`python/` nor `wasm/`). A hand mutation of one argument in `wasm/src/table.rs` made it fail, and the file was
restored.

## J10 (info): row ids of route U follow the number of O rows

The ids of the U rows are numbered after the O rows of the variant, so when O rows are added (J1) 76 U rows in
5 files got other ids. No exception of `findings.rs` is on a U row. Rows of routes O, X, L, I did not move
(checked row by row against the psy-7 files). The J4 guard turns the risk into a failure. No change.

## Leftover items of PSY-7

- A1: done (J2). The pressure guard sentence and the other two reasons for `inconsistent_inputs` are in 15 specs
  through `specgen.py`. Generators run: `gen_fixtures.py`, `specgen.py`, `status.py`, `gen_python.py`, the
  validation report example, `docsgen build`; the speccheck run is part of the gate.
- A2: done by hand. `PLAN.md` has the rows PSY-6, PSY-7 (the proposed lines of `docs/psy-7-decisions.md`) and
  PSY-8, and the status sentence at the top says that PSY-1 to PSY-4 are done, PSY-5 is a dry run and PSY-6 to
  PSY-8 are done by hand. `AGENTS.md` names the rows PSY-1 to PSY-8.
- A3: no physical cap for the wet bulb above boiling was added. Owner point O3.

## Generated changes

| Output | Change |
|---|---|
| `tests/fixtures/**` | 11 files plus `measurements.json`: 6 oracle files (+34 rows) and 5 PsychroLib files (+16 rows) of the six functions of J1, SI and IP; rows 10354 to 10404, files 103 |
| `spec/psychro/*.yaml` | 25 files (the 21 specs of J3 text overlap with the 6 of J1, the 15 of J2 and the triple point sentence) |
| `STATUS.md`, `validation-report.json`, `site/` | regenerated (10404 rows passed) |
| `python/src/generated.rs`, `_core.pyi` | docstrings only; `gen_python --check` passes (86 native functions) |

## Mutation run

cargo-mutants 27.1.0 on the `src/` diff against psy-7 (`--in-diff`), `nice -n 15`, `--jobs 2`, offline:
8 mutants, 7 caught, 1 unviable (`dew_point_from_pw` replaced by `Default::default()`: `Value` has no default,
it does not compile), 0 survived, 0 timeouts, 2 minutes after a baseline of 28 s build and 35 s test. All 6
mutants of the comparison operators of the new check (`<` to `==`, `>`, `<=`; `>` to `<`, `==`, `>=`) and the
`||` to `&&` mutant are caught by the J1 test, which uses the two ends and one float step on both sides. No
new whole-crate run (PSY-6 made one: 681 mutants).

## Open owner points

| Id | Question | Recommendation |
|---|---|---|
| O1 (J5) | Should the float 0.01 degC (32.018 degF) use the ice equation, as PsychroLib does? | Keep the decimal triple point (the oracle and the spec say so). The change would be one character (`<=`) but the oracle, the fixtures and the step rows would change with it. Only two inputs are affected. Decide when a user reports it. |
| O2 | Keep the pressure guard (saturation pressure not below the pressure gives `inconsistent_inputs` for `pressure`) and the dew-above-dry check in `calc_from_t_dew_point`, where PsychroLib has no or another check? | Keep both. The guard replaces a negative or floored humidity ratio. The specs now say it (J2). |
| O3 (A3) | Cap the wet bulb above boiling at the physical limit? | No cap now. PsychroLib has none, the replay shows the same numbers, and a cap would be a new rule without a source. Record it as a known limit in the user documentation when the owner wants. |
| O4 | PSY-6 owner points H1, H2, H7 of `docs/psy-7-decisions.md` | Unchanged by this round. |

## Gate

`nice -n 15 tools/gate.sh` ended with `GATE GREEN` on the final commit (the job count in the script is now 2,
as the rules of the box say). 180 tests passed, 0 failed; `speccheck: 45 specs, 103 fixture files, 10404
fixture rows, 0 problems`; `wasm replay: 103 files, 10404 rows, 10404 passed`. New tests: 6 in `tests/psy8.rs`,
3 in `tools/speccheck/tests/sources.rs`, a count in the station-pressure property test (SI and IP), and the
replay guard of J4 (exercised by the J4 test).

Skipped step: "Python binding: clippy -D warnings" prints `SKIPPED: the crates of python/Cargo.lock are not in the
offline cache of this host`. It needs pyo3 in the offline cache; `tools/py_gate.sh` on another box runs it. No
other step was skipped (the wasm step ran: node and the wasm target are present).

## Not done

- No pytest and no Python test was run (owner rule). The Python changes are static: `ast.parse` of the edited
  test file, `gen_python --check`, the J9 text check.
- The Python binding clippy step of the gate is skipped on this box (the crates of `python/Cargo.lock` are not in
  the offline cache). The Python binding was therefore not compiled here after the docstring change; the
  generated sources are checked by `gen_python --check` and the J9 text check only.
- No physical cap for the wet bulb (A3); no change to the triple point (J5).
- No whole-crate mutation run (PSY-6 made one).
- No release, tag, push or publish.
- The review of a person is still open.
