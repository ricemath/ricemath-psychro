SVERIF audit, 2026-12-04. Base: 7607ba17dc981089eeffbbdbbf376f84b24ffc58. Provisional crate grade B: sampled numerical checks pass; verification is incomplete. No implementation fixes. The launcher-required worker note is the sixth new file, an explicit exception to the five deliverable files.
Evidence: `cargo test --offline -j 4 --test sverif` passes both tests; final overlap-checking replay completed in 3.74 s total. Fresh TSV: 1,032 input tuples (six per unit/width), 1,464 outputs, mpmath 1.3.0 at 50 digits, 17 significant output digits. Columns: function, unit, width, case, up to three named input columns (`-` padding), output, O, X. Bundle outputs repeat the same input tuple. Candidate selection accepts six successful points; it does not ensure every requested range-note end and regime is selected. Expected values never call the crate. Existing O/X/T/M fixtures remain unchanged.
Host evidence: focused fixtures/hardening/properties/routes/f32/batch/independent-data suites passed (61 tests). Workspace tests passed, including 199 core doctests. Go/cgo suites passed; ctypes 210 tests passed; pyo3 call/state/batch/full-replay subset 28 tests passed. C replay passed 10,404 f64 rows and 86 f32 smoke rows across 172 exports; its f32 table is not a full f32 fixture replay. Public API fallback: src/lib.rs pub exports and the si/ip/si32/ip32 declarations; 43 functions per unit module, 45 unique functions. `cargo public-api` and `cargo llvm-cov` are absent (`cargo --list`); coverage SKIPPED and never used as correctness proof. No network attempted under the session network restriction; local mpmath was copied into target/sverif-venv. No local pinned PsychroLib checkout was found in permitted inputs; fresh X SKIPPED.
F1 (B), all SKIPPED statements below: missing tools/sources or incomplete exhaustive evidence. `rustup target list --installed` returns only x86_64-unknown-linux-gnu. The exact requested temporary/cache-isolated gate exits 1 with `ERROR: required Rust target 'thumbv7em-none-eabihf' is not installed; install it with rustup target add thumbv7em-none-eabihf`. wasm32 and aarch64 targets are also absent. This is not a green release assessment.
F2 (B), D3.22 and convergence-dependent binding rows: no public NoConvergence witness. `src/system.rs::bisect` returns it after the iteration cap; `system::tests::bisect_ends_with_no_convergence_when_the_cap_is_too_small` injects a private cap. Go system_test.go likewise tests private bisect. C mutants_1_error_code.rs tests synthetic code 3 decoding. None establishes public reachability. This is a missing error-path proof, not an observed wrong public result.
F3 (B), D6.4: blanket f64 widening in src/lib.rs:10–14 and si32/ip32 module docs conflicts with D45's caller-type general algorithms. Existing round-once tests prove the current documented widening behavior. Resolution requires an owner-consistent classification of coefficient formulas and general algorithms; no numerical defect asserted here.
F4 (B), D6.6/D7.5: obsolete scope/exclusion text. PLAN.md Scope excludes Python from this repository despite both bindings being present; specgen.py still emits the old S13 exclusion. Current f32_api tests provide substitute f32 coverage, but do not make the exclusion wording accurate.
Bindings read: capi/tests/{mutants_1_error_code.rs,replay.c,smoke.c,threads.c}; tools/wasm-replay/{bits.mjs,replay.js,f32-contract.js,smoke.mjs,check-types.mjs}; Go fixture/system/cgo tests; Python ctypes and pyo3 call/state/batch/full-replay tests. Full replay readers enumerate every applicable function; no missing binding function was demonstrated. All bindings lack a demonstrated public NoConvergence witness. Rust-bit replay alone is wrapper evidence; it is not an independent O route. Python sample tests are supplemented by test_replay.py full-stream tests. SIMD unsafe is explicitly allowed by src/lib.rs:64–71 (expect unsafe_code, architecture intrinsics); it is not a finding.
No C/D/F finding was established, so no ignored failing regression is added. `cargo test --offline --test sverif -- --ignored` ran zero tests (0 passed, 0 failed, 2 filtered out); it does not claim to reproduce a defect.
| Statement ID | Result | Evidence / limitation |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18, D1.19, D1.20, D1.21, D1.22, D1.23, D1.24, D1.25, D1.26, D1.27, D1.28, D1.29, D1.30, D1.31, D1.32, D1.33, D1.34, D1.35, D1.36, D1.37, D1.38, D1.39, D1.40, D1.41, D1.42, D1.43, D1.44, D1.45 | yes | tests/sverif.rs::fresh_oracle_points; tests/f32_api.rs::public_inventory: all 45 names, 86 unit cells, both widths compile and execute. |
| D1.46 | yes | src/lib.rs:56–76 exports; tests/batch.rs and tests/f32_api.rs compile state fields and modules. |
| D1.47 | SKIPPED | F1: exhaustive statement-specific evidence unavailable; see limits below. |
| D1.48 | SKIPPED | F1: exhaustive statement-specific evidence unavailable; see limits below. |
| D1.49 | SKIPPED | F1: existing thread tests read, but no concurrent fresh SI/IP probe run. |
| D1.50 | yes | rg -n 'todo!|unimplemented!|panic!' src/ returned no matches; fresh calls cover all scope functions. |
| D2.1 | yes | fresh_oracle_points: 1,464 independent O output comparisons, spec route O bounds; sampled domain only. |
| D2.2 | SKIPPED | F1: pinned upstream checkout absent; X column is -, never counted as a comparison. |
| D2.3 | SKIPPED | F1: fresh conversion results pass, but dedicated fresh cancellation probes not generated. |
| D2.4 | yes | fresh_oracle_points: SI/IP sat_vap_pres over ice/water and near range ends. |
| D2.5 | yes | fresh_oracle_points: humidity/specification conversions, O formula values. |
| D2.6 | SKIPPED | F1: six-point selection can exhaust its budget before both wet-bulb regimes; existing fixtures cover branches. |
| D2.7 | yes | fresh_oracle_points solver outputs use common::measure K metric and spec O bounds. |
| D2.8 | yes | fresh_oracle_points: all enthalpy, density, volume and inverse functions, both unit systems. |
| D2.9 | yes | fresh_oracle_points: standard atmosphere and station/sea-level pressure, both units. |
| D2.10 | yes | fresh_oracle_points: every composite and all eight bundle outputs independently evaluated. |
| D2.11 | yes | fresh_oracle_points evaluates O after f32 input rounding; f32_api::round_once verifies the current widening contract. |
| D2.12 | yes | tests/independent_data.rs passes; O checks algorithm agreement, T/M model evidence stays separate. |
| D3.1 | yes | tests/sverif.rs::nonfinite_arguments_name_the_public_input: each argument, NaN and both infinities, both widths. |
| D3.2 | SKIPPED | F1: existing edge_cases/hardening cover many cases; every-argument signed-zero contract not independently enumerated. |
| D3.3 | SKIPPED | F1: hardening extreme tests pass, but not every requested magnitude/sign in both caller widths with independent expectations. |
| D3.4 | SKIPPED | F1: hardening::a_value_outside_a_stated_range_names_that_input passes; complete f32 neighbor matrix unavailable. |
| D3.5 | SKIPPED | F1: fresh sampling does not establish every unstated-range extension. |
| D3.6 | yes | hardening range tests and fixtures_replay cover RH endpoints and outside errors; f32_api::domain_errors passes. |
| D3.7 | SKIPPED | F1: endpoint fixtures replayed; greatest-below-one cases not independently mapped for both widths. |
| D3.8 | SKIPPED | F1: floor fixtures pass; full adjacent-neighbor matrix not independently mapped. |
| D3.9 | yes | hardening::pressure_at_or_below_zero_is_out_of_range and f32_api::domain_errors pass. |
| D3.10 | yes | hardening::vapour_pressure_not_below_total_pressure_is_inconsistent passes; fixture replay passes. |
| D3.11 | SKIPPED | F1: pressure-conflict fixtures pass; complete saturation-neighbor matrix unavailable. |
| D3.12 | yes | hardening::wet_bulb_or_dew_point_above_dry_bulb_is_inconsistent passes. |
| D3.13 | SKIPPED | F1: pws_unchecked uses t < t_triple for ice, with decimal-threshold explanation; complete fresh neighbor chains absent. |
| D3.14 | SKIPPED | F1: inverse convention inspected in oracle; no fresh exact-gap probe generated. |
| D3.15 | SKIPPED | F1: existing branch fixtures pass; no complete fresh dependent-chain neighbor matrix. |
| D3.16 | yes | hardening::dew_point_from_vap_pres_accepts_exactly_the_saturation_pressures_of_the_ends passes (f64). |
| D3.17 | yes | hardening::h1_every_error_names_an_input_of_the_function and f32_api::domain_errors pass; fixture errors name moisture input. |
| D3.18 | yes | tests/psy8.rs dry-bulb regression tests run in workspace suite; hardening range test passes. |
| D3.19 | yes | tests/psy7.rs hot-humid regressions; oracle _wet_bulb_probe_above and system solver convention inspected. |
| D3.20 | SKIPPED | F1: overflow/guard tests pass; full below/equal/above denominator matrix not mapped. |
| D3.21 | SKIPPED | F1: zero-base regression exists in tests/psy7.rs; fresh exact threshold-neighbor O checks not generated. |
| D3.22 | no | F2: public NoConvergence witness absent; only injected private solver test supplies this variant. |
| D3.23 | yes | hardening::h1_every_error_names_an_input_of_the_function and nonfinite_arguments_name_the_public_input pass; error fixtures replay. |
| D3.24 | SKIPPED | F1: f32_api::round_once passes existing format cases; independent O overflow/underflow/cancellation matrix absent. |
| D3.25 | SKIPPED | F1/F2: private bisect cap test passes; no public failing-to-converge input identified. |
| D4.1 | yes | fixtures_replay route I plus properties.rs SI/IP round trips pass in sampled admissible domains. |
| D4.2 | SKIPPED | F1: clipped/floored cases occur in fixtures; no complete fresh projection-property matrix. |
| D4.3 | yes | fixtures_replay route I reciprocal-pair checks use the spec bound. |
| D4.4 | SKIPPED | F1: fresh density/volume outputs separately pass O; direct dry-air-mass-basis product assertion not added. |
| D4.5 | SKIPPED | F1: independent specific-humidity outputs pass; explicit mass-fraction conservation probe not added. |
| D4.6 | SKIPPED | F1: deficit fresh values pass O; explicit fresh pressure-sum property not added. |
| D4.7 | yes | routes::route_c_composites_equal_the_combination_of_their_parts and route_l_known_limits pass. |
| D4.8 | yes | routes::route_l_known_limits and properties SI/IP saturation round trips pass. |
| D4.9 | yes | routes::route_p_dew_point_wet_bulb_dry_bulb_are_ordered passes with branch exclusions. |
| D4.10 | yes | routes::route_p_saturation_pressure_rises_with_temperature_across_the_triple_point; properties dew-point monotonic tests pass. |
| D4.11 | yes | properties.rs SI/IP humidity_functions_are_monotonic passes. |
| D4.12 | yes | properties.rs SI/IP moist_air_state_functions_are_monotonic passes. |
| D4.13 | yes | properties.rs standard_atmosphere_falls_with_altitude and station_and_sea_level_pressure_are_inverse pass. |
| D4.14 | yes | properties::si_and_ip_agree_for_random_inputs_inside_the_common_range; fixture U replay uses spec bounds. |
| D5.1 | SKIPPED | F1: replay inventories read; host C/Go/Python checks available, actual wasm consumer unavailable without target. |
| D5.2 | yes | C99 capi/tests/replay.c consumer compiled and replayed 10,404 f64 rows plus 86 f32 rows; every applicable export exercised. |
| D5.3 | SKIPPED | F1/F2: C error-code tests cover names and packing, including synthetic code 3; public convergence witness absent. |
| D5.4 | SKIPPED | F1: wasm metadata replay read, wasm target missing. |
| D5.5 | SKIPPED | F1/F2: raw wasm execution unavailable; no public code-3 witness. |
| D5.6 | SKIPPED | F1: bits/smoke/types scripts read; wasm target missing for consumer execution. |
| D5.7 | SKIPPED | F1/F2: JS error tests inspected; execution unavailable, convergence witness absent. |
| D5.8 | yes | go -C go test ./... passes pure Go inventory, fixtures, states and conversions. |
| D5.9 | SKIPPED | F1/F2: Go tests include constructed NoConvergence errors and a private bisect witness, no public witness. |
| D5.10 | yes | go -C go test ./... passes cgo calls for all function/unit/width cells and convenience calls. |
| D5.11 | yes | python/tests: 210 passed, including full fixture replay and state constructors. |
| D5.12 | SKIPPED | F1/F2: ctypes full fixture replay covers reachable errors/selectors/loader; convergence witness absent. |
| D5.13 | yes | pyo3 call/state/replay tests: part of 28 passing selected tests, all function/unit/width cells checked. |
| D5.14 | yes | pyo3 test_batch.py and test_replay.py batch tests passed, including full streams and invalid-buffer checks. |
| D5.15 | SKIPPED | F1/F2: pyo3 replay includes reachable fixture errors; no public convergence witness. |
| D5.16 | SKIPPED | F1: existing full replay readers cover all names; wasm replay and independent fresh binding comparisons unavailable. |
| D5.17 | SKIPPED | F1: existing same-bit replay is not independent fresh O evidence for every binding. |
| D6.1 | SKIPPED | F1: function-doc lint passes; exhaustive item-by-item binding/type/constant units audit not completed. |
| D6.2 | SKIPPED | F1: function-doc lint checks structure, not every range/guard claim; full semantic audit incomplete. |
| D6.3 | SKIPPED | F1: inspected core Sources blocks use pinned PsychroLib and indirect ASHRAE attribution; exhaustive citation audit incomplete. |
| D6.4 | no | F3: src/si32.rs:3 and src/ip32.rs:3 widen the complete calculation, including solvers, rather than D45 caller-type algorithms. |
| D6.5 | SKIPPED | F1: host Rust doctests run; all-items examples in all binding languages not established. |
| D6.6 | no | F4: PLAN.md Scope says Python is in another repository, while python/ctypes and python/pyo3 are present here. |
| D6.7 | SKIPPED | F1: independent_data test checks model labels; every public accuracy claim not exhaustively audited. |
| D7.1 | SKIPPED | F1: O generator chain read and independent; original X generation cannot be reverified without pinned checkout. |
| D7.2 | yes | 45 specs expose O/X and additional kinds; O psychro_model imports no implementation; fixture replay and speccheck pass. |
| D7.3 | SKIPPED | F1: new probes use common::measure and route-specific tol32; every existing assertion tolerance not exhaustively audited. |
| D7.4 | SKIPPED | F1: property skips include inverse-gap/boiling exclusions; full exclusion-to-substitute-coverage map incomplete. |
| D7.5 | no | F4: tools/oracle/specgen.py EDGE_REASON S13 still says f32 is not offered; tests/edge_cases.rs skips S13 despite current f32 API. |
| D7.6 | yes | fresh_points.py fixture_inputs checks both caller widths; tests/sverif.rs also rejects matching fixture tuples. |
| D7.7 | SKIPPED | F1: host batch scalar/AVX2 checks pass; aarch64 target absent, no cross-architecture comparison run. |
| D7.8 | SKIPPED | F1: requested gate exits 1 at missing thumbv7em-none-eabihf prerequisite; no GATE GREEN. |
| D7.9 | SKIPPED | F1: checklist has 134 unique IDs, 146 lines; historic SVERIF-1 path-only change not independently reconstructed. |
SVERIF: B 2026-12-04 7607ba17dc981089eeffbbdbbf376f84b24ffc58
