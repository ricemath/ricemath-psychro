Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete the `ErrorKind::NoConvergence` match arm | The only producer is `src/system.rs::bisect`, and both production callers pass 200 iterations on a finite bracket at most 540 degrees wide that hits the `1.0e-14` width stop or midpoint adjacency after fewer than 60 halvings, so no exported call can supply this kind. |

This equivalence is for the current exported API. Deleting the arm would encode a hypothetical `NoConvergence` error as kind 4 instead of kind 3. `Error::new` in `src/error.rs` is private to the core crate, so a C caller and a C API test cannot construct that error. The core unit test that exhausts a cap of 3 iterations cannot pass its error into this crate. No production change is required.

`System::dew_point_from_pw` bisects `[t_min, t_max]`. `System::t_wet_bulb_from_hum_ratio` bisects `[dew, t_dry_bulb]` after the dry bulb is validated and the dew point is capped at that dry bulb. SI bounds are -100 to 200. IP bounds are -148 to 392, a width of 540. An inverted bracket has a negative width and returns on the first check. Each successful probe halves the bracket, and a probe error returns immediately as its own kind. `log2(540 / 1.0e-14)` is about 55.6, so 56 halvings reach `BRACKET_WIDTH`. `MAX_ITERATIONS` is 200. The f32 wrappers widen to f64 and call the same solvers. The iteration cap and the probe are not C inputs.

`capi/tests/mutants_6_error_code.rs` checks every kind name and its trailing nul through the exports, bundle results at both dry-bulb bounds for SI and IP at f64 and f32 against the core bits, a zero vapour pressure as kind 1 code 513, and a null output as kind 5. Those checks do not kill this equivalent mutant. This API has no error-detail struct and no text-copy helper.

Validation: cargo-mutants 27.1.0, offline, on `capi/src/lib.rs` tested 26 mutants: 25 caught and 1 missed (the equivalent arm above). There were no timeouts. The new tests passed in 0.00 seconds. `tools/gate.sh` exited 0 and its last line was `GATE GREEN`.
