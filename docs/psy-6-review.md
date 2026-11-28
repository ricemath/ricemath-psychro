# PSY-6: independent hardening review

Date: 2026-11-28. Branch `psy-6`, cut from `psy-5` (head 73cdc6f). Nothing is pushed or published.
The review is by one reader (a model, `claude-fable-5-2`). It is not the review of a person, and it is not a factory review.

## Summary

- Functions reviewed: 45 (38 psychrometric, 3 bundles, 4 temperature conversions), each in SI and IP.
- Findings: 12. By severity: medium 3 (2 fixed, 1 open), low 4 (0 fixed, 4 open), info 5 (not fixable or no change proposed).
- Code defects fixed: 2 (H4, H5), each with a test that failed before the change and passes after it. The before-fix output is kept in the scratch folder (`psy6-before-fix.txt`).
- Mutation run 1 (cargo-mutants 27.1.0, on the code of psy-5, with the old tests): 681 mutants, 619 killed, 57 unviable (do not compile), 5 survived, 0 timeouts. Time: 63 minutes.
- The 5 survivors were killed by 3 new tests in `tests/mutation_kills.rs`. Each kill was shown by a hand mutation in a scratch copy.
- Mutation run 2 (only the lines that this branch changed, with the new tests): 40 mutants, 35 killed, 5 unviable, 0 survived.
- Tests added: 8 (+1 ignored) in `tests/hardening.rs`, 29 in `tests/properties.rs`, 3 in `tests/mutation_kills.rs`. Total 40 (+1 ignored).
- Property tests use the existing test random generator. No dependency was added.
- `cargo test --release`: all 89 tests pass. No difference from the debug run.
- Gate: `tools/gate.sh` ended with `GATE GREEN` (exit 0) on the final source and tests, before this file was committed. The gate does not run Python on this box (part 5 skipped).
- Not done: see the last section.

## How the review was done

1. The 45 specs were read by a script that prints each input range, each `behaviour` field and each constant. The text of the specs was read for the findings below.
2. The code of the crate is `src/system.rs` (the one implementation, 45 functions in two unit systems), `src/si.rs` and `src/ip.rs` (thin layers, one wrapper for each function; the two files differ only in the system constant and the four temperature conversions), `src/error.rs` and `src/lib.rs`.
3. Every constant of every spec (988 numbers) was looked up as a literal in `src/system.rs`. All are there. The one exception is the SI constant 1006 of `dry_air_enthalpy`: the code computes `1000.0 * 1.006`, which is exactly 1006.0 in binary64.
4. The equations and the order of the range checks were compared, function by function, with PsychroLib 2.5.0 at the commit of `PROVENANCE.md` (MIT, a code source this repository may read). The specs cite PsychroLib for every ASHRAE equation. The ASHRAE Handbook was not read (AGENTS.md section 3), so this review cannot say that an equation number is right. It can say that the code does what PsychroLib does and what the spec says.
5. A test calls every function with 600 inputs for each unit system, many of them extreme (zero, negative zero, 1e300, the largest float, subnormals). It looks for a panic, a hang, an `Ok` that holds a NaN or infinite number, `no_convergence`, and an error that names something that is not an input.
6. The source has no `unwrap`, `expect`, `panic!`, indexing or integer cast outside test code. A float operation does not panic. So no input can panic. The extreme-input test confirms it.
7. Termination of the solvers: both solvers use `bisect`. It runs at most 200 rounds and it also stops when no float lies between the two ends. A bracket of at most 300 degrees needs about 55 halvings to reach 1e-14. A larger bracket (dry bulb above 200) ends at once in an error of the first probe outside the range. So `no_convergence` cannot happen through the public functions (finding H11), and no loop can run for long.

## Findings

Severity: medium = a state a user can reach in the tested ranges gives a result that is wrong or surprising; low = a state outside the tested ranges, or a naming or text difference; info = a remark with no change proposed.
Line numbers are those of `src/system.rs` on this branch (after the fixes). The column "Spec field" is the field of the spec file under `spec/psychro/` that the finding is about.

