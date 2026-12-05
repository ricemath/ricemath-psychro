Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The only producer of `NoConvergence` is `src/system.rs::bisect`, whose two callers use 200 iterations on finite temperature brackets at most 540 degrees wide, so the width or adjacent-float exit occurs before exhaustion and the C API never packs this kind. |

Equivalence applies to the current exported API, not to a hypothetical core error.
Deleting the arm would encode a supplied `NoConvergence` as kind 4; however,
`Error::new` is private to the core crate and no exported call accepts an error
or a caller-selected iteration limit.

The dew-point bracket is `[t_min, t_max]`: SI is [-100, 200] and IP is
[-148, 392]. The wet-bulb bracket is `[dew, t_dry_bulb]`, after temperature
validation and clipping the dew point to the dry bulb. Both use
`MAX_ITERATIONS = 200` and `BRACKET_WIDTH = 1e-14`. Even the largest bracket
in exact arithmetic falls below that width after 56 halvings; floating-point
adjacency also exits successfully. A predicate error exits immediately rather
than exhausting the loop; the wet-bulb probe has no path that constructs
`NoConvergence`.
The f32 entry points delegate to these same f64 computations.

In `capi/tests/mutants_13_error_code.rs`,
`si_solver_brackets_match_core` and `ip_solver_brackets_match_core` compare C
output bits to the core at the saturation-pressure endpoints, adjacent pressures
around the triple point, and humidity endpoints at the upper dry-bulb bound.
`all_kinds_decode_exactly_with_input_bits` checks the exported low-byte decoder
and exact static names, including the final NUL, for every documented kind and
an unknown kind. This API has no copied-text buffer or error-detail structure.

Validation: both offline cargo-mutants 27.1.0 runs tested 26 mutants, caught 25,
and missed only the equivalent arm above, with no timeouts (exit 2 for the miss).
All three new tests passed in 0.00 seconds; workspace tests also passed.
The full `tools/gate.sh` run exited 0 with final line `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/gate"` and
`GOLANGCI_LINT_CACHE="$PWD/target/gate/golangci-cache"` for writable lint caches.
