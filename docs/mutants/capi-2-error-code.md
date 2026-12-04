Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete `ErrorKind::NoConvergence` match arm | The only core producer of `NoConvergence` is `src/system.rs::bisect`, whose two production callers use 200 iterations on bounded temperature intervals that reach its width or floating-point adjacency stop before exhausting that cap. |

This is equivalence for the current exported API. `Error::new` is private to
`ricemath-psychro`, so neither an exported caller nor a C API unit test can
construct an arbitrary error with that kind through the supported core API.
The small-cap core unit test exercises exhaustion but cannot supply its error
to the C API crate. Removing this arm would map such a hypothetical error to
kind 4 rather than kind 3; that difference is unreachable here.

Both production bisections are in `src/system.rs`: `dew_point_from_pw` uses
`[t_min, t_max]`, and `t_wet_bulb_from_hum_ratio` uses
`[dew, t_dry_bulb]` after validating the dry bulb and computing the dew point.
The SI bounds are -100 to 200 and the IP bounds are -148 to 392. Each successful
probe halves the interval; a failed probe returns its own error immediately.
The width threshold is `1.0e-14`, and midpoint adjacency is also a successful
stop. Even the wider initial interval needs fewer than 60 exact halvings to
reach that threshold; rounding can trigger adjacency first. There is no
caller-controlled iteration limit or callback in the exported API.

`capi/tests/mutants_2_error_code.rs` compares exported solver calls at the
supported temperature endpoints with the core result, including exact return
codes, kind names and output bits. These boundary checks support the public
contract; they do not claim to kill the equivalent mutation. The preceding
row's tests already cover kind 3's exported decoder and static name.

Validation: cargo-mutants 27.1.0 ran the requested offline command twice.
Both sweeps tested 26 mutants: 25 caught, the one equivalent mutation above
missed, and no timeouts or build failures. The second sweep included the new
boundary tests. Both new tests passed in 0.00 seconds in the focused run.

Follow-up validation with cargo-mutants 27.1.0 reproduced those results in
both requested sweeps (53 and 67 seconds): 25 caught, the same equivalent
mutation missed, and no timeouts. The merged tests needed no further changes.
