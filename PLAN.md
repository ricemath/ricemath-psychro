# PLAN: ricemath-psychro

Status 2026-11-28: rows PSY-1 to PSY-4 are done by hand; PSY-5 prepared release 0.1 as a dry run; PSY-6 (review), PSY-7 (its open findings) and PSY-8 (second review round) are done by hand. Nothing is published. The plan
files are in the owner's `ricemathplan` directory (files 08, 19, 23, 24 rule; where they disagree, 08 wins,
then 24, then 19).

## Scope

A verified psychrometrics library: a Rust core (SI and IP variants of each function, no global state), later docs and a release. The historical `ricemath-thermo` package is maintained in ricemath-thermo-python; this checkout includes ctypes (`python/`) and pyo3 (`python/pyo3/`) bindings. Source of the function list: PsychroLib 2.5.0 (MIT) at commit
`3066345dc8cf91bf59134147cf917f982c1fce13`. ricemath reads equations and checks against it; it copies no
non-MIT file and no code.

## The 45 functions

4 temperature conversions (`t_rankine_from_t_fahrenheit`, `t_fahrenheit_from_t_rankine`,
`t_kelvin_from_t_celsius`, `t_celsius_from_t_kelvin`), 38 psychrometric functions and 3 bundles
(`calc_from_t_wet_bulb`, `calc_from_t_dew_point`, `calc_from_rel_hum`). The list with class, variants, routes and
fixture rows is `STATUS.md`. The three unit-state functions and the private helper of PsychroLib are not
functions of ricemath (design point P1: no global state).

## Rows

| Row | Content | State |
|---|---|---|
| PSY-1 | Spec format v0 checker, 45 specs, fixtures, gate | Done (authored by hand) |
| PSY-2 | Rust implementation from the specs; all fixtures pass at the spec tolerances | Done (authored by hand, branch `psy-2`) |
| PSY-3 | Python wheel (`ricemath-thermo`) | Done (authored by hand, branch `psy-3`); now in the repository ricemath-thermo-python, removed from this one |
| PSY-4 | Docs, validation box, calculators | Done (authored by hand, branch `psy-4`) |
| PSY-5 | Release 0.1 (the owner does the first publish) | Dry run done (authored by hand, branch `psy-5`); not published. Steps: `docs/release-checklist-0.1.md`; cost record: `docs/pilot-cost-record.md` |
| PSY-6 | Independent hardening review (`docs/psy-6-review.md`), property and mutation tests | Done (authored by hand, branch `psy-6`) |
| PSY-7 | Closes the open findings of PSY-6 (`docs/psy-7-decisions.md`): wet bulb for hot humid states, own-input errors, zero standard pressure, spec notes | Done (authored by hand, branch `psy-7`); owner points open in the same file |
| PSY-8 | Second, independent review round (`docs/psy-8-review.md`): dry-bulb range of the dew-point chain, spec text for `inconsistent_inputs`, gate and test guards | Done (authored by hand, branch `psy-8`); owner points open in the same file |
| C library (std hosts) | `capi/`: C functions, generated header, fixture replay in C, thread test, `docs/c-api.md` | Done (three rows); not published; a `no_std` static library for Cortex-M4F/M7 builds in the gate (rows PSYCHRO-NOSTD-1 and -2) |
| JavaScript module | `wasm/js/`: ES module with `.d.ts`, smoke and types check, fixture replay with equal bits, `docs/wasm.md` | Done (rows PSYCHRO-JS-1 to -4); not published |

Texts: `25-pilot-row-texts.md` in the ricemathplan directory.

## The two accuracies (design point P8)

Every spec has `accuracy.numerical` (how closely the code matches the formula: bounds against the 50-digit
oracle) and `accuracy.model` (how closely the formula matches the reference tables). The model statement is
measured for the functions that have table values in the PsychroLib tests: `sat_vap_pres` (largest deviation
from the table 1.5e-3, at -60 degC, where the test accepts an absolute 0.01 Pa), `sat_hum_ratio` (1.2e-2),
`sat_air_enthalpy` (2.1e-2), `dry_air_*` and the standard-atmosphere functions. The numerical bounds are targets
set by class, not measurements: PSY-2 measures them.

## Checker language

Rust. `tools/speccheck` is a workspace member (crate `speccheck`, `publish = false`, two dependencies:
`serde_json`, `serde_yaml_ng`). The gate then needs only cargo and runs offline; no Python is needed to check
the specs. Python (mpmath, PyYAML, CoolProp, in `.venv`, not in git) is used only to make the fixtures and the
spec files, in `tools/oracle/`. The gate checks their output but does not run them.

## Answers to the open points of file 24 section 9

