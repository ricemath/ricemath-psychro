I will port the IP32 public API into the existing Ada generic design.
I will first inspect the plan, existing Ada IP implementation, and Rust IP32 tests.
I will add fixture replay and behavior tests before the implementation.
I will keep edits in Ada except for this required progress record and run the project gate.
Inspected the existing 28-function Ada IP package; IP32 needs the remaining solvers and bundles as prerequisites. Tests will cover the full inventory and final rounding.
Added the full IP32 replay test before implementation. The build now exercises the missing IP32 package and will stay red until the port is present.
