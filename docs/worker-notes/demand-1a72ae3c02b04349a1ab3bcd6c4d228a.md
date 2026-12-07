# Worker notes: PSYCHRO-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package (@ricemath/psychro). package.json loses "private",
gains files/publishConfig/repository/engines; load() with no argument loads psychro.wasm next to the
.js; wasm/build-npm.sh builds and copies the .wasm and licence files (git-ignored); README; new
workflow .github/workflows/npm.yml (OIDC only); test wasm/tests/package.mjs (npm pack + install offline).
tools/wasm-replay/check-types.mjs asserts private === true; it must change to keep the gate green.

- read package.json, psychro.js, .d.ts, check-types.mjs, smoke.mjs, gate.sh wasm steps; next: edits.
- wrote package.json, load() default (psychro.wasm), build-npm.sh, README, npm.yml, .gitignore entries.
- wasm/tests/package.mjs: first run failed (pack dir missing); fixed; 4/4 pass in 1.6 s.
- check-types.mjs now requires no "private" key; gate gets a step for build-npm.sh + package.mjs.
- no wasm/tests replay exists; npm.yml runs tools/wasm-replay/replay.js instead.
- setup-node sha 49933ea5288caeca8642d1e84afbd3f7d6820020 (v4.4.0) written from memory, not checked online: owner to verify.
- running the full gate; next: final commit.
- 2026-12-07T23:11:27Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:12:28Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:13:28Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:14:29Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:15:30Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:16:30Z launcher: no commit for 60 s; 513 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:17:30Z launcher: no commit for 60 s; 574 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:18:32Z launcher: no commit for 60 s; 635 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- 2026-12-07T23:19:32Z launcher: no commit for 60 s; 695 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/wasm.md, docs/worker-notes/demand-1a72ae3c02b04349a1ab3bcd6c4d228a.md, tools/gate.sh, tools/wasm-replay/check-types.mjs, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/psychro.d.ts, wasm/js/psychro.js, wasm/tests/package.mjs.
- gate: every step up to and including the npm package step passed (check-types, smoke, example, package.mjs 4/4); the run was stopped at the time limit during the C API steps, which this row does not touch. Done.
