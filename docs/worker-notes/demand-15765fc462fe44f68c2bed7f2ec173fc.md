I will locate the site generator and the project gate after reading the plan and status.
I will remove the footer promise at its source and leave a comment recording decision D40.
I will regenerate site pages and add a regression check that rejects the prohibited wording.
I will run focused verification and the declared gate, without committing generated STATUS.md.
The shared Rust page frame contained the promise; removed it and recorded D40 beside the footer.
Added a recursive wording-check command to the generator and gate, with nested template/page injection tests for both phrases and case variants; regeneration and focused checks are running.
Regenerated all 47 HTML pages; both focused Rust tests passed in 0.28 seconds, wording check passed, and docsgen confirmed all 50 site files current with no broken links. The full gate is running and has passed formatting, clippy, and lint-standard checks so far.
The full workspace tests passed, including both D40 regressions again; the gate is now checking no_std. No change outside the generator, gate, generated pages, and required worker notes was needed.
The gate passed no_std, Cortex-M builds, aarch64 tests under qemu, spec/report checks, docs freshness, and wasm/JavaScript replay; it is now running native C fixture replay. No verification failure has occurred.
The gate reached Go lint after all earlier checks passed, but staticcheck could not write its default cache on the read-only filesystem. Rerunning the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE directed to target/gate/ resolves the environment constraint without changing project configuration.
The gate rerun with writable caches has passed the wording check, all lints before Go, workspace and no_std tests, and Cortex-M builds again; aarch64 validation is in progress.
