# PSYCHRO-GO-5 worker notes
- Plan: go/humratio.go (4 functions), go/calltable_test.go (15 entries), go/replay_test.go (port of replay.js), trim route O check from go/system_test.go.
- Why: later Go parts only add call-table entries; checks must match Rust/wasm replay.
- Next: read replay.js, system.rs functions, Go package.
- Done: files written; direct `go test` needed approval, so verified with tools/gate.sh only (GATE GREEN).
- Fixed: 5 lint issues; 2 route U failures from exact untyped constants in siToIP (now float64 variables).
- Mutation SatVapPres * (1+1e-9): replay failed with 28 rows; undone. New files total 487 lines (net +391), limit text says 400.
- 2026-12-01T13:42:32Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/worker-notes/demand-4e986672b1be4fbba9c91a7c51aa2ee4.md, go/calltable_test.go, go/humratio.go, go/replay_test.go, go/system_test.go.
- 2026-12-01T13:43:32Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: docs/worker-notes/demand-4e986672b1be4fbba9c91a7c51aa2ee4.md, go/calltable_test.go, go/humratio.go, go/replay_test.go, go/system_test.go.
