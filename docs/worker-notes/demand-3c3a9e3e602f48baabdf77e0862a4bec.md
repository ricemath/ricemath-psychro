Task: document public functions 31–43 in src/ip32.rs only, preserving summaries and behavior.
Read PLAN.md and STATUS.md first; inspect implementation and specs for units, domains, and errors.
Add short Usage, Errors, runnable Examples, and linked See also sections.
Verify doctests, rustdoc links, and tools/gate.sh; do not retain generated STATUS.md changes.
Confirmed the 13 target functions and checked shared implementation errors, precision contract, and spec domains; drafting only their rustdoc.
- 2026-12-01T18:26:37Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-3c3a9e3e602f48baabdf77e0862a4bec.md.
Added all 13 documentation blocks and runnable f32 examples; verified executable source is unchanged. Focused doctests are compiling.
Twelve doctests passed; deficit reference comparison exposed sensitivity to rounded f32 inputs. Updated that example to assert the documented exact rounding contract on identical widened inputs.
All 13 focused doctests pass; cargo doc with warnings denied passes. Running the full project gate and reviewing documentation scope.
Full gate stopped at pre-existing clang-tidy errors in unchanged capi examples/tests (braces, declarations, casts); no out-of-scope fixes made. Running workspace Rust tests separately.
Documentation structure check passed for all 13 functions; summaries and executable code preserved. Workspace test binaries are compiling; gate remains blocked by unchanged C lint failures.
Finished: all workspace Rust tests and all 108 doctests pass, including the 13 new ip32 examples; rustdoc warnings denied and formatting pass. Full gate failed only at unchanged C clang-tidy errors; no generated STATUS.md changes retained.
