Repair the reported import-format and chained-assignment findings in java/tools/central.py.
Read PLAN.md, STATUS.md, and repository instructions before editing implementation.
Keep the existing task plan and packaging behavior; run focused lint and the offline project gate.
Sorted imports and chained POM parsing with version lookup; ruff, refurb, and the existing offline Central Node test pass. The complete project gate is running.
The gate passed prerequisite, documentation, Rust formatting/clippy, and lint-standard checks and is now running C lint; no further implementation changes are needed.
The gate continues through Rust suites. An extra run of the broader baseline Ruff configuration reports existing security/path/line-length findings outside the requested two findings; keeping this repair limited to the requested import and assignment fixes.
Full offline gate is still running; the focused offline Central test and requested lint checks remain green. Waiting for the gate before handing back the repair.
The gate has progressed to the aarch64 SIMD checks with no failing test reported; continuing to wait for the remaining release and language checks.
The gate reached native C API fixture replay after host/ARM verification. Requested fixes remain the only implementation changes.
First full gate stopped at Go staticcheck because its default cache is outside the writable sandbox. Rerunning the unchanged gate with XDG_CACHE_HOME under /tmp to resolve the environment restriction.
The gate rerun is in progress using a temporary XDG cache; no repository configuration was changed for the cache workaround.
Gate rerun continues through the Rust suites without a new failure; waiting for completion before final validation evidence.
The repeated gate remains active in numerical verification; no additional source changes or failures.
The gate progressed beyond numerical verification into later package checks; temporary-cache rerun remains in progress.
Go checks passed with the temporary cache. The complete gate is now checking later language bindings; no new code edits.
Python binding checks passed (252 tests); the gate reached site-example validation before the remaining packaging checks.
Still waiting for the gate's site-example execution; no failure reported and focused lint/test checks are complete.
Perl tests passed (251 tests) and gate reached Ada verification; retaining the narrow requested repair.
Ada verification completed and MATLAB/Octave package tests are running successfully so far; waiting for Java jar checks and the final gate status.
MATLAB/Octave checks completed and the gate reached XLL validation immediately before Java; no additional edits needed.
Completed: requested import sorting and chained POM lookup pass ruff I and refurb. Full offline gate with XDG_CACHE_HOME=/tmp/psychro-java-2-cache exited 0 and ended GATE GREEN; jar replay, loader checks, POM metadata checks, and Central preflight passed. No publishing or git writes performed.
