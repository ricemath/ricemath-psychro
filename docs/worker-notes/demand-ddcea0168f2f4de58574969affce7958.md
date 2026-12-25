Start: read AGENTS.md, expansion notes; port comfort/process fns to go, ada, wasm, excel in order.
Go first: go/comfort.go, go/process.go (System methods), tests replay tsv/jsonl. Rust read done for comfort.
go/comfort.go written
go/process.go done; writing go/comfort_process_test.go
Go code+tests pass (go test). committed. Next: Ada.
Ada SI pkg lacks enthalpy/wetbulb/dewpoint-from-rh: Ada offers comfort (minus humidex_from_rh) + IP processes only; document the rest
ada comfort pkg builds; writing ada process (IP only)
- 2026-12-25T04:09:38Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: ada/src/ricemath_psychro-comfort.adb, ada/src/ricemath_psychro-comfort.ads, ada/src/ricemath_psychro-process.adb, ada/src/ricemath_psychro-process.ads, ada/tests/comfort_process_tests.adb, ada/tests/comfort_process_tests.ads, ada/tests/test_main.adb, docs/worker-notes/demand-ddcea0168f2f4de58574969affce7958.md, go/comfort.go, go/comfort_process_test.go, go/process.go.
ada code+tests pass; checking gnatformat, then commit; then wasm
