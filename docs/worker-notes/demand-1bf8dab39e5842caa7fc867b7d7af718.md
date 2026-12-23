Added python/pyrmathpsychro/_array.py: call_array and call32_array (NumPy imported lazily, one call_batch call, no arithmetic).
Added the numpy extra in python/pyproject.toml, tests in python/tests/test_array.py, README section and CHANGELOG line.
The DataFrame example uses a `py` fence (pandas is not installed in the gate, so test_readme does not run it).
Not done: the focused tests and tools/gate.sh did not run (the sandbox refused the pytest command with env vars). docs/pages/functions.md and docs/python.md are not updated.
