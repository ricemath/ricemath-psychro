This attempt addresses the reported FURB109 finding in the Excel uncertainty generator.
Replace the fixed membership iteration list with a tuple without changing generated output.
Run the focused generator, lint and XLL coverage/replay checks available in the checkout.
The full project gate is reserved for factory verification as instructed.
Changed the fixed output-member iteration to a tuple; the generator --check passes for 172 plain uncertainty functions and 14 measured comfort/process functions. Focused lint and language inventory tests are running.
Refurb passes with no findings; all six language_functions Rust tests pass. The Wine replay attempt reported a Unix socket path limit during prefix initialization; generator output is unchanged and the full gate remains for factory verification.
Finished the requested FURB109 correction with no generated-file changes or new lint exceptions. Focused lint, generator consistency, and Rust inventory checks pass; factory verification must run the complete gate and XLL replay.
Final replay result: Wine initialization completed despite its socket warning; the existing XLL harness passed 29,675 checks with zero failures, including all 14 measured comfort/process functions. Only the full factory gate remains unrun.
