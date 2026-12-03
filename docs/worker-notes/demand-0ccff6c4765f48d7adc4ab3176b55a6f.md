I will resolve findings G1–G7 in their source specs and page generator, then regenerate pages.
I will preserve fixtures, oracle generators, the authorized branch, and existing citation provenance.
I will verify every function page has a formula and run the declared project gate.
Any blocking conflict in repository rules will be reported before changing protected sources.
The inherited changes already mark G1–G7 fixed; I am checking source completeness and running the existing Rust documentation regression tests before making targeted corrections.
G1–G7 source fixes were inherited. I tightened G4 so each covered/excluded code has its description beside it and exclusions keep their reasons; regression assertions now check that association. The gate and focused tests are running.
The strengthened G1–G7 Rust tests pass in 0.72 seconds. All 45 generated function pages contain formulas; docsgen confirms all 50 generated files are current with no broken internal links. The full gate has reached workspace tests.
- 2026-12-03T05:50:55Z launcher: no commit for 60 s; 217 s elapsed. Files changed so far: docs/psy-4-findings.md, docs/worker-notes/demand-0ccff6c4765f48d7adc4ab3176b55a6f.md, site/functions/calc_from_rel_hum.html, site/functions/calc_from_t_dew_point.html, site/functions/calc_from_t_wet_bulb.html, site/functions/degree_of_saturation.html, site/functions/dry_air_density.html, site/functions/dry_air_enthalpy.html, site/functions/dry_air_volume.html, site/functions/hum_ratio_from_enthalpy_and_t_dry_bulb.html, site/functions/hum_ratio_from_rel_hum.html, site/functions/hum_ratio_from_specific_hum.html.
Workspace tests and doctests passed, including the updated documentation tests. The gate is now checking no_std configurations; no fixture or numerical-contract changes were needed.
The no_std tests and doctests passed. The gate continues through target builds and report/API checks; the source changes and generated pages are complete.
Cortex-M Rust/C static builds and forced-scalar SIMD tests passed. ARM clippy/build passed; QEMU tests are running before the report, site and language API checks.
ARM QEMU tests passed. The gate progressed through the documentation checks to native C replay: 10,404 f64 rows and 86 f32 rows passed with zero failures; final language/API checks remain running.
The gate stopped at Go staticcheck because its default cache is read-only. All preceding checks passed. I am rerunning the declared gate with XDG_CACHE_HOME inside target/gate/cache to keep tooling writes inside the checkout.
