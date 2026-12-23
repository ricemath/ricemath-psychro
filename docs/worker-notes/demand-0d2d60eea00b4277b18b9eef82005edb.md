This attempt fixes the reported Python typing and lint findings for uncertain-number bindings.
I will preserve plain signatures and behavior, repair overload and implementation annotations, and verify the uncertainty tests.
I will run the declared project gate and report its actual outcome without changing the task plan or generated STATUS.md.
Corrected overlapping stub returns, state narrowing, covariance conversion types, and test arithmetic/callable annotations; next run static checks and uncertainty tests.
Focused uncertainty runtime tests pass: 38 tests in 0.25 s. Static-check results are being reviewed; the remaining ruff type-only import has been corrected.
