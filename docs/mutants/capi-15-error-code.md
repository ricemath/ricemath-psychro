Mutants not caught before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The only producer of this error is `src/system.rs::bisect`, whose two production callers use 200 iterations on finite temperature brackets of width at most 540, and terminate by bracket width or adjacent floating-point endpoints before exhausting that cap. |

This is equivalence for the current exported C API. The deleted arm would
map a hypothetical solver-cap error to kind 4 instead of kind 3, but no C
caller can cause that error. `Error::new` is private to the core crate, so
a C API unit test cannot construct it through a supported constructor.

The relevant code facts in `src/system.rs` are:

- `BRACKET_WIDTH = 1e-14` and `MAX_ITERATIONS = 200`.
- SI temperature limits are -100 to 200; IP limits are -148 to 392.
- `System::dew_point_from_pw` passes the full temperature range to `bisect`.
- `System::t_wet_bulb_from_hum_ratio` passes the computed dew point and
  validated dry bulb, so its bracket is contained in that temperature range.
- Each iteration either returns, propagates a probe error, or replaces an
  endpoint by the midpoint. A bracket of width 540 needs about 56 halvings
  to reach the width threshold; floating-point adjacency also returns success.
- f32 wrappers widen inputs and use these same f64 solvers. No C export
  exposes the iteration cap or a solver callback.

`capi/tests/mutants_15_error_code.rs` checks both solvers through their SI
and IP exports, comparing exact success codes and output bits to the core
for domain endpoints and temperatures near zero. These tests support the
reachability analysis; they do not claim to kill the equivalent mutant.
Existing C API tests already cover exact kind decoding and kind-name strings.

Validation: both offline cargo-mutants 27.1.0 sweeps tested 26 mutants,
caught 25, and missed only the equivalent arm above; neither reported a
timeout. Both new tests passed in 0.00 seconds. Offline workspace tests,
workspace Clippy with warnings denied, and `cargo fmt --all --check` passed.
Both gate attempts stopped at the prerequisite check because the Rust target
`aarch64-unknown-linux-gnu` is not installed; the full gate remains unverified.
