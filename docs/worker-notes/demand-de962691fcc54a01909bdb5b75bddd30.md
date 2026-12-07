Recheck the SVERIF findings against the merged fixes and current checkout.
Read the plan, status and verification contract before changing verification documents.
Run the focused verification tests and independent generator checks; record observable evidence.
Keep production paths unchanged, update follow-ups to match remaining findings, then run the project gate.
The existing report mixes historical findings with merged-fix evidence; focused SVERIF tests are building. I am checking current oracle/tool availability and will replace stale table entries with current results.
Focused SVERIF: 14 passed in 4.00 s; binding execution was conditional and is not counted yet. All Rust targets are present and the full gate has started. Added a read-only oracle digit replay; changed the known missing-neighbor allowance into an explicit F1 ignored regression.
Rewrote the report into one row per original statement, separating F1 remaining gaps from closed F2 bounded-solver, F3 precision and F4 prose findings. The isolated oracle environment lacks PyYAML, so replay now avoids importing spec-generation dependencies it does not use.
All 1,464 recorded O outputs reproduced with both mpmath 1.4.1 and 1.3.0. Drafted three R2 follow-ups grouped by core coverage, upstream/bindings and documentation; no production or generated reference paths changed.
Explicit include-ignored SVERIF run reproduced F1: 68 groups versus required zero; other 13 tests passed. f32 contract suite passed all five tests. Strict Ruff found exception-message style issues in the new read-only replay; corrected them and Ruff check/format pass.
Final focused SVERIF run: 13 passed, one explicitly ignored F1 regression, 5.19 s total. The full gate has passed workspace/default/no_std suites and is building the embedded targets; remaining binding and architecture results will replace stale SKIPPED entries.
The default and no_std suites plus Cortex builds pass. Rechecking historical checklist scope and the now-installed coverage tool while the gate proceeds through SIMD; the report will keep exhaustive documentation/edge gaps explicit.
