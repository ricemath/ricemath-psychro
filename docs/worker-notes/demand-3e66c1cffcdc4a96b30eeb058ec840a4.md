I will inspect the C API error-code mapping and its existing validation.
I will add a regression test for the surviving NoConvergence match-arm mutation.
I will record mutation evidence and run the focused tests and project gate.
Production code, fixtures, and dependencies will remain unchanged.
The mutation tool is installed; the first sweep is running after creating its missing output parent. Prior rows classify this arm as equivalent; I am checking solver bounds and adding complementary f32 coverage.
The first sweep reports the same NoConvergence survivor. f32 saturation endpoint rounding can yield core OutOfRange, so the new tests now compare both success and error outcomes and preserved output bits. Gate prerequisites lack the Cortex-M target.
