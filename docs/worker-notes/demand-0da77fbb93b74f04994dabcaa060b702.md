Implement the exact-number lexical checker and its in-memory regression cases first.
Derive the initial scope from tracked handwritten Rust sources without editing library code.
Add the isolated gate step and document the rule and excluded literal counts.
Run focused self-tests, scope validation, and the required Ruff check; the factory runs the full gate.
The initial regression failed before implementation; the implemented self-test now passes. Checking tuple/range token boundaries and comparing source refusal counts before fixing the initial scope.
The complete source scan matches the expected 12 passing files and nine exclusions totaling 152 literals; src/si.rs is the ninth exclusion. Added scope, gate step, two AGENTS lines and arithmetic/marks documentation; focused checks pass so far.
