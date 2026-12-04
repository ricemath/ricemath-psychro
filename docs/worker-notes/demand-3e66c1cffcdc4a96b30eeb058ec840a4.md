I will inspect the C API error-code mapping and its existing validation.
I will add a regression test for the surviving NoConvergence match-arm mutation.
I will record mutation evidence and run the focused tests and project gate.
Production code, fixtures, and dependencies will remain unchanged.
The mutation tool is installed; the first sweep is running after creating its missing output parent. Prior rows classify this arm as equivalent; I am checking solver bounds and adding complementary f32 coverage.
The first sweep reports the same NoConvergence survivor. f32 saturation endpoint rounding can yield core OutOfRange, so the new tests now compare both success and error outcomes and preserved output bits. Gate prerequisites lack the Cortex-M target.
Both new tests pass in 0.00 seconds. The initial sweep caught 25 mutants and missed only the documented equivalent; the final sweep and workspace tests are running. Full tools/gate.sh stops at the missing thumbv7em-none-eabihf target.
C API Clippy and formatting pass with no production edits. The final mutation baseline passed; workspace compilation is still running. The report explicitly distinguishes equivalent-arm reasoning from boundary regression coverage.
The final sweep again reports the documented NoConvergence match arm as MISSED; no other survivor has appeared. Waiting for its final counts and the workspace test result before closing validation.
