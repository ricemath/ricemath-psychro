I will inspect the plan, status, API inventory, and applicable repository rules.
I will add f32 SI and IP wrappers that widen inputs and round successful results once.
I will preserve f64 behavior, reuse its errors, and document the S13 decision.
I will add focused API/rounding/domain checks and run the declared project gate.
Inspection found 43 functions per unit system (45 unique names), no ADR or existing BDD steps; chose si32/ip32 to avoid primitive-type shadowing. pytest-bdd is absent; Rust contract tests will cover all wrappers.
- 2026-11-29T08:25:23Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .codegraph/.gitignore, PLAN.md, docs/spec-format.md, docs/worker-notes/demand-4e745fceaf354c549c2120fb7468fdcf.md, src/ip32.rs, src/lib.rs, src/si32.rs, src/single_precision.rs.
Added both f32 modules and MoistAir32, preserving the f64 implementation. Documented final rounding, overflow/underflow, unchanged errors, and S13; now adding inventory, fixture replay, and boundary tests.
Added pytest-bdd scenarios and Rust contracts covering all 86 unit/function pairs, fixture-input rounding, nonfinite errors, neighboring domain boundaries, and overflow/underflow. Focused Rust tests are compiling; offline BDD installation hit a read-only cache.
First focused run passed inventory and domain checks; corrected the test counterexample from 77 to 1.5 after verifying the actual f32 bit patterns, and removed an unused import. pytest-bdd is not in the offline cache, so its scenarios cannot run here; added a gate-run Rust documentation contract too.
All four focused Rust contracts now pass in about one second total, including the 1.5-degree IP rounding counterexample and documentation checks. The full gate has passed formatting and warnings-as-errors clippy and is running workspace tests.
