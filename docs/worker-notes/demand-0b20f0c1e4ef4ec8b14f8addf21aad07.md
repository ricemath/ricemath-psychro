Read the repository plan and current endpoint implementation.
Reproduce the retained IP solver bracket failure with a focused test.
Correct endpoint consistency without changing tolerances, then run relevant gate steps.
The full gate is reserved for factory validation under the session instructions.
The retained C API test exercises wet-bulb inversion after saturation-to-humidity conversion; investigating rounding in that composite chain.
Rust regression fails before the fix: IP dew inversion rejects saturated humidity at 392 degF. Reordered pressure conversion in Rust, Go and Ada to multiply by the bounded fraction last; inverse limits remain unchanged.
The Go regression also failed before the fix. mw-test misroutes Rust selections to Python paths, so focused Cargo and Go tests are running directly.
Multiplying the bounded fraction last fixed C inversion but exceeded the unchanged unit-equivalence bound in fixture U/0045. Narrowed the fix to the exact algebraic half-pressure identity when humidity equals the molar-mass ratio; all other arithmetic is preserved.
Focused oracle, hardening and fixture suites pass (18, 9 and 5 tests); Go tests pass. Clippy requires bit equality for the exact constant identity; changed the comparison without adding an exception. Ada tests and independent oracle replay are running.
Final C API rerun passes all three retained regression tests. Rust clippy, Rust/Go/Ada formatting, exact-number checks and Go fixture replay pass; completing Ada rerun and remaining Rust regression checks.
Ada AUnit rerun passes 13 tests; Rust f32, mutation and determinism suites pass, including the existing committed fixture hash. Go vet passes; finishing no-default-feature and language lint checks before handoff.
No-default-feature endpoint/hardening tests pass (13); GNATcheck passes using the configured tool location; Go race regressions and golangci-lint pass. Full gate remains reserved for factory validation.
Handoff: exact half-pressure fix and Rust/Go/Ada regressions are complete; focused suites, formatters, clippy, GNATcheck and bibliography checks pass. No tolerance or fixture changed in this continuation; full gate must run in the factory.
