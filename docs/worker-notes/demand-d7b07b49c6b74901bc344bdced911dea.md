I will inspect the C API error-code mapping and the repository validation rules.
I will add a focused regression test for the surviving NoConvergence match-arm mutation.
I will document the mutation outcome, verify the test detects the mutation, and run the project gate.
Only the authorized test/documentation paths and this required progress note will change.
Confirmed cargo-mutants 27.1.0 is available; started the requested 26-mutant sweep after creating its missing target parent. The prior row already identified the sole survivor as equivalent; checking the bounded solver call sites independently before documenting it.
Added the equivalence table and SI/IP exported solver boundary checks. The first mutation sweep reports the expected NoConvergence survivor; focused tests and the project gate are now running.
