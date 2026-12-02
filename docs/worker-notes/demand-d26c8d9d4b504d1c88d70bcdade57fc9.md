Read repository guidance and the existing pyo3 implementation.
Fix reported static typing issues and reduce changed code to the 400-line budget.
Preserve the public binding API and validate focused tests, then tools/gate.sh.
Fixed AST type narrowing and optional lint-table handling; removed duplicate assertion helpers and checked stub exports with Vulture.
Static checks pass; simplified the binding dispatch to share f64/f32 logic and removed the unrequested metadata constructor to meet the line budget. Focused build/tests are running.
