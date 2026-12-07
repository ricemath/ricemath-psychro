# Worker notes: PSYCHRO-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB

Plan: make wasm/js an installable npm package (@ricemath/psychro). package.json loses "private",
gains files/publishConfig/repository/engines; load() with no argument loads psychro.wasm next to the
.js; wasm/build-npm.sh builds and copies the .wasm and licence files (git-ignored); README; new
workflow .github/workflows/npm.yml (OIDC only); test wasm/tests/package.mjs (npm pack + install offline).
tools/wasm-replay/check-types.mjs asserts private === true; it must change to keep the gate green.

- read package.json, psychro.js, .d.ts, check-types.mjs, smoke.mjs, gate.sh wasm steps; next: edits.
