# Milestone PSYCHRO-MS-RELEASE-470cf9f8: Release: the next version

- PSYCHRO-F32-API-FOR-THE-45-FUNCTIONS | Add an f32 API beside the f64 API for the 45 functions | none (closed without a recorded merge)
  - PSYCHRO-F32-API-FOR-THE-45-FUNCTIONS-1 | Add the Rust f32 API and document its numeric behavior | b28a49d6b276b46566e001a5757bdd1ec438ef37
    - PSYCHRO-H9-WET-BULB-MATCHES-PSYCHROLIB-IN-HOT-HUMID-STATES | Wet bulb from humidity ratio gives the PsychroLib value in hot humid states (finding H9) | f31a2df62ff887c86ec9995712631fc62e4fb0ff
  - PSYCHRO-F32-API-FOR-THE-45-FUNCTIONS-2 | Generate f32 tolerances and replay the existing fixtures | bb1eac6ce6a7afee2eca66669bb1e253cc31ba5d
  - PSYCHRO-F32-API-FOR-THE-45-FUNCTIONS-3 | Export the f32 wasm API and update repository status | baaeeb6d29ac1efa8608200f47d4d6e8e1390ed3
- PSYCHRO-LIBM-SAME-BITS-ON-EVERY-PLATFORM | Use the libm crate for exp, ln, pow and the other math functions, so every platform gives the same bits | df9c66fb2ff611ed57037cc7fa76c4213a140951
- PSYCHRO-NO-STD-FOR-MICROCONTROLLERS | Make the crate no_std so it runs on microcontrollers (HVAC controllers) | eacaed9c212094801172fa174db364fdc912c6c8
- PSYCHRO-SPLIT-REMOVE-THE-PYTHON-PACKAGE | Remove the Python package from the Rust repository (repo split) | 135599b079b9c35db49c5f6452f43d698773b0f8
- PSYCHRO-TESTS-ON-EVERY-ARCHITECTURE | Run the tests and the fixture replay on every architecture | 434124851bc13f2e1864f631c71c5e26417fd563