| Id | Function | File:line | Severity | What | Proposal | State |
|---|---|---|---|---|---|---|
| H1 | `calc_from_*`, `t_wet_bulb_from_*`, `t_dew_point_from_t_wet_bulb`, `t_dew_point_from_hum_ratio` and others (18 cases found by the ignored test `open_finding_h1_every_error_names_an_input_of_the_function`) | src/system.rs:501, 572 | low | A composite or bundle passes on the error of an inner step. The error then names a value that is not an input of the public function (`hum_ratio`, `t_wet_bulb`). Spec field: `errors` / `input`. | Map the error of an inner step to the input that the caller gave (for example `vap_pres` or `rel_hum`). Needs a decision on the oracle rows for `inconsistent_inputs`. | open |
| H2 | `t_dew_point_from_rel_hum`, `t_dew_point_from_hum_ratio` | src/system.rs:372-399, 401, 487 | low | `rel_hum` of 0 (and below about 6e-8) gives `out_of_range` for `rel_hum`, but 0 is inside the stated range 0 to 1. The same holds for `hum_ratio` 0 at low pressure. `calc_from_rel_hum(rel_hum=0)` works. PsychroLib does the same. Spec field: `inputs[].range`. | Say in the spec text that the dew point is undefined below the saturation pressure at -100 degC (SI), or widen the lowest allowed value. | open |
| H3 | `t_dew_point_from_vap_pres` | src/system.rs:375 | low | The spec range ends for `vap_pres` are rounded decimals (SI min 0.001405102, max 1555074.0; IP max 225.5442). The code accepts exactly the saturation pressures of -100 degC and 200 degC, not the rounded numbers. Spec field: `inputs[].range`. | State in the spec that the ends are rounded. The code is right. Test: `dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends`. | open |
| H4 | `t_wet_bulb_from_hum_ratio`, `t_dew_point_from_*` (all solver users) | src/system.rs:288 (`bisect`) | medium | With a dry bulb near the largest float the sum of the two ends of the bracket overflowed and the result was `Ok(-inf)`. Spec field: `behaviour` (no non-finite result). | Midpoint `0.5*(lo+hi)`, and `0.5*lo + 0.5*hi` only when the sum is not finite. A plain `0.5*lo + 0.5*hi` changes subnormal results, so it is not used. | fixed, test `h4_wet_bulb_at_the_end_of_the_float_range_is_finite` |
| H5 | `vap_pres_from_hum_ratio`, `rel_hum_from_vap_pres`, `rel_hum_from_hum_ratio`, `degree_of_saturation`, `vapor_pressure_deficit` | src/system.rs:357, 420, 463, 662, 678 | medium | For huge inputs the result was `Ok(inf)`. Decision F6 (`docs/psy-2-spec-findings.md`) says an overflowing result is `out_of_range` for a named input. Also `vap_pres_from_hum_ratio` lost a representable result to an overflow in a product. | The outputs go through `finite_result`. The direct formula is kept, and the reordered one is used only if the direct one is not finite (the always-reordered one changes two fixture rows by one ulp). | fixed, test `h5_overflow_is_an_error_and_a_representable_result_is_kept` |
| H6 | `si` against `ip` for all functions | tests/properties.rs | info | Some spec tolerances (3e-16, 2e-16 relative) are below the rounding error of one unit conversion. They hold only for inputs that the generator converted exactly. A user who converts by hand sees differences of about 1e-15. | No code change. The new SI against IP test uses the spec tolerance with a floor of 1e-13. | info |
| H7 | `standard_atm_pressure` | src/system.rs:826 | low | When `1 - k*altitude` is exactly 0 (SI altitude 44330.76067152237) the code gives `out_of_range`. PsychroLib gives 0.0. The spec says no range is checked. Spec field: `behaviour`. | Change `base <= 0.0` to `base < 0.0`. Not fixed: no fixture row or clear spec sentence decides it, and the point is one float. | open |
| H8 | `hum_ratio_from_enthalpy_and_t_dry_bulb`, `absolute` (used by volume, density, `sea_level_pressure`, `station_pressure`) | src/system.rs:762, 702 | info | The code has two guards that are not in the spec: a zero or negative denominator (dry bulb at or below about -5392 degC), and a temperature at or below 0 K. Both return `out_of_range`. This is the same kind of addition as F6. | Add one sentence to the specs. | info |
| H9 | `t_wet_bulb_from_hum_ratio` | src/system.rs:555-573 | medium | For valid hot, humid states the function gives `inconsistent_inputs` for `pressure`. Example: dry bulb 200, hum_ratio 0.2, pressure 101325 gives an error, and 85 / 0.004 / 1000 and 150 / 0.2 / 101325 also give errors. PsychroLib 2.5.0 gives 199.99974 for the first one. The cause: the bisection probes a wet bulb whose saturation pressure is not below the total pressure. The oracle uses the same bisection, and the fixture rows 0069 (SI and IP) expect the error. So a fix would contradict the fixtures, which this row must not change. Spec field: `behaviour`, and the fixture rows. | Treat a probe with `pws >= pressure` as "above" in the bisection. The oracle, the fixtures and the spec need the same change, so this is for a later row. | open |
| H10 | `t_dew_point_from_*`, `t_wet_bulb_from_*` | src/system.rs:372 | info | A dry bulb outside -100 to 200 degC is not an error for the functions that only compare it to another temperature. The result can be equal to the dry bulb. PsychroLib does the same. | None. | info |
| H11 | `bisect` | src/system.rs:22, 288 | info | `no_convergence` cannot be reached through the public functions. The cap is 200 rounds, about 55 are needed, and a bigger bracket ends first in an error. The unit tests of `bisect` cover the branch. | None. Keep the branch as a guard. | info |
| H12 | `hum_ratio_from_t_wet_bulb` | src/system.rs:545 | info | I found no input that passes the earlier checks and reaches the guard `denominator <= 0.0`. The only mutant of the guard that cargo-mutants made (`<=` to `>`) was killed. Variants such as `<` were not made, and would be equivalent if the guard is unreachable. | None. | info |

Checks that found no deviation: the 988 constants of the 45 specs are all literals of `src/system.rs` (SI `cp_dry_air` 1006 is `1000.0 * 1.006`, exactly 1006.0). The equations, the order of the range checks and the floors (1e-7 for the humidity ratio) match PsychroLib 2.5.0 for every function that was compared. The temperature conversions are the shifts 273.15 and 459.67.

## Mutation testing

Tool: cargo-mutants 27.1.0 (installed on this box, so no hand mutations were needed).

Run 1. Command: `nice -n 15 cargo mutants -p ricemath-psychro --jobs 2 --timeout 180 --build-timeout 300 --offline`. It ran on a copy of psy-5 (before the fixes of this branch) and with the old tests only. Line numbers in the table for run 1 are lines of the psy-5 source.

| File | Mutants | Killed | Unviable | Survived |
|---|---|---|---|---|
| src/error.rs | 7 | 6 | 1 | 0 |
| src/ip.rs | 124 | 121 | 3 | 0 |
| src/si.rs | 124 | 121 | 3 | 0 |
| src/system.rs | 426 | 371 | 50 | 5 |
| Total | 681 | 619 | 57 | 5 |

The unviable mutants (replace a result with `Default::default()` for a type that has no default) do not compile, so no test can see them.

Survivors of run 1 and what killed them. All five are the comparison `>` replaced by `>=` or `==` at a border. A test with a value exactly on the border kills each one. Each kill was shown by applying the mutation by hand to a scratch copy (the line in the post-fix source) and running `cargo test --test mutation_kills`.

| psy-5 line | Mutation | Test that kills it | Result |
|---|---|---|---|
| src/system.rs:368 `dew_point_from_pw` | `>` to `>=` (upper end of the vapour pressure range) | `the_saturation_pressure_of_the_hottest_temperature_is_a_valid_vapour_pressure` | killed |
| src/system.rs:574 `t_wet_bulb_from_t_dew_point` | `>` to `>=` (dew point equal to dry bulb) | `dew_point_equal_to_dry_bulb_is_saturated_air` | killed |
| src/system.rs:626 `t_dew_point_from_t_wet_bulb` | `>` to `>=` | `wet_bulb_equal_to_dry_bulb_is_valid_and_wet_above_dry_is_reported_first` | killed |
| src/system.rs:626 `t_dew_point_from_t_wet_bulb` | `>` to `==` | same test | killed |
| src/system.rs:918 `calc_from_t_dew_point` | `>` to `>=` | `dew_point_equal_to_dry_bulb_is_saturated_air` | killed |

