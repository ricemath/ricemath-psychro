# Worker notes: demand-cb5ea5ee4d374eda994dccb19655415d

- 2026-12-17T08:40:38Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: none.
- 2026-12-17T08:41:39Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md.
- 2026-12-17T08:42:40Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md.
- Plan: add the 13 remaining IP32 UDFs and all 43 SI32 UDFs to excel-xll/src/udf_list.h (F shapes, IP32_/SI32_ ids, same help as the double rows). xll.c already expands the X-macro, so it stays as it is. harness.c: treat `_si_f32` as SI samples, and fail naming any numeric C export in capi/generated/ricemath_psychro.h that has no UDF row. Then run the XLL harness and tools/gate.sh.
- Next: generate the 56 X-macro lines from the existing IP and SI rows and edit the harness.
- Added 56 X-macro rows (13 IP32 from t_dew_point_from_t_wet_bulb, 43 SI32). Harness now picks SI samples for `_si_f32` and names any numeric C export that has no UDF row. Next: compile the XLL and run the harness under wine.
- 2026-12-17T08:43:40Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md.
- 2026-12-17T08:44:41Z launcher: no commit for 60 s; 334 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md.
- 2026-12-17T08:46:12Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md.
- 2026-12-17T08:49:15Z launcher: no commit for 60 s; 608 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md, excel-xll/src/udf_list.h, excel-xll/tests/harness.c.
- 2026-12-17T08:50:16Z launcher: no commit for 60 s; 668 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md, excel-xll/src/udf_list.h, excel-xll/tests/harness.c.
- 2026-12-17T08:51:16Z launcher: no commit for 60 s; 729 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md, excel-xll/src/udf_list.h, excel-xll/tests/harness.c.
- 2026-12-17T08:52:16Z launcher: no commit for 60 s; 789 s elapsed. Files changed so far: docs/worker-notes/demand-cb5ea5ee4d374eda994dccb19655415d.md, excel-xll/src/udf_list.h, excel-xll/tests/harness.c.
