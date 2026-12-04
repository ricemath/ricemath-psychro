I will write the independent release definitions of done from the permitted scope, specs, provenance, and public signatures.
I will avoid implementation bodies, existing tests, fixtures, and oracle implementation so they cannot shape the checklist.
I will identify unavailable upstream evidence and make every criterion observable for SVERIF-2.
I will validate the document structure and run the required gate with local temporary and cache directories.
The required worker notes are an explicit exception to the document-only file set.
Input review: scope and provenance read; signature filter accidentally included Go test declarations and inline return expressions. No test bodies or fixtures were read. I will disclose these limits and exclude them as criterion evidence.
- 2026-12-04T05:47:27Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: docs/sverif/dod.md, docs/worker-notes/demand-12ac7e9eddb642a1b3095edd44b7c1c7.md.
- 2026-12-04T05:48:58Z launcher: no commit for 60 s; 245 s elapsed. Files changed so far: docs/sverif/dod.md, docs/worker-notes/demand-12ac7e9eddb642a1b3095edd44b7c1c7.md.
Draft now maps all 45 spec functions to upstream and Go names. Next I will complete formula, edge, property, binding, documentation, and validation criteria before the gate.
- 2026-12-04T05:50:30Z launcher: no commit for 60 s; 336 s elapsed. Files changed so far: docs/sverif/dod.md, docs/worker-notes/demand-12ac7e9eddb642a1b3095edd44b7c1c7.md.
Completed D1-D7 draft with public dispatch, error mapping, numerical routes, boundaries, and properties. Next I will check statement coverage and freeze the document before running the gate.
Structural checks passed: 134 unique Given/When/Then criteria, 45 scope/upstream mappings, all seven classes, 146 lines. Corrected input citations and explicit guard coverage before freezing the checklist. Running the required gate next.
Gate is running after the checklist freeze; format, clippy and initial documentation checks passed. The diff against the original base contains only the definitions document and required worker notes.
Gate continues: Rust library/spec tests and 199 doctests passed; no_std checks are in progress. The definitions remain frozen and unchanged.
Gate passed Rust/no_std, documentation generation checks and wasm fixture replay (10404 rows). Binding checks continue; no checklist changes were made after the freeze.
C replay and thread checks passed; Go race tests passed. Gate is cross-building Go targets. No source/spec/fixture changes and no publication actions.
Go cross builds and all 210 ctypes tests passed. pyo3 lint passed and its release build is running. Frozen checklist remains unchanged.
Final: full required gate exited 0 with last line GATE GREEN, including 210 ctypes and 32 pyo3 tests. Frozen checklist checksum is unchanged; final path and whitespace checks passed. Only the definitions document and mandatory worker notes differ from the original base.
