Investigate the reported C thread-test lint failures and preserve its concurrency coverage.
Read repository scope and gate configuration before making the smallest repair.
Run the C checks, then the complete project gate; leave generated STATUS.md unchanged.
Do not write Git metadata; the launcher snapshots the working tree.
CodeGraph has no C symbols indexed; inspected the named test directly. Replaced padding-sensitive struct comparison with field comparisons, removed an unnecessary feature macro, and passed stable thread IDs; next run focused C lint and execution.
