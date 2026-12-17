Plan: fix gate failure (perl/t/00-dist.t test 44), then check README/version lines for 0.1.2.
Why: review found gate exits 1 after the Perl 0.1.2 bump.
- Cause: test 44 is VERSION equals Cargo.toml. Bumped Cargo and every file that gates require to agree; history kept. api.rs regenerated. Next: run gate.
- 2026-12-17T15:37:29Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: .zenodo.json, CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/alire.toml, ada/src/ricemath_psychro.ads, capi/Cargo.toml, capi/generated/api.rs, capi/tests/mutants_1_error_code.rs, docs/go.md.
- 2026-12-17T15:38:30Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: .zenodo.json, CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/alire.toml, ada/src/ricemath_psychro.ads, capi/Cargo.toml, capi/generated/api.rs, capi/tests/mutants_1_error_code.rs, docs/go.md.
