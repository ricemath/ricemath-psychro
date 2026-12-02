Resolved merge conflicts in capi/tests/replay.c and threads.c: kept base logic (I/U row kinds, same_bits), kept head's lint-clean style (braces, one declaration per statement, declarations at block top), removed duplicate integer().
Next: run tools/gate.sh (clang-tidy on capi/examples/example.c was also failing).
