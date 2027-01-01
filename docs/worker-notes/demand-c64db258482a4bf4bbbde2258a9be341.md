Read verification scope and existing oracle design before editing.
Add independently computed boundary and round-trip cells without changing implementation.
Compare every generated cell in Rust; record disagreements as named ignored tests.
Run focused tests and affected gate checks; whole gate belongs to factory.
Read six missing requirements and existing matrix collector; CodeGraph index is empty, using direct repository reads.
Added format limits, saturation-pressure, inverse-gap, denominator, power-root and projection probes; now generating independent results.
Generator initially encountered non-psychrometric fixture rows; restricted fixture inventory to the 45 oracle functions. Added six focused disagreement tests before classification.
Focused core tests started through mw-test while oracle generation runs; checking lint and generator runtime next.
First real core run: gap and projection families pass; format, saturation, guards and power roots expose disagreements. Bundle fields are packed on one TSV line and expanded for every Rust comparison to respect the added-line limit.
Regenerated packed bundle cells; real round trips now execute both public calls. Added per-argument format-limit coverage and per-width boundary-family coverage.
Recorded 86 format, 65 saturation, 23 guard and 5 power disagreements from failing tests. Corrected derived f32 thresholds to use already-rounded caller temperatures and added capped inverse-gap cells before final regeneration.
Aligned signed-input vectors keep every scalar check while keeping additions below 3000 lines. Added public f64 saturation-equality checks; running clippy and final generated-data tests next.
Final table contains 11956 physical rows with all vector and bundle fields expanded by readers. Followup records the four failing regression tests; checking oracle reproduction, Rust tests and affected lint gates.
Oracle reproduction still runs; focused lint checks pass. Strengthened coverage to require each denominator, RH-zero saturation neighbors, and every inverse-gap boundary/cap combination at both widths.
Complete sverif test file passed: 22 passed, 5 ignored, 0 filtered; 14.96 seconds. Final clippy passed after extracting coverage helper. Whole gate remains reserved for factory.
All final Rust and lint checks are green; waiting for independent reproduction of the full generated table. No report, implementation, tolerance or live service changed.
Finished: 11956 recorded oracle rows reproduced with mpmath 1.3.0; complete Rust file passed 22 tests with 5 documented ignores. Final coverage helper passed separately; clippy, rustfmt, ruff, lint-standard and diff checks passed. All six boundary families are written; factory must run the full gate.
