Investigate the reported gate failure for the Go wet-bulb and saturation task.
Read repository scope and gate requirements, then reproduce the failure.
Keep fixes within the assigned task paths and preserve generated fixtures.
Run focused Go checks and the project gate before handing off.

- Reproduced a read-only default Go cache; retrying with a temporary cache. Gate reports four unbudgeted lint exceptions in the Go power implementation.

- Go fixture replay and package tests pass. Full gate stops in existing C lint checks; removing Go power lint exceptions without changing the lint baseline.

- Refactored power special cases into helpers and replaced overflowing word casts with bounded bit conversions. Running lint and existing exact-bit tests before broader validation.

- Go lint and repository lint-standard checks now pass without new exceptions. Power behavior is checked by the existing exact-bit and randomized tests; next run race checks and cross builds.
