Repair the reported import-format and chained-assignment findings in java/tools/central.py.
Read PLAN.md, STATUS.md, and repository instructions before editing implementation.
Keep the existing task plan and packaging behavior; run focused lint and the offline project gate.
Sorted imports and chained POM parsing with version lookup; ruff, refurb, and the existing offline Central Node test pass. The complete project gate is running.
The gate passed prerequisite, documentation, Rust formatting/clippy, and lint-standard checks and is now running C lint; no further implementation changes are needed.
