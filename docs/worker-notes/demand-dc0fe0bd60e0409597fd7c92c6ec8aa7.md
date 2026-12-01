Continue the batch documentation task at the retained source head.
Check existing batch rustdoc and the gate configuration before changing code.
Resolve the retained C lint findings with formatting changes if still present.
Run the batch doctest and project gate; preserve APIs, fixtures, and generated status.
Confirmed the retained batch documentation and reproduced C lint failures; applying declaration and brace fixes before addressing parsing and replay complexity.
Applied C readability fixes, checked integer conversion, and split replay routes into helpers; the focused batch doctest and documentation build are running.
The batch kernel doctest and cargo doc passed; all three reviewed C files now pass clang-tidy. Started the full project gate.
The gate exposed the same missing-brace lint in capi/tests/smoke.c; fixed those branches and replaced the thread comparison lint exception with an explicit byte comparison. Restarted the gate.
Clang-tidy now passes for all C files. Fixed cppcheck scope and precedence findings, with a documented callback-signature exception required by pthread_create; rerunning the gate.
