Plan: read AGENTS.md, Cargo.toml include, gate.sh, release-ci.yml; add package test step, ci changes, capi test, i8/u8 fix, changelog.
- 2026-12-26T17:14:09Z launcher: no commit for 75 s; 108 s elapsed. Files changed so far: docs/c-api.md, docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-bbdacc6530274f27aa62f31e3671d5ea.md, excel/tests/docs.test.ts.
- ran package test manually: compile fails f32_api, refactory_fixture_bits, sverif (mixed); next find runtime fails, split files, edit Cargo include
- 2026-12-26T17:15:45Z launcher: no commit for 60 s; 205 s elapsed. Files changed so far: docs/c-api.md, docs/excel-xll.md, docs/excel.md, docs/worker-notes/demand-bbdacc6530274f27aa62f31e3671d5ea.md, excel/tests/docs.test.ts.
- split sverif->sverif_repo, f32_api->f32_api_repo; next Cargo include, gate, ci
- ci yml, cross.toml, gate config done; fixing failing package tests via exclude/split
- split batch_repo, doc_examples_repo; whole-file excludes in Cargo include; rerunning package test; next capi test, docs, changelog, i8/u8
- package test green (615+ tests), capi test, docs, changelog done; running action_pins/release_workflow_text checks
- 2026-12-26T17:25:35Z launcher: no commit for 60 s; 795 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/release-ci.yml, CHANGELOG.md, Cargo.toml, capi/tests/release_ci_package.rs, docs/c-api.md, docs/ci-template.md, docs/excel-xll.md, docs/excel.md, docs/sources/ci-template/release-ci.yml, docs/worker-notes/demand-bbdacc6530274f27aa62f31e3671d5ea.md, excel/tests/docs.test.ts.
