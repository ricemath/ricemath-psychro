Implement the exact-number lexical checker and its in-memory regression cases first.
Derive the initial scope from tracked handwritten Rust sources without editing library code.
Add the isolated gate step and document the rule and excluded literal counts.
Run focused self-tests, scope validation, and the required Ruff check; the factory runs the full gate.
The initial regression failed before implementation; the implemented self-test now passes. Checking tuple/range token boundaries and comparing source refusal counts before fixing the initial scope.
The complete source scan matches the expected 12 passing files and nine exclusions totaling 152 literals; src/si.rs is the ninth exclusion. Added scope, gate step, two AGENTS lines and arithmetic/marks documentation; focused checks pass so far.
- 2026-12-31T21:54:24Z launcher: no commit for 60 s; 268 s elapsed. Files changed so far: AGENTS.md, CHANGELOG.d/exact-numbers.md, docs/expansion/exact-numbers-rs.md, docs/worker-notes/demand-0da77fbb93b74f04994dabcaa060b702.md, tools/check_exact_numbers.py, tools/exact_scope.txt, tools/gate.d/15-exact-numbers.sh.
Verified CLI entry behavior by injecting scoped-source text in memory: rounded literal exits 1 at line 2, fraction exits 0; missing files are rejected. The isolated gate step passes. Reviewing the final diff and rerunning focused checks; no library, test or lint-setting files changed.
Complete: self-test, scope check, CLI injection/missing-file checks, Ruff lint/format, shell syntax and the isolated gate step pass. Final diff has only the six task files and this required notes file; the full gate and its GATE GREEN outcome remain for factory verification.
