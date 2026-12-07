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
