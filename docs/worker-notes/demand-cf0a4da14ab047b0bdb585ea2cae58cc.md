Resolve the reported C test conflict while preserving both sides intent.
Fix the C readability and initialization failures without changing fixtures or plans.
Run focused C checks, then the declared project gate.
Keep generated status changes out of the delivered tree.
Resolved the remaining thread conflict by retaining the const thread ID; merged replay already contains checked integer parsing and initialized buffers. Next: run C lint and runtime checks.
Focused clang-tidy completed successfully for all four C files; no conflict markers remain in capi. GCC analysis, cppcheck, and the full gate are running.
