I will inspect the task baseline and generator ownership before making changes.
I will clear removable lint exceptions through their generators and preserve API signatures and numerical bits.
I will update baseline parts and the changelog, then run focused formatting, lint, and relevant tests.
The full gate is reserved for the factory by the session instructions.
Grouped private ABI helper outputs, renamed XLL include fragments to headers, and replaced the test's lossy integer casts with ExactNumber conversion; focused checks are next.
First clippy run rejected expect in the generated helper; I will use an invalid-result sentinel that makes the existing comparison fail, then rerun clippy and tests. The lint checker also needs inspection because it reports stale baseline rows despite the joined file being correct.
The XLL clang-tidy and cppcheck runs passed; 264 C number-form tests passed. Added a regression proving baseline removals do not hide remaining markers; checking a ruff baseline mismatch before the final lint run.
Ruff issues are corrected; clippy passed for the C API and regression target. Base comparison proves 19 to 4 exceptions with no higher counts, unchanged public generated signatures, and byte-identical renamed XLL fragments; finishing fixture replay and the cross-built harness.
All C API Rust tests and root fixture/f32/regression targets passed. Public-signature text comparison was obstructed by elisions in the git-show output, so unchanged headers and fixtures are checked with git diff against the specified base instead; the Windows harness compiled with strict warnings.
Wine completed the XLL harness: 172 UDFs, 15,755 checks, zero failures; fixture replay covered 10,758 rows with zero differences. The unchanged C headers and fixture tree passed git diff against the base; finishing checker self-tests and repository basics.
Final focused lint and formatting runs pass with four exceptions, all justified. Full gate remains deliberately unrun for the factory; no public header or fixture changes were made.
