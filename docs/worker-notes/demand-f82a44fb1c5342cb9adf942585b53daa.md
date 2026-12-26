start: read AGENTS.md, inspect air_state in src/whole_task.rs, then add C/wasm/python bindings
C export added via tools/gen_capi_comfort.py (air_state_si); next C test, wasm, python, other generators
wasm: whole.rs + psy_air_state_* exports + JS air_state + d.ts done; next wasm test, python, docs, generators
C header moved to ricemath_psychro_whole_task.h (keeps other generators untouched). next python module + test, docs, changelog
python module+test pass; wasm test pass; next docs (functions.md, c-api.md, readmes, CHANGELOG), run check_pages
docs done; running focused tests
final: C, wasm, python done and tested; other-language generators not extended (separate header)
