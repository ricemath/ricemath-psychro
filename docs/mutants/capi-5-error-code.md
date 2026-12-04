Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete the `ErrorKind::NoConvergence` match arm | The only production constructor of this error kind is `src/system.rs::bisect`, whose two callers use 200 iterations on bounded temperature intervals that reach its width or midpoint-adjacency success condition before exhaustion. |

This equivalence applies to the current exported API. In `src/system.rs`,
`dew_point_from_pw` brackets the full supported temperature interval, and
`t_wet_bulb_from_hum_ratio` brackets the dew point and validated dry bulb.
The widest interval is -148 to 392; the SI interval is -100 to 200.
Each successful probe halves the bracket. The solver returns success when
its width is at most `1.0e-14` or the midpoint equals an endpoint, and returns
a probe error immediately. These bounded brackets stop well before the fixed
200-iteration limit. Neither callbacks nor iteration limits are C inputs.
The f32 wrappers widen inputs and call the same f64 solvers.

Deleting the arm would encode a hypothetical `NoConvergence` error as kind 4
instead of 3, but no supported C call can supply that error. `Error::new` in
`src/error.rs` is private to the core crate, so a C API unit test cannot
construct it through the supported API either. No production change or
unsafe fabrication of an error is needed to classify this mutant.

Existing `capi/tests/mutants_1_error_code.rs` checks exact codes, all kind
names (including kind 3), input masks, null pointers and output preservation.
Existing `capi/tests/mutants_2_error_code.rs` checks f64 solver boundaries.
The two tests in `capi/tests/mutants_5_error_code.rs` check SI/IP f32 solver
success at both dry-bulb bounds, exact codes, kind names and output bits
against the core. These checks support the reachability analysis; they do
not claim to kill the equivalent mutant. This API has no error-detail or
text-copy helper to test.

Validation: both requested offline cargo-mutants 27.1.0 sweeps tested 26
mutants: 25 caught, the single equivalent mutation above missed, and no
timeouts. The two new tests passed in 0.00 seconds in the focused run.

The workspace tests passed, and `tools/gate.sh` exited 0 with final line
`GATE GREEN`. The gate required writable cache locations:
`XDG_CACHE_HOME="$PWD/target/gate-cache"` and
`GOLANGCI_LINT_CACHE="$PWD/target/golangci-cache"`; its first run stopped at
Go staticcheck because the default cache directory was read-only.
