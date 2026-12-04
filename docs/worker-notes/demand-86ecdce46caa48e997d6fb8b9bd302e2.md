Continue the retained SVERIF implementation and preserve its acceptance criteria.
Read PLAN.md, STATUS.md and the verification documents before changing tests.
Resolve the reported lint exception in tests/sverif.rs without changing protected implementation paths.
Run focused SVERIF tests and the gate with run-local temporary and cache directories.
Removed the exception provisionally: lint count passes, but compilation confirms the private shared replay helper is unused; checking the authorized lint policy before finalizing. Gate prerequisites are available here.
