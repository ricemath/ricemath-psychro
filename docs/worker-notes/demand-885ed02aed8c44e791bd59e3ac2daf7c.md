Plan: fix gate failure (perl/t/00-dist.t test 44), then check README/version lines for 0.1.2.
Why: review found gate exits 1 after the Perl 0.1.2 bump.
- Cause: test 44 is VERSION equals Cargo.toml. Bumped Cargo and every file that gates require to agree; history kept. api.rs regenerated. Next: run gate.