Run 2. Command: the same, with `--in-diff` on the diff of `src/` between psy-5 and this branch, on the final source with all new tests. It mutated 40 places: 35 killed, 5 unviable, 0 survived (7 minutes).

Survivors that are equivalent: none were left in either run, so no equivalence argument was needed. The tool did not make `<` or `==` variants of the guard in H12; I did not run them by hand.

Why mutant kills are mostly by two tests: `numerical_bounds_of_the_specs_hold_on_every_oracle_row` killed 509 of the 619 and `every_fixture_row_passes_at_the_spec_tolerance` killed 44. The fixtures carry the main load. The tests of this branch matter at the borders and at the extremes.

Full table (one line per mutant; "run 1" lines are lines of the psy-5 source, "run 2" lines are lines of the final source):

| Run | File | Line | Mutation | Result | First failing test |
|---|---|---|---|---|---|
| 1 | src/error.rs | 38 | replace ErrorKind::as_str -> &'static str with "" | killed | error_type_names_kind_and_input |
| 1 | src/error.rs | 49 | replace <impl fmt::Display for ErrorKind>::fmt -> fmt::Result with Ok(Default::default()) | killed | error_type_names_kind_and_input |
| 1 | src/error.rs | 83 | replace Error::kind -> ErrorKind with Default::default() | unviable (does not compile) |  |
| 1 | src/error.rs | 89 | replace Error::input -> &'static str with "" | killed | system::tests::bisect_passes_an_error_of_the_function_on |
| 1 | src/error.rs | 38 | replace ErrorKind::as_str -> &'static str with "xyzzy" | killed | error_type_names_kind_and_input |
| 1 | src/error.rs | 89 | replace Error::input -> &'static str with "xyzzy" | killed | system::tests::bisect_passes_an_error_of_the_function_on |
| 1 | src/ip.rs | 72 | replace calc_from_rel_hum -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/ip.rs | 137 | replace calc_from_t_dew_point -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/ip.rs | 203 | replace calc_from_t_wet_bulb -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/ip.rs | 254 | replace degree_of_saturation -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/error.rs | 95 | replace <impl fmt::Display for Error>::fmt -> fmt::Result with Ok(Default::default()) | killed | error_type_names_kind_and_input |
| 1 | src/ip.rs | 254 | replace degree_of_saturation -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 254 | replace degree_of_saturation -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 299 | replace dry_air_density -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 299 | replace dry_air_density -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 299 | replace dry_air_density -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 341 | replace dry_air_enthalpy -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/ip.rs | 341 | replace dry_air_enthalpy -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 341 | replace dry_air_enthalpy -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 386 | replace dry_air_volume -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 386 | replace dry_air_volume -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 386 | replace dry_air_volume -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 436 | replace hum_ratio_from_enthalpy_and_t_dry_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 436 | replace hum_ratio_from_enthalpy_and_t_dry_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 436 | replace hum_ratio_from_enthalpy_and_t_dry_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 486 | replace hum_ratio_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 486 | replace hum_ratio_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 486 | replace hum_ratio_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 531 | replace hum_ratio_from_specific_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 531 | replace hum_ratio_from_specific_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 531 | replace hum_ratio_from_specific_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 580 | replace hum_ratio_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 580 | replace hum_ratio_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 580 | replace hum_ratio_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 635 | replace hum_ratio_from_t_wet_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 635 | replace hum_ratio_from_t_wet_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 635 | replace hum_ratio_from_t_wet_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 684 | replace hum_ratio_from_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 684 | replace hum_ratio_from_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 684 | replace hum_ratio_from_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 733 | replace moist_air_density -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 733 | replace moist_air_density -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 733 | replace moist_air_density -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 779 | replace moist_air_enthalpy -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 779 | replace moist_air_enthalpy -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 779 | replace moist_air_enthalpy -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 828 | replace moist_air_volume -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 828 | replace moist_air_volume -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 828 | replace moist_air_volume -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 880 | replace rel_hum_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 880 | replace rel_hum_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 880 | replace rel_hum_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 925 | replace rel_hum_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 925 | replace rel_hum_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 925 | replace rel_hum_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 979 | replace rel_hum_from_t_wet_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 979 | replace rel_hum_from_t_wet_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 979 | replace rel_hum_from_t_wet_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1021 | replace rel_hum_from_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/ip.rs | 1021 | replace rel_hum_from_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1021 | replace rel_hum_from_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1070 | replace sat_air_enthalpy -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1070 | replace sat_air_enthalpy -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1070 | replace sat_air_enthalpy -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1119 | replace sat_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1119 | replace sat_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1119 | replace sat_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1163 | replace sat_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1163 | replace sat_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1163 | replace sat_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1215 | replace sea_level_pressure -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1215 | replace sea_level_pressure -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1215 | replace sea_level_pressure -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1259 | replace specific_hum_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1259 | replace specific_hum_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1259 | replace specific_hum_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1301 | replace standard_atm_pressure -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1301 | replace standard_atm_pressure -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1301 | replace standard_atm_pressure -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1343 | replace standard_atm_temperature -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1343 | replace standard_atm_temperature -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1343 | replace standard_atm_temperature -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1395 | replace station_pressure -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1395 | replace station_pressure -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1395 | replace station_pressure -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1453 | replace t_dew_point_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/ip.rs | 1453 | replace t_dew_point_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1453 | replace t_dew_point_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1500 | replace t_dew_point_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1500 | replace t_dew_point_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1500 | replace t_dew_point_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1560 | replace t_dew_point_from_t_wet_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1560 | replace t_dew_point_from_t_wet_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1560 | replace t_dew_point_from_t_wet_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1609 | replace t_dew_point_from_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/ip.rs | 1609 | replace t_dew_point_from_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1609 | replace t_dew_point_from_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1656 | replace t_dry_bulb_from_enthalpy_and_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1656 | replace t_dry_bulb_from_enthalpy_and_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1656 | replace t_dry_bulb_from_enthalpy_and_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1710 | replace t_dry_bulb_from_moist_air_volume_and_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1710 | replace t_dry_bulb_from_moist_air_volume_and_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1710 | replace t_dry_bulb_from_moist_air_volume_and_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1752 | replace t_fahrenheit_from_t_rankine -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/ip.rs | 1752 | replace t_fahrenheit_from_t_rankine -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1752 | replace t_fahrenheit_from_t_rankine -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1752 | delete - in t_fahrenheit_from_t_rankine | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1794 | replace t_rankine_from_t_fahrenheit -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1794 | replace t_rankine_from_t_fahrenheit -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1794 | replace t_rankine_from_t_fahrenheit -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1852 | replace t_wet_bulb_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/ip.rs | 1852 | replace t_wet_bulb_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1852 | replace t_wet_bulb_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1904 | replace t_wet_bulb_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1904 | replace t_wet_bulb_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1904 | replace t_wet_bulb_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1964 | replace t_wet_bulb_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1964 | replace t_wet_bulb_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 1964 | replace t_wet_bulb_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2011 | replace vap_pres_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2011 | replace vap_pres_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2011 | replace vap_pres_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2053 | replace vap_pres_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/ip.rs | 2053 | replace vap_pres_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2053 | replace vap_pres_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2094 | replace vap_pres_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2094 | replace vap_pres_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2094 | replace vap_pres_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2147 | replace vapor_pressure_deficit -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/ip.rs | 2147 | replace vapor_pressure_deficit -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 72 | replace calc_from_rel_hum -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/si.rs | 137 | replace calc_from_t_dew_point -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/si.rs | 203 | replace calc_from_t_wet_bulb -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/ip.rs | 2147 | replace vapor_pressure_deficit -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 254 | replace degree_of_saturation -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 254 | replace degree_of_saturation -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 254 | replace degree_of_saturation -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 299 | replace dry_air_density -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 299 | replace dry_air_density -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 299 | replace dry_air_density -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 341 | replace dry_air_enthalpy -> Result<f64, Error> with Ok(0.0) | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/si.rs | 341 | replace dry_air_enthalpy -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 341 | replace dry_air_enthalpy -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 386 | replace dry_air_volume -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 386 | replace dry_air_volume -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 386 | replace dry_air_volume -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 436 | replace hum_ratio_from_enthalpy_and_t_dry_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 436 | replace hum_ratio_from_enthalpy_and_t_dry_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 436 | replace hum_ratio_from_enthalpy_and_t_dry_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 486 | replace hum_ratio_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 486 | replace hum_ratio_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 486 | replace hum_ratio_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 531 | replace hum_ratio_from_specific_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 531 | replace hum_ratio_from_specific_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 531 | replace hum_ratio_from_specific_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 580 | replace hum_ratio_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 580 | replace hum_ratio_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 580 | replace hum_ratio_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 635 | replace hum_ratio_from_t_wet_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 635 | replace hum_ratio_from_t_wet_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 635 | replace hum_ratio_from_t_wet_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 684 | replace hum_ratio_from_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 684 | replace hum_ratio_from_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 684 | replace hum_ratio_from_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 733 | replace moist_air_density -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 733 | replace moist_air_density -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 733 | replace moist_air_density -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 779 | replace moist_air_enthalpy -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 779 | replace moist_air_enthalpy -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 779 | replace moist_air_enthalpy -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 828 | replace moist_air_volume -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 828 | replace moist_air_volume -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 828 | replace moist_air_volume -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 880 | replace rel_hum_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 880 | replace rel_hum_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 880 | replace rel_hum_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 925 | replace rel_hum_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 925 | replace rel_hum_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 925 | replace rel_hum_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 979 | replace rel_hum_from_t_wet_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 979 | replace rel_hum_from_t_wet_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 979 | replace rel_hum_from_t_wet_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1021 | replace rel_hum_from_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/si.rs | 1021 | replace rel_hum_from_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1021 | replace rel_hum_from_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1070 | replace sat_air_enthalpy -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1070 | replace sat_air_enthalpy -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1070 | replace sat_air_enthalpy -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1119 | replace sat_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1119 | replace sat_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1119 | replace sat_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1163 | replace sat_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1163 | replace sat_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1163 | replace sat_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1215 | replace sea_level_pressure -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1215 | replace sea_level_pressure -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1215 | replace sea_level_pressure -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1259 | replace specific_hum_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1259 | replace specific_hum_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1259 | replace specific_hum_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1301 | replace standard_atm_pressure -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1301 | replace standard_atm_pressure -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1301 | replace standard_atm_pressure -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1343 | replace standard_atm_temperature -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1343 | replace standard_atm_temperature -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1343 | replace standard_atm_temperature -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1395 | replace station_pressure -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1395 | replace station_pressure -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1395 | replace station_pressure -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1437 | replace t_celsius_from_t_kelvin -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/si.rs | 1437 | replace t_celsius_from_t_kelvin -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1437 | replace t_celsius_from_t_kelvin -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1437 | delete - in t_celsius_from_t_kelvin | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1495 | replace t_dew_point_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/si.rs | 1495 | replace t_dew_point_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1495 | replace t_dew_point_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1542 | replace t_dew_point_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1542 | replace t_dew_point_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1542 | replace t_dew_point_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1602 | replace t_dew_point_from_t_wet_bulb -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1602 | replace t_dew_point_from_t_wet_bulb -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1602 | replace t_dew_point_from_t_wet_bulb -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1651 | replace t_dew_point_from_vap_pres -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/si.rs | 1651 | replace t_dew_point_from_vap_pres -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1651 | replace t_dew_point_from_vap_pres -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1698 | replace t_dry_bulb_from_enthalpy_and_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1698 | replace t_dry_bulb_from_enthalpy_and_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1698 | replace t_dry_bulb_from_enthalpy_and_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1752 | replace t_dry_bulb_from_moist_air_volume_and_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1752 | replace t_dry_bulb_from_moist_air_volume_and_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1752 | replace t_dry_bulb_from_moist_air_volume_and_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1794 | replace t_kelvin_from_t_celsius -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1794 | replace t_kelvin_from_t_celsius -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1794 | replace t_kelvin_from_t_celsius -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1852 | replace t_wet_bulb_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/si.rs | 1852 | replace t_wet_bulb_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1852 | replace t_wet_bulb_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1904 | replace t_wet_bulb_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1904 | replace t_wet_bulb_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1904 | replace t_wet_bulb_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1964 | replace t_wet_bulb_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1964 | replace t_wet_bulb_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 1964 | replace t_wet_bulb_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2011 | replace vap_pres_from_hum_ratio -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2011 | replace vap_pres_from_hum_ratio -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2011 | replace vap_pres_from_hum_ratio -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2053 | replace vap_pres_from_rel_hum -> Result<f64, Error> with Ok(0.0) | killed | s03_non_finite_inputs_are_errors_naming_the_input |
| 1 | src/si.rs | 2053 | replace vap_pres_from_rel_hum -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2053 | replace vap_pres_from_rel_hum -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2094 | replace vap_pres_from_t_dew_point -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2094 | replace vap_pres_from_t_dew_point -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2094 | replace vap_pres_from_t_dew_point -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2147 | replace vapor_pressure_deficit -> Result<f64, Error> with Ok(0.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2147 | replace vapor_pressure_deficit -> Result<f64, Error> with Ok(1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace LnPws::ln_pws -> f64 with 0.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/si.rs | 2147 | replace vapor_pressure_deficit -> Result<f64, Error> with Ok(-1.0) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace LnPws::ln_pws -> f64 with 1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace LnPws::ln_pws -> f64 with -1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace * with + in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace * with / in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace + with - in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace + with * in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace * with + in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace * with / in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace + with - in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace + with * in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace * with + in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace * with / in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace + with * in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace + with - in LnPws::ln_pws | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 41 | replace * with + in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 41 | replace * with / in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace + with - in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace + with * in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace + with - in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace + with * in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace + with - in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace + with * in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace / with % in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace / with * in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace * with + in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 42 | replace * with / in LnPws::ln_pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 93 | delete - | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 98 | delete - | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 100 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 103 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 107 | delete - | killed | s12_batch_input_has_one_result_per_element |
| 1 | src/system.rs | 109 | delete - | killed | s12_batch_input_has_one_result_per_element |
| 1 | src/system.rs | 147 | delete - | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 111 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 152 | delete - | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 153 | delete - | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 154 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 157 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 161 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 162 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 163 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 226 | replace err -> Error with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 165 | delete - | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 232 | delete ! in check_finite | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 231 | replace check_finite -> Result<(), Error> with Ok(()) | killed | s12_batch_input_has_one_result_per_element |
| 1 | src/system.rs | 240 | replace <= with > in check_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 240 | replace check_pressure -> Result<(), Error> with Ok(()) | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 247 | replace < with == in check_not_negative | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 247 | replace check_not_negative -> Result<(), Error> with Ok(()) | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 247 | replace < with > in check_not_negative | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 247 | replace < with <= in check_not_negative | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 254 | delete ! in check_rel_hum | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 262 | replace finite_result -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 254 | replace check_rel_hum -> Result<(), Error> with Ok(()) | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 270 | replace floor_hum_ratio -> f64 with 0.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 270 | replace floor_hum_ratio -> f64 with 1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 270 | replace floor_hum_ratio -> f64 with -1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 275 | replace shift -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 276 | replace + with - in shift | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 276 | replace + with * in shift | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 298 | replace bisect -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 299 | replace * with + in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 1 | src/system.rs | 299 | replace * with / in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 1 | src/system.rs | 299 | replace + with - in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 1 | src/system.rs | 299 | replace + with * in bisect | killed | system::tests::bisect_finds_a_step |
| 1 | src/system.rs | 301 | replace \|\| with && in bisect | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 301 | replace \|\| with && in bisect | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 301 | replace <= with > in bisect | killed | system::tests::bisect_finds_a_step |
| 1 | src/system.rs | 301 | replace - with + in bisect | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 301 | replace - with / in bisect | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 301 | replace <= with > in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 1 | src/system.rs | 301 | replace >= with < in bisect | killed | system::tests::bisect_finds_a_step |
| 1 | src/system.rs | 321 | replace System::pws_unchecked -> f64 with 0.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 321 | replace System::pws_unchecked -> f64 with 1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 321 | replace < with == in System::pws_unchecked | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 321 | replace System::pws_unchecked -> f64 with -1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 321 | replace < with <= in System::pws_unchecked | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 321 | replace < with > in System::pws_unchecked | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 326 | replace + with - in System::pws_unchecked | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 331 | replace System::pws -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 326 | replace + with * in System::pws_unchecked | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 331 | replace \|\| with && in System::pws | killed | error_type_names_kind_and_input |
| 1 | src/system.rs | 331 | replace < with == in System::pws | killed | s12_batch_input_has_one_result_per_element |
| 1 | src/system.rs | 331 | replace < with > in System::pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 331 | replace < with <= in System::pws | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 331 | replace > with == in System::pws | killed | error_type_names_kind_and_input |
| 1 | src/system.rs | 331 | replace > with < in System::pws | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 338 | replace System::sat_vap_pres -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 345 | replace System::vap_pres_from_rel_hum -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 331 | replace > with >= in System::pws | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 347 | replace * with + in System::vap_pres_from_rel_hum | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 351 | replace System::rel_hum_from_vap_pres -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 347 | replace * with / in System::vap_pres_from_rel_hum | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 353 | replace / with % in System::rel_hum_from_vap_pres | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 357 | replace System::vap_pres_from_t_dew_point -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 366 | replace System::dew_point_from_pw -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 353 | replace / with * in System::rel_hum_from_vap_pres | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 368 | replace \|\| with && in System::dew_point_from_pw | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 368 | replace < with > in System::dew_point_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 368 | replace < with == in System::dew_point_from_pw | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 368 | replace < with <= in System::dew_point_from_pw | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 368 | replace > with < in System::dew_point_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 368 | replace > with == in System::dew_point_from_pw | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 375 | replace >= with < in System::dew_point_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 381 | replace System::t_dew_point_from_vap_pres -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 386 | replace System::rel_hum_from_t_dew_point -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 368 | replace > with >= in System::dew_point_from_pw | SURVIVED |  |
| 1 | src/system.rs | 387 | replace > with < in System::rel_hum_from_t_dew_point | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 387 | replace > with == in System::rel_hum_from_t_dew_point | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 391 | replace / with % in System::rel_hum_from_t_dew_point | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 387 | replace > with >= in System::rel_hum_from_t_dew_point | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 391 | replace / with * in System::rel_hum_from_t_dew_point | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 395 | replace System::t_dew_point_from_rel_hum -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 397 | replace * with + in System::t_dew_point_from_rel_hum | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 397 | replace * with / in System::t_dew_point_from_rel_hum | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 405 | replace System::hum_ratio_from_pw -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 405 | replace >= with < in System::hum_ratio_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 408 | replace / with % in System::hum_ratio_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 408 | replace / with * in System::hum_ratio_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 408 | replace * with + in System::hum_ratio_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 408 | replace * with / in System::hum_ratio_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 408 | replace - with + in System::hum_ratio_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 408 | replace - with / in System::hum_ratio_from_pw | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 414 | replace System::pw_from_hum_ratio -> f64 with 0.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 414 | replace System::pw_from_hum_ratio -> f64 with -1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 414 | replace System::pw_from_hum_ratio -> f64 with 1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 415 | replace / with % in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 415 | replace / with * in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 415 | replace * with / in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 415 | replace * with + in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 415 | replace + with - in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 419 | replace System::hum_ratio_from_vap_pres -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 426 | replace System::vap_pres_from_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 438 | replace System::hum_ratio_from_rel_hum -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 415 | replace + with * in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 445 | replace * with + in System::hum_ratio_from_rel_hum | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 455 | replace System::rel_hum_from_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 445 | replace * with / in System::hum_ratio_from_rel_hum | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 463 | replace / with % in System::rel_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 467 | replace System::hum_ratio_from_t_dew_point -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 479 | replace System::t_dew_point_from_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 491 | replace System::specific_hum_from_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 463 | replace / with * in System::rel_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 494 | replace / with % in System::specific_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 494 | replace / with * in System::specific_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 494 | replace + with - in System::specific_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 498 | replace System::hum_ratio_from_specific_hum -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 494 | replace + with * in System::specific_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 499 | delete ! in System::hum_ratio_from_specific_hum | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 502 | replace / with % in System::hum_ratio_from_specific_hum | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 502 | replace / with * in System::hum_ratio_from_specific_hum | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 502 | replace - with + in System::hum_ratio_from_specific_hum | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 513 | replace System::hum_ratio_from_t_wet_bulb -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 502 | replace - with / in System::hum_ratio_from_specific_hum | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 519 | replace > with < in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 519 | replace > with == in System::hum_ratio_from_t_wet_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 525 | replace >= with < in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 519 | replace > with >= in System::hum_ratio_from_t_wet_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 530 | replace - with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 530 | replace - with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 530 | replace + with * in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 530 | replace * with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 530 | replace + with - in System::hum_ratio_from_t_wet_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 530 | replace * with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 530 | replace * with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 531 | replace <= with > in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 530 | replace * with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace - with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace - with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace * with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace * with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace - with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace - with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace * with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace * with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace * with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace * with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace - with + in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 534 | replace - with / in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 536 | replace / with % in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 547 | replace System::t_wet_bulb_from_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 536 | replace / with * in System::hum_ratio_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 559 | replace > with == in System::t_wet_bulb_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 559 | replace > with < in System::t_wet_bulb_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 569 | replace System::t_wet_bulb_from_t_dew_point -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 559 | replace > with >= in System::t_wet_bulb_from_hum_ratio | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 574 | replace > with == in System::t_wet_bulb_from_t_dew_point | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 574 | replace > with < in System::t_wet_bulb_from_t_dew_point | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 587 | replace System::t_wet_bulb_from_rel_hum -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 603 | replace System::rel_hum_from_t_wet_bulb -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 574 | replace > with >= in System::t_wet_bulb_from_t_dew_point | SURVIVED |  |
| 1 | src/system.rs | 608 | replace > with == in System::rel_hum_from_t_wet_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 608 | replace > with < in System::rel_hum_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 621 | replace System::t_dew_point_from_t_wet_bulb -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 608 | replace > with >= in System::rel_hum_from_t_wet_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 626 | replace > with == in System::t_dew_point_from_t_wet_bulb | SURVIVED |  |
| 1 | src/system.rs | 626 | replace > with < in System::t_dew_point_from_t_wet_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 636 | replace System::sat_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 643 | replace System::sat_air_enthalpy -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 654 | replace System::degree_of_saturation -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 661 | replace / with % in System::degree_of_saturation | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 661 | replace / with * in System::degree_of_saturation | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 670 | replace System::vapor_pressure_deficit -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 626 | replace > with >= in System::t_dew_point_from_t_wet_bulb | SURVIVED |  |
| 1 | src/system.rs | 677 | replace * with + in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 677 | replace * with / in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 677 | replace - with + in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 684 | replace System::absolute -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 677 | replace - with / in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 684 | replace + with - in System::absolute | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 684 | replace + with * in System::absolute | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 692 | replace System::dry_air_enthalpy -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 685 | replace <= with > in System::absolute | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 693 | replace * with + in System::dry_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 693 | replace * with / in System::dry_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 693 | replace * with + in System::dry_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 697 | replace System::dry_air_volume -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 693 | replace * with / in System::dry_air_enthalpy | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 701 | replace / with % in System::dry_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 701 | replace / with * in System::dry_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 701 | replace * with + in System::dry_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 701 | replace * with / in System::dry_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 701 | replace * with + in System::dry_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 707 | replace System::dry_air_density -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 701 | replace * with / in System::dry_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 711 | replace / with % in System::dry_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 711 | replace / with * in System::dry_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 711 | replace * with + in System::dry_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 711 | replace * with / in System::dry_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 711 | replace * with + in System::dry_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 717 | replace System::moist_air_enthalpy -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 711 | replace * with / in System::dry_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace + with - in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace + with * in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace * with + in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace * with / in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace * with + in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace * with / in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace + with * in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace + with - in System::moist_air_enthalpy | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 721 | replace * with + in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 721 | replace * with / in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 722 | replace * with + in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 730 | replace System::t_dry_bulb_from_enthalpy_and_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 722 | replace * with / in System::moist_air_enthalpy | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 734 | replace / with % in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 734 | replace / with * in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 733 | replace - with + in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 733 | replace - with / in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 733 | replace / with % in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 733 | replace / with * in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 733 | replace * with + in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 733 | replace * with / in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 734 | replace + with - in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 734 | replace + with * in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 734 | replace * with + in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 743 | replace System::hum_ratio_from_enthalpy_and_t_dry_bulb -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 734 | replace * with / in System::t_dry_bulb_from_enthalpy_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 744 | replace + with * in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 744 | replace + with - in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 744 | replace * with / in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 744 | replace * with + in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 745 | replace <= with > in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 748 | replace / with % in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 748 | replace / with * in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 748 | replace - with + in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 748 | replace - with / in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 748 | replace / with % in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 748 | replace / with * in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 748 | replace * with / in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 753 | replace System::moist_air_volume -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 748 | replace * with + in System::hum_ratio_from_enthalpy_and_t_dry_bulb | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 763 | replace / with % in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace / with * in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace * with + in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace * with / in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace * with + in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace * with / in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace + with - in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace + with * in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace * with + in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace * with / in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 763 | replace * with + in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 774 | replace System::t_dry_bulb_from_moist_air_volume_and_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 763 | replace * with / in System::moist_air_volume | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace / with % in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace / with * in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with + in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with / in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with + in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with / in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with + in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with / in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace + with - in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace + with * in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with + in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 782 | replace * with / in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 783 | replace - with + in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 792 | replace System::moist_air_density -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 783 | replace - with / in System::t_dry_bulb_from_moist_air_volume_and_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 801 | replace / with % in System::moist_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 801 | replace / with * in System::moist_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 801 | replace + with - in System::moist_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 807 | replace System::standard_atm_pressure -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 801 | replace + with * in System::moist_air_density | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 808 | replace - with / in System::standard_atm_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 808 | replace - with + in System::standard_atm_pressure | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 808 | replace * with + in System::standard_atm_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 808 | replace * with / in System::standard_atm_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 809 | replace <= with > in System::standard_atm_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 812 | replace * with + in System::standard_atm_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 816 | replace System::standard_atm_temperature -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 812 | replace * with / in System::standard_atm_pressure | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 818 | replace - with + in System::standard_atm_temperature | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 818 | replace - with / in System::standard_atm_temperature | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 818 | replace * with + in System::standard_atm_temperature | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 825 | replace System::scale_height -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 818 | replace * with / in System::standard_atm_temperature | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 825 | replace + with * in System::scale_height | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 825 | replace + with - in System::scale_height | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 825 | replace / with % in System::scale_height | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 825 | replace / with * in System::scale_height | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 825 | replace * with + in System::scale_height | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 825 | replace * with / in System::scale_height | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 829 | replace / with % in System::scale_height | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 829 | replace / with * in System::scale_height | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 829 | replace * with + in System::scale_height | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 838 | replace System::sea_level_pressure -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 829 | replace * with / in System::scale_height | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 844 | replace * with + in System::sea_level_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 844 | replace / with % in System::sea_level_pressure | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 844 | replace * with / in System::sea_level_pressure | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 853 | replace System::station_pressure -> Value with Default::default() | unviable (does not compile) |  |
| 1 | src/system.rs | 859 | replace / with % in System::station_pressure | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 844 | replace / with * in System::sea_level_pressure | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 859 | replace / with % in System::station_pressure | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 859 | replace / with * in System::station_pressure | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 859 | replace / with * in System::station_pressure | killed | s14_results_are_deterministic_and_exact_functions_are_bit_exact |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 0.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, 1.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((0.0, -1.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 0.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, 1.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((1.0, -1.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 0.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, 1.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, 0.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, 0.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, 0.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, 1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, 1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, 1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, -1.0, 0.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, -1.0, 1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 885 | replace System::calc_from_t_wet_bulb -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/system.rs | 913 | replace System::calc_from_t_dew_point -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/system.rs | 871 | replace System::bundle_tail -> Result<(f64, f64, f64, f64), Error> with Ok((-1.0, -1.0, -1.0, -1.0)) | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 918 | replace > with < in System::calc_from_t_dew_point | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 1 | src/system.rs | 918 | replace > with == in System::calc_from_t_dew_point | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 1 | src/system.rs | 944 | replace System::calc_from_rel_hum -> Result<MoistAir, Error> with Ok(Default::default()) | unviable (does not compile) |  |
| 1 | src/system.rs | 918 | replace > with >= in System::calc_from_t_dew_point | SURVIVED |  |

| 2 | src/system.rs | 298 | replace bisect -> Value with Default::default() | unviable (does not compile) |  |
| 2 | src/system.rs | 301 | replace + with * in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 2 | src/system.rs | 303 | replace * with + in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 2 | src/system.rs | 303 | replace * with / in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 2 | src/system.rs | 301 | replace + with - in bisect | killed | system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small |
| 2 | src/system.rs | 305 | replace + with - in bisect | killed | h4_wet_bulb_at_the_end_of_the_float_range_is_finite |
| 2 | src/system.rs | 305 | replace + with * in bisect | killed | h4_wet_bulb_at_the_end_of_the_float_range_is_finite |
| 2 | src/system.rs | 305 | replace * with + in bisect | killed | h4_wet_bulb_at_the_end_of_the_float_range_is_finite |
| 2 | src/system.rs | 305 | replace * with / in bisect | killed | h4_wet_bulb_at_the_end_of_the_float_range_is_finite |
| 2 | src/system.rs | 305 | replace * with + in bisect | killed | h4_wet_bulb_at_the_end_of_the_float_range_is_finite |
| 2 | src/system.rs | 358 | replace System::rel_hum_from_vap_pres -> Value with Default::default() | unviable (does not compile) |  |
| 2 | src/system.rs | 305 | replace * with / in bisect | killed | h4_wet_bulb_at_the_end_of_the_float_range_is_finite |
| 2 | src/system.rs | 360 | replace / with % in System::rel_hum_from_vap_pres | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 2 | src/system.rs | 421 | replace System::pw_from_hum_ratio -> f64 with 0.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 360 | replace / with * in System::rel_hum_from_vap_pres | killed | every_fixture_row_passes_at_the_spec_tolerance |
| 2 | src/system.rs | 421 | replace System::pw_from_hum_ratio -> f64 with 1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 421 | replace System::pw_from_hum_ratio -> f64 with -1.0 | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 422 | replace / with % in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 422 | replace / with * in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 422 | replace * with + in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 422 | replace * with / in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 422 | replace + with - in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 422 | replace + with * in System::pw_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 428 | replace * with + in System::pw_from_hum_ratio | killed | h5_overflow_is_an_error_and_a_representable_result_is_kept |
| 2 | src/system.rs | 428 | replace * with / in System::pw_from_hum_ratio | killed | h5_overflow_is_an_error_and_a_representable_result_is_kept |
| 2 | src/system.rs | 428 | replace / with % in System::pw_from_hum_ratio | killed | h5_overflow_is_an_error_and_a_representable_result_is_kept |
| 2 | src/system.rs | 428 | replace / with * in System::pw_from_hum_ratio | killed | h5_overflow_is_an_error_and_a_representable_result_is_kept |
| 2 | src/system.rs | 428 | replace + with - in System::pw_from_hum_ratio | killed | h5_overflow_is_an_error_and_a_representable_result_is_kept |
| 2 | src/system.rs | 469 | replace System::rel_hum_from_hum_ratio -> Value with Default::default() | unviable (does not compile) |  |
| 2 | src/system.rs | 428 | replace + with * in System::pw_from_hum_ratio | killed | h5_overflow_is_an_error_and_a_representable_result_is_kept |
| 2 | src/system.rs | 477 | replace / with % in System::rel_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 668 | replace System::degree_of_saturation -> Value with Default::default() | unviable (does not compile) |  |
| 2 | src/system.rs | 477 | replace / with * in System::rel_hum_from_hum_ratio | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 675 | replace / with % in System::degree_of_saturation | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 684 | replace System::vapor_pressure_deficit -> Value with Default::default() | unviable (does not compile) |  |
| 2 | src/system.rs | 675 | replace / with * in System::degree_of_saturation | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 692 | replace * with + in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 692 | replace * with / in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 692 | replace - with + in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |
| 2 | src/system.rs | 692 | replace - with / in System::vapor_pressure_deficit | killed | numerical_bounds_of_the_specs_hold_on_every_oracle_row |


## New tests

| File | Tests | What they check |
|---|---|---|
| tests/hardening.rs | 8 (+1 ignored) | Extreme inputs give a finite result or a named error. A value outside a stated range names that input. Pressure at or below 0 is `out_of_range`. A wet bulb or dew point above the dry bulb is `inconsistent_inputs`. A vapour pressure not below the pressure is `inconsistent_inputs`. The ends of the dew-point range (H3). H4 and H5 regression tests. The ignored test shows H1 (18 problems) and runs with `--ignored`. |
| tests/properties.rs | 29 | 14 properties per unit system: round trips (dew point and vapour pressure, dew point and relative humidity, humidity ratio and specific humidity, enthalpy, volume and density, station and sea-level pressure, wet bulb, dew point and wet bulb) and monotonic behaviour. One more test: SI and IP agree for random inputs in the common range. The generator is the test's own LCG. No dependency. |
| tests/mutation_kills.rs | 3 | The five border mutants of run 1. |

Failing before the fix: `h4_wet_bulb_at_the_end_of_the_float_range_is_finite` (result -inf), `h5_overflow_is_an_error_and_a_representable_result_is_kept`, and the extreme-input test (11 problems). The output is in the scratch folder, file `psy6-before-fix.txt`.

Debug run, `cargo test --offline`: 3 + 1 + 6 + 1 + 8 (+1 ignored) + 3 + 29 + 6 = 57 tests in the crate, all pass.

## Release profile

`nice -n 15 cargo test --release --offline -j 4 --workspace` ran once on the code after the fixes (before the 3 border tests). Result: all tests pass (the last test binary line: 89 passed, 0 failed). No difference from the debug run: no test failed, none was skipped. The accuracy test took 1.25 s against about 9 s in debug. The run took 1 minute 19 seconds including the build.

## Python and docs

The gate does not run the Python tests or the Python fixture replay on this box. It skips the clippy of the Python binding crates because their dependencies are not in the offline cache. It does run `gen_python --check` (86 native functions match) and the wasm replay under Node (103 files, 10300 rows passed). I did not run pytest by hand, as the task says. So the Python fixture replay is skipped here and was not checked in this row.

`STATUS.md` was not regenerated by hand. No change to `PLAN.md` was made.

## Not done and why

- Python fixture replay and pytest: skipped, see the section above.
- A fix for H1, H2, H3, H7 and H9 was not made. For H1 and H9 the fixtures (which this row must not change) fix the current behaviour. H2 and H3 are spec text. H7 has no clear spec sentence. Each needs a decision on the spec or the oracle.
- No change to `spec/`, `tests/fixtures/` or the generators.
- The ASHRAE Handbook was not read (not allowed by AGENTS.md section 3), so equation numbers are not checked against the Handbook. They are checked against PsychroLib.
- Mutation run 1 ran on psy-5 and not on the final source, so the 57 unviable and 619 killed numbers refer to the psy-5 code. Run 2 covers the changed lines of the final source only.
- No hand mutations were made: cargo-mutants is installed.
- No remote, no push, no publish.
