I will inspect the C error-code mapping and the repository validation rules.
I will add a regression test for the surviving NoConvergence match-arm mutation.
I will document whether the mutation is killed or equivalent, then run focused tests and the gate.
Only authorized test, mutation-documentation, and worker-note paths will be changed.
The initial mutation command needed target/ created; the full 26-mutant sweep is now running. Earlier rows identify the sole survivor as unreachable; I am checking the current bisection termination proof before classifying it.
Verified the sole NoConvergence producer and both production bisection callers: the 200-iteration cap is unreachable on their bounded temperature brackets. Added SI/IP endpoint and near-zero solver comparisons and the equivalence report; focused tests are compiling. The gate stops at the missing aarch64 Rust target prerequisite.
The first sweep reports the expected NoConvergence arm as MISSED so far. Focused and workspace builds are still running; the report explains why this mutation cannot be distinguished through the current C exports.
Both new solver tests passed in 0.00 seconds. Corrected the rustfmt line wrap; workspace tests and Clippy remain in progress alongside the first mutation sweep.
First sweep completed: 26 tested, 25 caught, 1 equivalent missed, no timeouts reported. Started the required second sweep with the finished tests; formatting passes and workspace compilation has completed.
- 2026-12-05T17:52:33Z launcher: no commit for 60 s; 306 s elapsed. Files changed so far: capi/tests/mutants_15_error_code.rs, docs/mutants/capi-15-error-code.md, docs/worker-notes/demand-17565f0b8f5b49c8b1ac1ff1bea998a3.md.
Validation is still running: workspace tests continue without failures; waiting for Clippy and the second mutation sweep to finish before finalizing the validation record.
Validation is still running: workspace tests continue without failures; waiting for Clippy and the second mutation sweep to finish before finalizing the validation record.
Finished: both mutation sweeps tested 26 mutants, caught 25, and missed only the documented equivalent arm, with no timeouts. Offline workspace tests, workspace Clippy with warnings denied, and formatting passed; both new tests took 0.00 seconds. The final gate retry also stops at the missing aarch64-unknown-linux-gnu target. No production code or generated files were changed.
