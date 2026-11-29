I will inspect the plan, status, API inventory, and applicable repository rules.
I will add f32 SI and IP wrappers that widen inputs and round successful results once.
I will preserve f64 behavior, reuse its errors, and document the S13 decision.
I will add focused API/rounding/domain checks and run the declared project gate.
Inspection found 43 functions per unit system (45 unique names), no ADR or existing BDD steps; chose si32/ip32 to avoid primitive-type shadowing. pytest-bdd is absent; Rust contract tests will cover all wrappers.
- 2026-11-29T08:25:23Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: .codegraph/.gitignore, PLAN.md, docs/spec-format.md, docs/worker-notes/demand-4e745fceaf354c549c2120fb7468fdcf.md, src/ip32.rs, src/lib.rs, src/si32.rs, src/single_precision.rs.
