Review repository rules and the existing portable-math change before editing.
Fix the reported Python import, subprocess, and BDD discovery findings using existing test helpers.
Reduce new helper count to the review budget while preserving behavioral coverage.
Run focused validation and the declared project gate; record any environment limitations.
Reused the existing BDD registration pattern, context, replay, and precision/inventory assertions; reduced the portable module from nine functions to five and made subprocess failure checking explicit.
Ruff, Pyright, and Vulture pass for the repaired module; both determinism tests and all four fixture replay tests pass. Running BDD scenarios with the existing offline Python environment and the full repository gate next.
