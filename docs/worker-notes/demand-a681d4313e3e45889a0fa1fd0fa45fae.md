# PSYCHRO-XLL-3-UDFS-SI-IP32

Add 26 si UDFs and 30 ip32 UDFs to the XLL (udf_list.h, xll.c, harness.c).
Naming override: C exports are `rm_psychro_<name>_si` and `rm_psychro_<name>_ip_f32`; Excel ids follow functions.ts (`SI_`, `IP32_`).
Also resolve the merge conflict in tools/lint/baseline.txt, keeping both sides.
Do not edit the gate, capi, excel, or tests. Prove with the C harness under wine via tools/gate.sh.
Next: read AGENTS.md, PLAN.md, existing XLL patterns, and the conflict.
