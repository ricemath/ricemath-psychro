I will resolve the author post-check findings in the Python uncertainty bindings.
First I will inspect the existing state result API and uncertainty tests, keeping public behavior intact.
Then I will remove genuine dead code, check the reported lint tools, and run the declared project gate.
The reported state members are public dataclass fields, so I retained them and added direct checks of all eight fields against the mapping API, including shared-source cancellation. Removed the unused Buffer import; 43 focused uncertainty tests pass in 0.20 s. Refurb completes successfully without findings; Vulture no longer reports the requested symbols (one unrelated pre-existing test helper remains).
Ruff lint and formatting pass. Vulture is clean for the package plus the affected uncertainty test module, and Refurb exits zero for both reported files. The full project gate is running; I am also checking the complete Python suite.
The complete Python suite passes: 295 tests in 12.31 s. No runtime API changes were needed; the added state-field checks retain nominal bits, standard deviations, and shared-source identities. Awaiting the full gate.
Full gate remains active; focused tests and lint checks are green. Waiting for the required cross-language validation before handing in.
