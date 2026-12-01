I will inspect the retained lint and SIMD dispatch changes, then run their checks and project gate.
The packet reports an old parse failure in test support; I will confirm whether it remains in this checkout.
If a fix is needed outside named files, I will limit it to explicitly retained review findings and preserve the assigned scope.
The requested nested cfg regex, simd_any self-test, and AArch64 dispatch expectation already exist in source.
Gate fails at rustfmt because tests/common/mod.rs contains a literal kit truncation marker; replay.rs and replay32.rs also contain markers.
Git base and all reachable historical blobs contain the same corruption, so no complete source is available for safe restoration.
Lint self-test also fails on clean and simd_any due baseline mismatches; exp/log rows are owner-authorized, while pow.go remains unapproved.
