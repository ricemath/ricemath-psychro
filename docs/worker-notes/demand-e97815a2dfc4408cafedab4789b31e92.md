# Worker notes: PSYCHRO-REFACTORY-7-PSYCHRO

Plan: run tsc with tools/lint/tsconfig.lint.json on wasm/js/psychro.js, add JSDoc types for the
35 findings (TS7006, TS2591, TS7053, TS2769, TS4119), keep arithmetic unchanged, then lower the
count for psychro.js in tools/lint/baseline.txt and run tools/gate.sh.

- start: reading AGENTS.md, the lint config and psychro.js.
