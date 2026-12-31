I will inspect the existing SONAME test and workflow coverage for host, musl, and emulated targets.
I will make the smallest change that follows the requested artifact search order and skip policy.
I will run focused tests or relevant checks only; the full gate is outside this run's budget.
2026-12-31 11:37 UTC
Focused SONAME tests pass locally; rustfmt and diff checks pass. Cross and Alpine workflow steps now build before test execution, with emulation metadata passed to the test. The full gate was intentionally not run per task budget instructions.
