# demand-3d85bb60 worker notes
Task: replace implementer note (the old "any method" note for implementers) in 10 specs + specgen.py with user text (method, tolerance, no_convergence, near-0 degC branch) read from src/; CHANGELOG 10,300 -> 10,404.
Plan: read src/si.rs solvers, edit specgen.py, regenerate or sed specs, run gate.
- Edited specgen.py solver texts (bisection, solver_tolerance, no_convergence after 200 halvings, ice below 0.01 degC / wet-bulb ice coefficients below 0 degC), rewrote 10 specs with same yaml dump, CHANGELOG 10,404. Next: gate.
- Focused tests pass; gate failed on rustfmt of tests/release_text.rs, ran cargo fmt, rerunning gate.
