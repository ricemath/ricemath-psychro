This repair resolves the remaining C thread-test merge conflict while preserving both branches’ intent.
I will inspect project requirements and the affected C tests, then fix the reported lint failures.
I will run focused C checks and the declared project gate, without changing fixtures or the task plan.
Git metadata remains untouched; the launcher will record the resolved working tree.
Resolved the sole thread-test conflict with nested aggregate zero initialization; both sides initialize every job identically. Existing braces, declarations, integer parsing, and bit comparisons remain intact. Next: focused C lint and runtime checks.
