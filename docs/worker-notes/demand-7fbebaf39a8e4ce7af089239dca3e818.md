Gate failed on capi/tests/doc_examples.mjs: section order lacked "## Prebuilt archives".
Fix: add that heading to the expected order, between Accuracy and Release notes.
Next: rerun tools/gate.sh and check the last line is GATE GREEN.
