Continue the retained endpoint implementation and resolve the reported IP solver regressions.
Read repository guidance and the F7/D3.4 evidence before changing code.
Reproduce the named failing tests first, preserve rounded inclusive endpoint limits, and run focused checks.
The factory will run the whole gate; this session will not run it.
Endpoint constants and independent replay are already implemented; retained review failures involve saturation humidity-ratio round trips in the IP solvers. Reproducing both C regression tests and inspecting the shared conversion formulas before choosing a fix.
The C brackets test passes; the C boundaries test and the new Rust fixed-pressure regression fail at the IP upper endpoint (2000 psi). Exact binary-input analysis confirms the rounded humidity ratio reconstructs pressure one ulp high. Preserve an exact match to the forward endpoint ratio in the dew-point chain; retain strict direct-pressure neighbor rejection and add humidity-neighbor checks.
Both retained C solver test files now pass. The broader oracle replay caught a humidity-floor collision in the first endpoint-match approach; excluding floored endpoint ratios preserves the pre-existing extreme-input errors. Re-running the oracle matrix plus exact endpoint and humidity-neighbor tests, then checking Go and Ada.
