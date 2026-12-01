I will document the existing public Rust API and package metadata from repository sources.
I will keep the planned task unchanged and limit edits to its documentation, metadata, examples, and this required work record.
I will copy each README Rust example into a public-API integration test.
I will run the focused examples and tools/gate.sh, recording any failures and their resolution.
- 2026-12-01T15:29:51Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-a20ce86e25ad4163a4fe04c5a83cf0a4.md.
The report is validation-report.json at the repository root; its totals are 10,404 passing rows over 45 scalar functions. Public modules also expose batch functions, which the index will cover. Guide pages are future-row links and will be labelled accordingly.
Wrote the eight README sections, a generated inventory of 45 scalar names plus seven batch functions, and three matching integration examples. Package and repository metadata pass TOML parsing, length/count limits, and topic syntax checks. Focused Rust tests and clippy are compiling offline.
All three executable examples pass. Focused clippy rejected an unnecessary lint expectation because panic assertions in tests do not trigger that lint; removed the expectation. The full project gate is running.
Workspace clippy now passes after removing the unused expectation. Verified exact README/test-body parity, eight ordered sections, and that only the seven future guide links are unresolved. Full gate continues; its lint baseline reports pre-existing Go libm exceptions, outside this documentation task.
Full gate passed formatting and workspace clippy but stopped at existing clang-tidy errors in capi/examples/example.c and capi/tests/{replay,smoke,threads}.c (braces, declarations, casts, and other C lint findings). Those files are outside the task. Running the Rust workspace and generated-documentation checks separately; no gate checks or controls are changed.
