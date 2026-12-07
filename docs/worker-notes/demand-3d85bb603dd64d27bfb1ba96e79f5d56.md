# demand-3d85bb60 worker notes
Task: replace implementer note "may use any method" in 10 specs + specgen.py with user text (method, tolerance, no_convergence, near-0 degC branch) read from src/; CHANGELOG 10,300 -> 10,404.
Plan: read src/si.rs solvers, edit specgen.py, regenerate or sed specs, run gate.
