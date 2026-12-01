I inspected PLAN.md and STATUS.md, then found the requested regex, self-test, and NEON logic already present.
The retained gate report points to a Rust parse failure in tests/common/mod.rs, outside this row's named files.
I will inspect that failure read-only and run the required lint checks to identify whether any authorized-file fix remains.
Both lint commands pass; inspection showed src/lib.rs still used the x86-only predicate, so I applied the requested nested any(...) cfg there.
The regex/self-test and NEON expectation were already implemented. I will run gate now to locate the retained parse failure.
The gate still fails before compilation because tests/common/mod.rs is syntactically truncated at line 323; that file is outside the authorized task paths.
The lint standard and its self-test pass, and src/lib.rs now carries the nested predicate. I am stopping with the gate failure documented rather than editing unrelated test support.
