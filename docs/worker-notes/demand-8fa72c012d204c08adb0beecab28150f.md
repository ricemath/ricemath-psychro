I will inspect the C API error-code mapping and its existing validation.
I will add a focused test for the reported NoConvergence match-arm mutant, or document a checkable equivalence.
I will keep production code unchanged and run the focused tests, mutation validation if available, and the project gate.
The first mutation command needed target/ created; the retry is running. Existing f64 tests and an earlier equivalence analysis cover this same survivor; I am verifying its bounded solver reachability and adding f32 endpoint checks.
Verified both bounded production bisection callers and the private core error constructor. Added the equivalence report and SI/IP f32 boundary tests; the initial mutation sweep reports the expected NoConvergence survivor. Focused tests and the gate are running.
