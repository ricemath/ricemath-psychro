I will inspect the C error-code mapping and the repository validation rules.
I will add a regression test for the surviving NoConvergence match-arm mutation.
I will document whether the mutation is killed or equivalent, then run focused tests and the gate.
Only authorized test, mutation-documentation, and worker-note paths will be changed.
The initial mutation command needed target/ created; the full 26-mutant sweep is now running. Earlier rows identify the sole survivor as unreachable; I am checking the current bisection termination proof before classifying it.
