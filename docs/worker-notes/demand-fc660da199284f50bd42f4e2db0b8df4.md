I will inspect the repository plan, math calls, and fixture validation before editing.
I will centralize transcendental operations through libm and add deterministic output checks.
I will retain existing fixture tolerances and report measured per-function ULP changes.
I will run focused checks and the repository gate, and leave generated STATUS.md uncommitted.

Added the ULP measurement example; next I will capture the std baseline before changing the math backend.

The local cache contains libm 0.2.16 (MIT); cargo-deny is not installed. Added source-boundary, output-hash and BDD acceptance checks; the std baseline is compiling.

Switched all five core calls to pinned libm software paths. Focused checks found and corrected a duplicate replay32 module import and a source-check false positive on the approved math wrappers; recording the measured checksum next.
