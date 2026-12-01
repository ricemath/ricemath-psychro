//! The numerical accuracy of every function against the oracle (`accuracy.numerical` of the
//! spec) holds on every oracle row. `docs/accuracy-measured.md` is made from the same replay by
//! `cargo run --example accuracy`.

#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;

use common::{load_spec, read_rows, replay::replay};

#[test]
fn numerical_bounds_of_the_specs_hold_on_every_oracle_row() {
    let mut lines = 0;
    for (kind, function, path) in common::fixture_files() {
        if kind != "oracle" {
            continue;
        }
        let report = replay(&load_spec(&function), &read_rows(&path));
        for (key, stat) in report.stats {
            lines += 1;
            assert!(
                stat.over_bound.is_empty(),
                "{function} {key}: outside the numerical bound on {:?}",
                stat.over_bound
            );
        }
    }
    assert_eq!(lines, 122);
}
