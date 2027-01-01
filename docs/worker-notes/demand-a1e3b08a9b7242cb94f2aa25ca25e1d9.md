Continue the retained endpoint implementation and resolve the reported IP solver regressions.
Read repository guidance and the F7/D3.4 evidence before changing code.
Reproduce the named failing tests first, preserve rounded inclusive endpoint limits, and run focused checks.
The factory will run the whole gate; this session will not run it.
Endpoint constants and independent replay are already implemented; retained review failures involve saturation humidity-ratio round trips in the IP solvers. Reproducing both C regression tests and inspecting the shared conversion formulas before choosing a fix.
