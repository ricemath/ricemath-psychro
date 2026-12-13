Mutants not caught before this row: 13; killed by this row: 13 (by test reasoning, rerun of cargo-mutants not done); listed as equivalent: 0.

No mutant is listed as equivalent. The `use_neon` mutants (lines 15 and 19) are compiled only for aarch64 with NEON; on x86-64 they do not exist, and the child-process tests in `tests/mutants_12_src_mod_system.rs` cover the same override on aarch64.

| Location | Mutation | Reason |
| --- | --- | --- |
| none | none | Every mutant changes the name that `batch_kernel` reports, or the probe result at equal pressures. |
