This attempt addresses the reported FURB109 finding in the Excel uncertainty generator.
Replace the fixed membership iteration list with a tuple without changing generated output.
Run the focused generator, lint and XLL coverage/replay checks available in the checkout.
The full project gate is reserved for factory verification as instructed.
Changed the fixed output-member iteration to a tuple; the generator --check passes for 172 plain uncertainty functions and 14 measured comfort/process functions. Focused lint and language inventory tests are running.
