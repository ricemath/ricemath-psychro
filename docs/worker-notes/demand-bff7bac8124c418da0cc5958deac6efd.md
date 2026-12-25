Plan: read AGENTS.md, check capi header for 8 _u fns, add C exports first, then languages. Offline, partial gate only.
t1: read gen_capi_comfort.py; plan add _u/_propagate generator there, then C test, then langs
t2: C exports built (gen_capi_comfort.py + capi/src/uncertain.rs helpers). next: C test, commit, languages
t3: C test tests/c/capi_comfort_u.c passes, gate step added; next languages (python first)
t4: generators fixed to skip _u. now python comfort_u.py by hand
t5: separate header comfort_uncertain.h, committed. python comfort_u next
t6: python done+tested. next docs/CHANGELOG then stop PARTIAL (csharp java perl matlab r fortran cobol xll open)
t7: docs+changelog done; stopping PARTIAL
