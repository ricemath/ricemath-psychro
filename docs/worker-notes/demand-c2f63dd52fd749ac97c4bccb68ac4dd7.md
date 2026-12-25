Plan: list comfort/process fns in capi header, compare bindings in python/csharp/java/perl, run generators, add missing.
Approach: one new generator tools/gen_comfort_bindings.py reads comfort header -> Comfort.g.cs, Comfort.java, Comfort.pm, python ctypes; replay tests on tests/fixtures/comfort/comfort.tsv + process fixtures.
generator written, files generated; next: build/test each lang
python done+tested; next csharp, java, perl tests
- 2026-12-25T05:59:15Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: csharp/src/Comfort.g.cs, csharp/tests/Comfort.cs, csharp/tests/Program.cs, docs/worker-notes/demand-c2f63dd52fd749ac97c4bccb68ac4dd7.md, java/src/main/java/com/ricemath/psychro/Comfort.java, perl/lib/Math/RiceMath/Psychro/Comfort.pm, python/pyrmathpsychro/comfort.py, python/tests/test_comfort.py, tools/gen_comfort_bindings.py.
csharp done (format clean)
java done; next perl, gate wiring, changelog, python lint
