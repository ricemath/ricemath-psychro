Plan: udf_list.h already holds the 56 ip/si rows and xll.c expands them. Missing: excel-xll/tests/replay.c and a harness that checks every row.
Harness: per-row inputs come from an argument-name sample table (ip/si); C bits compared with the UDF; replay.c included by harness.c reads F64 lines of fixture_bits output.
Results file format is the one of wasm/examples/fixture_bits.rs (F64 name variant inputs code outputs kind input; END n), not R lines.
