I will inspect the plan, status, API inventory, and applicable repository rules.
I will add f32 SI and IP wrappers that widen inputs and round successful results once.
I will preserve f64 behavior, reuse its errors, and document the S13 decision.
I will add focused API/rounding/domain checks and run the declared project gate.
Inspection found 43 functions per unit system (45 unique names), no ADR or existing BDD steps; chose si32/ip32 to avoid primitive-type shadowing. pytest-bdd is absent; Rust contract tests will cover all wrappers.
