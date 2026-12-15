I will port the IP32 public API into the existing Ada generic design.
I will first inspect the plan, existing Ada IP implementation, and Rust IP32 tests.
I will add fixture replay and behavior tests before the implementation.
I will keep edits in Ada except for this required progress record and run the project gate.
Inspected the existing 28-function Ada IP package; IP32 needs the remaining solvers and bundles as prerequisites. Tests will cover the full inventory and final rounding.
Added the full IP32 replay test before implementation. The build now exercises the missing IP32 package and will stay red until the port is present.
- 2026-12-15T06:19:50Z launcher: no commit for 60 s; 215 s elapsed. Files changed so far: ada/obj/lib/ricemath_psychro.adb.stderr, ada/obj/lib/ricemath_psychro.adb.stdout, ada/obj/lib/ricemath_psychro.ali, ada/obj/lib/ricemath_psychro.o, ada/tests/ip32_replay.adb, ada/tests/ip32_replay.ads, ada/tests/obj/tests/fixture_checks.adb.stderr, ada/tests/obj/tests/fixture_checks.adb.stdout, ada/tests/obj/tests/fixture_checks.ali, ada/tests/obj/tests/fixture_checks.o, ada/tests/obj/tests/ip32_replay.adb.stderr, ada/tests/obj/tests/ip32_replay.adb.stdout.
Ported the missing IP solver, composite and bundle prerequisites from src/system.rs. Next is the thin widened wrapper and its first compile.
The wrapper and all 43 entry points are written. First compilation reached the IP prerequisites and reported line-length style checks; formatting before replay.
The Ada tests now compile with warnings as errors. Running the complete suite; also checking fixture tolerance handling and removing build outputs accidentally written under Ada.
- 2026-12-15T06:22:57Z launcher: no commit for 62 s; 402 s elapsed. Files changed so far: ada/src/ricemath_psychro-inch_pound.adb, ada/src/ricemath_psychro-inch_pound.ads, ada/src/ricemath_psychro-inch_pound_32.adb, ada/src/ricemath_psychro-inch_pound_32.ads, ada/tests/ip32_replay.adb, ada/tests/ip32_replay.ads, ada/tests/test_main.adb, docs/worker-notes/demand-4d5ca9532c4c4b39b2e3c37ffb4cc344.md.
First full run passed existing tests and found an error-row parsing mistake in the new replay. Fixed that test path, mapped bundle outputs by field name, and factored repeated composites to meet size limits.
Consolidated the replay into the existing Ip_Replay AUnit test. The project gate is building; the focused Ada replay is running against all IP fixtures.
All IP fixture computations now pass in f64 and bit-for-bit widened f32. Added exact-input fixture tolerance checks and nonfinite tests for every argument; correcting the explicit coefficient test to force Float arithmetic.
Added ports of Rust round-once and domain-boundary tests, including signed-zero underflow and overflow. Full fixture replay remains the independent numerical route.
All 4,987 rows and edge tests pass in about 9 seconds, including overflow to infinity and signed-zero underflow. Tightening documentation and the row line budget before final checks.
Kept conventional short parameter names while preserving the Rust parameter order and full error input names. The complete source change is now below 800 net added lines.
Final audit: preserved all 43 Rust entry points, kept subprograms under 80 lines, and corrected temperature-unit comments. Ada replay still passes after the size refactor.
The f32 fixture bound now comes from each route in the existing spec, rather than a test constant. The full gate has passed the Rust workspace and no_std stages and is progressing through SIMD checks.
Ada formatting checks pass. The implementation and replay are complete; waiting for the project gate to finish its broader cross-language checks.
The final source audit reports 784 net added lines, two new Ada files, and no generated Ada build files in the change. Focused tests and formatting are green; the gate is at aarch64 validation.
The aarch64 QEMU checks are still running without a reported failure. No source changes are needed while the gate finishes.
The QEMU tests, host/ARM bit checks, spec checker, docs, and 10,404-row Rust validation report passed. The gate is now at WebAssembly replay.
The gate stopped at Go staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target; no repository configuration change is needed.
- 2026-12-15T06:34:44Z launcher: no commit for 61 s; 1109 s elapsed. Files changed so far: ada/src/ricemath_psychro-inch_pound.adb, ada/src/ricemath_psychro-inch_pound.ads, ada/src/ricemath_psychro-inch_pound_32.adb, ada/src/ricemath_psychro-inch_pound_32.ads, ada/tests/ip_replay.adb, docs/worker-notes/demand-4d5ca9532c4c4b39b2e3c37ffb4cc344.md.
The gate rerun uses writable lint caches and has passed the standard Rust replay again. No implementation changes were made after the focused Ada tests passed.
The rerun passed host SIMD and reached QEMU validation again. All Ada code and tests remain unchanged and green.
- 2026-12-15T06:37:46Z launcher: no commit for 61 s; 1291 s elapsed. Files changed so far: ada/src/ricemath_psychro-inch_pound.adb, ada/src/ricemath_psychro-inch_pound.ads, ada/src/ricemath_psychro-inch_pound_32.adb, ada/src/ricemath_psychro-inch_pound_32.ads, ada/tests/ip_replay.adb, docs/worker-notes/demand-4d5ca9532c4c4b39b2e3c37ffb4cc344.md.
- 2026-12-15T06:38:46Z launcher: no commit for 60 s; 1351 s elapsed. Files changed so far: ada/src/ricemath_psychro-inch_pound.adb, ada/src/ricemath_psychro-inch_pound.ads, ada/src/ricemath_psychro-inch_pound_32.adb, ada/src/ricemath_psychro-inch_pound_32.ads, ada/tests/ip_replay.adb, docs/worker-notes/demand-4d5ca9532c4c4b39b2e3c37ffb4cc344.md.
Consolidated the replay dispatcher with a generic shared by Float and Long_Float. Both IP32 instances now replay every IP row; rerunning focused tests before the gate reaches Ada.
- 2026-12-15T06:40:49Z launcher: no commit for 61 s; 1474 s elapsed. Files changed so far: ada/src/ricemath_psychro-inch_pound.adb, ada/src/ricemath_psychro-inch_pound.ads, ada/src/ricemath_psychro-inch_pound_32.adb, ada/src/ricemath_psychro-inch_pound_32.ads, ada/tests/ip_replay.adb, docs/worker-notes/demand-4d5ca9532c4c4b39b2e3c37ffb4cc344.md.
