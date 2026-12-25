Start: read AGENTS.md, expansion notes; port comfort/process fns to go, ada, wasm, excel in order.
Go first: go/comfort.go, go/process.go (System methods), tests replay tsv/jsonl. Rust read done for comfort.
go/comfort.go written
go/process.go done; writing go/comfort_process_test.go
Go code+tests pass (go test). committed. Next: Ada.
Ada SI pkg lacks enthalpy/wetbulb/dewpoint-from-rh: Ada offers comfort (minus humidex_from_rh) + IP processes only; document the rest
ada comfort pkg builds; writing ada process (IP only)