1. Python names: not decided in PSY-1. Proposal kept: snake_case in `ricemath.thermo.psychro`, PsychroLib names in a shim (the Python package is in the repository ricemath-thermo-python).
2. Ranges (P5): an input has a stated range only when PsychroLib checks it (directly or through the saturation pressure): temperature -100 to 200 degC (-148 to 392 degF), relative humidity 0 to 1, humidity ratio and vapour pressure at least 0, specific humidity 0 to below 1, vapour pressure between the saturation pressures at the two ends. All other inputs carry the text "range not stated by the source" and a `tested_range`. The only addition is a physical one: a pressure at or below zero gives `out_of_range`.
3. Step at the triple point (P3), measured by the oracle: SI 611.657024390879 Pa (ice) against 611.657027934652 Pa (water), relative 5.79e-9; IP relative 3.88e-7.
4. Tolerances M and U: measured by `gen_fixtures.py` and written in the specs. M (CoolProp, a real-gas model): about 2e-4 for the saturation pressure, 5e-4 for volume, 1e-3 for enthalpy, 1.2e-2 for humidity ratio, 0.055 K for wet bulb. U (SI against IP): about 1e-6 relative for the saturation pressure and the humidity functions, 2e-5 for volumes and densities, and up to 0.45 relative (3.3 K for the dew point) for wet-bulb functions in ill-conditioned states.
5. f32 (S13): **yes**, by owner decision for the f32 API task. The modules are `si32` and
   `ip32`: they mirror `si` and `ip` without shadowing the primitive `f32` type in nested
   modules. They preserve the existing unit-specific function inventory and error type; bundle
   functions return `MoistAir32`. Inputs widen to f64, the entire computation uses the existing
   f64 API, and each successful output rounds once to f32 unless its spec states otherwise.
   Under owner D45, every family (exact, closed, iterative, composite and bundle) is a
   published-coefficient calculation, including the solvers and their callers. S13 is
   checked separately by tests/f32_api.rs and tests/fixtures_replay.rs; exclusions describe
   only the original f64 fixture coverage. Fixtures and numerical contracts are unchanged.

## Deviations from the plan, with reasons

1. **Checker in Rust** (plan allowed a choice): see above.
2. **Specs are generated**, not written one by one: `tools/oracle/specgen.py` writes them from `functions.py` and the fixture run, so that every number in a spec (ranges, steps, tolerances) matches the fixtures. The files say "do not edit by hand". Words were written by the author of PSY-1 and need the owner's read (checkpoint).
3. **No ASHRAE Handbook was read.** Every ASHRAE locator is `read: via` PsychroLib ("as cited by PsychroLib"), as the citation rule says. The citations that can be opened are the PsychroLib source (at the commit), the PsychroLib tests, and the JOSS paper (doi 10.21105/joss.01137, read as `paper/paper.md`). The sources of file 24 section 5 that PSY-1 should look for (open sources for the formulae) were not read; they are listed in `PROVENANCE.md` as not read.
4. **The oracle shares data with PsychroLib**: the coefficients and constants (the published equations themselves) are the same numbers; only the code is independent. Route O therefore proves the code, not the coefficients. Route T (table values) and M (CoolProp) are the independent checks on the model.
5. **Triple-point inverse convention**: where the two equations leave a gap in the saturation pressure, the oracle's inverse takes the smallest temperature whose saturation pressure is at least the given pressure. PsychroLib differs from the oracle by exactly the step in one measured case (route X on the S04 rows), within the X tolerance of the spec.
6. **Route U is not generated for functions of enthalpy** (SI and IP enthalpy have different zero points, so no single factor links them). S10 is excluded in those specs with this reason. Route U has 354 rows over the other functions.
7. **Route M (CoolProp) covers 5 functions, SI only**: `sat_vap_pres`, `hum_ratio_from_rel_hum`, `t_wet_bulb_from_hum_ratio`, `moist_air_enthalpy`, `moist_air_volume`, 1 to 100 degC and 60 kPa or more.
8. **Route T parses only literal test asserts** of the PsychroLib tests with `ast`; 82 table rows over 8 functions (both unit systems). Each row carries the tolerance of its test (relative or absolute).
9. **S12 and S14 are listed in every spec** but have no fixture rows: they are tests of the implementation (PSY-2 and later).
10. **Pressure has no upstream range**, so ricemath's pressure error (at or below zero) is an addition that PsychroLib does not have.
11. **Fixture layout**: the oracle file of a function also holds the rows of routes I, L and U (they have the oracle as their expected value); route X has its own file with `of` naming the oracle row it answers.
12. **Generators live in `tools/oracle/`** (the plan said `tools/`), to keep the Python in one place.
13. **The CI file is not run anywhere**: the repository is local. It mirrors `tools/gate.sh`. The MSRV build (rust 1.85) is not in the gate because only the stable toolchain is installed on the build machine.
14. **Float text**: inputs are written as the shortest text that gives the exact binary64 value; oracle results as 30 digits. The oracle works at 50 digits and the bisection to 1e-36.

## Rules

See `AGENTS.md`: source denylist (no GPL or LGPL code is read), fixture rule (no typed numbers), citation rule
(no locator that was not read). Nothing is pushed or published from this repository.
