Review the existing Ada IP32 implementation and the reported 633-line budget failure.
Reduce duplication within ada/ while keeping public contracts and fixture coverage.
Run the Ada checks and project gate; record results and any remaining limits.
Confirmed 633 net added lines; reduce wrapper declaration duplication and share bundle/composite steps, preserving replay assertions.
Moved IP32 wrappers to expression functions; shared moisture conversion and sequential bundle field evaluation without changing error order.
AUnit passed all 4,987 replay rows after wrapper changes; formatter expansion leaves the task above budget, so continue consolidating shared arithmetic.
Consolidated repeated humidity checks and barometric calculations; retained arithmetic order, error names, and all replay assertions.
Fixture coverage is unchanged. Consolidated finite checks and pressure/moisture validation; the full gate is running with workspace caches.
All shared calculations keep Rust operation order; final focused replay is running. Current net change is near 400 lines including required notes.
Focused build exposed a missed constant declaration; corrected it and retained the relative-humidity validation in vapor-pressure deficit.
Net task changes are now below 400 lines. Shared finite-result flooring removes another redundant result wrapper; final build and full gate remain in progress.
