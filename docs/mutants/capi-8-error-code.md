Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete the `ErrorKind::NoConvergence` match arm | The only producer is `src/system.rs::bisect`, whose two production callers use 200 iterations on finite temperature brackets at most 540 degrees wide, reaching the width or midpoint-adjacency success condition before exhaustion. |

This equivalence applies to the current exported API. A hypothetical
`NoConvergence` error would change from kind 3 to kind 4 if the arm were
deleted, but `Error::new` is private to the core crate. Neither the C API nor
its unit tests can construct such an error through a supported constructor.
No exported function accepts a solver callback or iteration limit.

`System::dew_point_from_pw` calls `bisect` on `[t_min, t_max]`.
`System::t_wet_bulb_from_hum_ratio` calls it on `[dew, t_dry_bulb]` after
validating the dry bulb and capping the dew point. The SI bounds are -100 to
200; the IP bounds are -148 to 392. Both pass `MAX_ITERATIONS` (200).
Each successful predicate probe halves the bracket; a predicate error returns
immediately. `BRACKET_WIDTH` is `1.0e-14`, so even the widest bracket needs
fewer than 60 exact halvings. Floating-point midpoint adjacency also returns
success. Thus the exhaustion error cannot reach `error_code`. The f32
wrappers widen inputs to the same f64 solvers and do not change that fact.
The core's small-iteration-cap unit test can produce this error internally,
but cannot supply it to the C wrapper.

Given the f32 temperatures immediately below, at, and above each unit system's
triple point, when the exported dew-point and wet-bulb solvers run, then they
return code 0, kind 0, the exact NUL-terminated name `ok`, and output bits
equal to the core results. Tests
`si_f32_solvers_converge_around_triple_point` and
`ip_f32_solvers_converge_around_triple_point` in
`capi/tests/mutants_8_error_code.rs` prove this observable behavior. They
support the reachability analysis; they do not kill the equivalent mutation.
The existing error-code tests cover all documented kind names, input packing,
null output pointers and invalid input errors. This API has no error-detail
structure or text-copy helper to test.

Validation: both requested offline cargo-mutants 27.1.0 sweeps tested 26
mutants, caught 25 and missed only the equivalent deletion above, with no
timeouts. The two new tests passed in 0.00 seconds in the focused run.
`cargo test --offline --workspace` passed as part of `tools/gate.sh`, which
exited 0 with final line `GATE GREEN`. The gate used writable cache directories
under `target/` through `XDG_CACHE_HOME` and `GOLANGCI_LINT_CACHE`.
