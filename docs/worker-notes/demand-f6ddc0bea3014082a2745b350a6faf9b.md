I will inspect the current refactory changes and the reported unused test helper.
I will reduce duplicate helpers using the existing test command runner where appropriate.
I will preserve test behavior, fixture data, arithmetic, and public signatures.
I will run focused lint/tests and the project gate, recording any environment limits.
The base already has 12 functions and no target-file baseline entries; explicit step registration clears the reported helper without adding functions. Ruff and lint standard pass; standalone Vulture reveals four more dynamic registrations to make explicit.
All target modules now pass standalone Vulture and Ruff with 12 functions unchanged. BDD execution is blocked by missing pytest_bdd; Rust contracts and the full gate are running without new dependencies.
Focused Rust API, determinism, default/no_std errors, both-precision fixture replay, and embedded gate-isolation tests all pass. Registration-only changes preserve the command arguments and assertions; the gate continues through workspace tests.
