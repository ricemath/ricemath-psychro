Document public functions 31–43 in src/ip.rs, preserving summaries and behavior.
Read the plan, status, implementation, and specs to ground units, errors, and examples.
Add concise Usage, Errors, Examples, and See also sections with runnable doctests.
Validate doctests, rustdoc links, and tools/gate.sh; keep generated STATUS.md out of changes.

Checked target implementation paths and specs; refining enforced limits and solver edge cases before editing.
- 2026-12-01T18:20:49Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-6a1096dffec54d0eb5ed9b6bc82a3049.md.

Added all 13 documentation sections and direct function imports; examples check inverse relations and saturation using spec tolerances.

All 43 IP doctests passed; formatting passed. Running the declared gate and checking documentation-only scope.

Review found no implementation changes; initial git-show scope check received truncated content, switching to direct blob verification. Gate remains running.

Full gate blocked by existing clang-tidy errors in unchanged capi examples/tests. Running workspace tests and strict rustdoc directly; C fixes are outside this docs-only task.

Documentation structure and whitespace checks passed for all 13 functions. Workspace tests are compiling; strict rustdoc is queued on Cargo’s build lock.

Strict workspace rustdoc passed with warnings denied, including intra-doc links. Workspace tests are now running and all results reported so far pass.

Finished: all workspace tests and all 95 doctests passed; strict workspace rustdoc, rustfmt, clippy, and whitespace checks passed. Full gate remains blocked only by existing clang-tidy errors in unchanged C sources; no out-of-scope fixes or generated STATUS.md changes made.
