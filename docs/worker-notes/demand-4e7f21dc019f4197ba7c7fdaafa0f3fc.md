Implement the 14 comfort/process uncertainty functions in the Excel XLL through its generator.
First expose the coverage gap, then extend generated wrappers, replay checks, and documentation.
Use the existing C fixture inputs and expected outputs; do not alter fixture data.
Run focused generator, Rust coverage, and XLL tests; leave the full gate to the factory.
Removed the uncertainty coverage exemption. Existing propagation wrappers cover only core APIs; comfort APIs use measured structs and processes need up to 13 worksheet arguments.
The initial coverage run passed unexpectedly: its general uncertainty lookup accepted plain names. Tightened only the XLL comfort-uncertainty lookup so all 14 explicit exports are required.
Confirmed the red test lists exactly 14 missing functions. Added measured-ABI generator support and inventory entries, including all argument help and larger process registrations; building the Windows C library next.
