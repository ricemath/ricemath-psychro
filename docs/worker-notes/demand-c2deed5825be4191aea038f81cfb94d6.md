Port pinned libm 0.2.16 Pow into Go, preserving floating-point rounding and special cases.
Generate exact reference bits with an offline Rust oracle before implementation.
Limit product changes to Pow files and the libm provenance row; this required note records progress.
Run focused Go race tests and the project gate; leave commits to the launcher.
Generated 59 reference pairs with the offline pinned soft-float Rust oracle; wrote tests before implementation. Next: line-by-line port.
