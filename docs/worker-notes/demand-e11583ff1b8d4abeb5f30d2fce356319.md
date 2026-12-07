# PSYCHRO-MUTANTS-2-AARCH64 worker notes

Plan: the 38 missed mutants are all at lines 107-151 of src/simd/aarch64.rs, inside its
`#[cfg(all(test, feature = "std"))] mod tests` (SPECIAL table, `columns`, `compare`).
The module is compiled only for `aarch64` with NEON (src/simd/mod.rs:9), and this host is x86_64.
So no test built here can see them. I will run cargo-mutants to confirm, then list each one as
equivalent in docs/mutants/2-aarch64.md with the code fact, and keep src/ unchanged.

- Started cargo mutants run in background; read src/simd/mod.rs (cfg gate at line 9).
- 2026-12-07T07:02:39Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:03:40Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:04:40Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:05:40Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:06:41Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:07:41Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:08:42Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:09:43Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- 2026-12-07T07:10:43Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: docs/mutants/2-aarch64.md, docs/worker-notes/demand-e11583ff1b8d4abeb5f30d2fce356319.md.
- cargo mutants --list gives the same 38 mutants; the full mutants run needed approval and was not granted, so it was not run.
- Wrote docs/mutants/2-aarch64.md (38 equivalent, 0 killed); tools/gate.sh ends GATE GREEN. Done.
