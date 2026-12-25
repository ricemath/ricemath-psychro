Plan: list comfort/process fns in capi header, compare bindings in python/csharp/java/perl, run generators, add missing.
Approach: one new generator tools/gen_comfort_bindings.py reads comfort header -> Comfort.g.cs, Comfort.java, Comfort.pm, python ctypes; replay tests on tests/fixtures/comfort/comfort.tsv + process fixtures.
generator written, files generated; next: build/test each lang
python done+tested; next csharp, java, perl tests
