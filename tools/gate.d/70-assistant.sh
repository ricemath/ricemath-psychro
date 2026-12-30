# Descriptions of the functions for assistants: an entry for each function, true examples, word search.
step "assistant descriptions: tools/check_assistant.py --self-test"
PYTHONPATH=python RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" python3 tools/check_assistant.py pyrmathpsychro --self-test
step "assistant descriptions: tools/check_assistant.py"
PYTHONPATH=python RICEMATH_PSYCHRO_LIB="$PWD/target/release/libricemath_psychro_capi.so" python3 tools/check_assistant.py pyrmathpsychro
