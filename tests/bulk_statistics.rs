//! Statistics in the same pass as the bulk call (`*_values_stats`): the Rust part of the
//! scenarios in `tests/features/bulk_statistics_rust.feature`. Inputs are made in the test from
//! a formula of the row number; no fixture value is typed.
use ricemath_psychro::batch::bulk::{
    BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
};
use ricemath_psychro::batch::{
    BatchError, Store, Units, moist_air_enthalpy_values, moist_air_enthalpy_values_stats,
};

const ROWS: usize = 500;
const LIMIT: f64 = 40_000.0;
const MEAN_TOLERANCE: f64 = 1e-9; // relative; the merge changes the last bits only

/// Dry-bulb temperatures with a NaN in every seventh row, and a constant humidity ratio.
fn inputs(n: usize) -> (Vec<f64>, Vec<f64>) {
    let t = (0..n)
        .map(|i| {
            if i % 7 == 3 {
                f64::NAN
            } else {
                -10.0 + 0.37 * f(i)
            }
        })
        .collect();
    (t, vec![0.005; n])
}

fn stored(t: &[f64], w: &[f64]) -> (Vec<f64>, Vec<i32>) {
    let (mut out, mut status) = (vec![0.0; t.len()], vec![0; t.len()]);
    moist_air_enthalpy_values(Units::Si, t, w, &mut out, &mut status).unwrap();
    (out, status)
}

fn f(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn u(n: usize) -> u64 {
    u64::try_from(n).unwrap()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= MEAN_TOLERANCE * a.abs().max(b.abs()).max(1.0)
}

#[test]
fn statistics_equal_a_second_pass() {
    let (t, w) = inputs(ROWS);
    let (out, status) = stored(&t, &w);
    let good: Vec<(usize, f64)> = out
        .iter()
        .zip(&status)
        .enumerate()
        .filter(|(_, (_, s))| **s == 0)
        .map(|(i, (v, _))| (i, *v))
        .collect();
    let mut sum = RunningSummary::new();
    let mut limits = [LimitCount::new(LIMIT)];
    let mut counts = [0_u64; 8];
    let mut hist = Histogram::new(0.0, 80_000.0, &mut counts).unwrap();
    let mut opts = BulkStatistics {
        summary: Some(&mut sum),
        limits: &mut limits,
        histogram: Some(&mut hist),
        groups: None,
    };
    let mut stored_out = vec![0.0; ROWS];
    let store = Store {
        out: Some(&mut stored_out),
        status: None,
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, store, 0, &mut opts).unwrap();
    assert_eq!(
        stored_out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        out.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    );
    let n = good.len();
    assert_eq!(sum.count(), u(n));
    assert_eq!(sum.failed(), u(ROWS - n));
    assert!(sum.failed() > 0);
    assert!(close(
        sum.mean().unwrap(),
        good.iter().map(|g| g.1).sum::<f64>() / f(n)
    ));
    let (r, v) = good
        .iter()
        .copied()
        .fold((0, f64::INFINITY), |m, g| if g.1 < m.1 { g } else { m });
    assert_eq!(sum.min(), Some((u(r), v)));
    let (r, v) = good
        .iter()
        .copied()
        .fold((0, f64::NEG_INFINITY), |m, g| if g.1 > m.1 { g } else { m });
    assert_eq!(sum.max(), Some((u(r), v)));
    let above = good.iter().filter(|g| g.1 >= LIMIT).count();
    let above = u(above);
    assert_eq!(
        (limits[0].below, limits[0].at_or_above),
        (u(n) - above, above)
    );
    let inside: u64 = hist.counts().iter().sum();
    assert_eq!(inside + hist.below() + hist.above(), u(n));
}

#[test]
fn statistics_without_a_stored_column() {
    let (t, w) = inputs(ROWS);
    let (out, status) = stored(&t, &w);
    let mut with = RunningSummary::new();
    let mut with_stats = BulkStatistics {
        summary: Some(&mut with),
        ..Default::default()
    };
    let both = Store {
        out: Some(&mut vec![0.0; ROWS]),
        status: Some(&mut vec![0; ROWS]),
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, both, 0, &mut with_stats).unwrap();
    let mut without = RunningSummary::new();
    let mut opts = BulkStatistics {
        summary: Some(&mut without),
        ..Default::default()
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, Store::default(), 0, &mut opts).unwrap();
    assert_eq!(with, without);
    assert_eq!(
        usize::try_from(without.failed()).unwrap(),
        status.iter().filter(|s| **s != 0).count()
    );
    assert!(out.iter().any(|v| v.is_nan()));
}

#[test]
fn no_statistics_leaves_the_call_unchanged() {
    let (t, w) = inputs(ROWS);
    let (out, status) = stored(&t, &w);
    let (mut o2, mut s2) = (vec![0.0; ROWS], vec![-1; ROWS]);
    let mut none = BulkStatistics::default();
    let store = Store {
        out: Some(&mut o2),
        status: Some(&mut s2),
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, store, 0, &mut none).unwrap();
    assert_eq!(status, s2);
    assert_eq!(
        out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        o2.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
    );
}

#[test]
fn chunks_continue_the_statistics() {
    let (t, w) = inputs(ROWS);
    let mut whole = RunningSummary::new();
    let mut s1 = BulkStatistics {
        summary: Some(&mut whole),
        ..Default::default()
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, Store::default(), 0, &mut s1).unwrap();
    let mut parts = RunningSummary::new();
    let mut s2 = BulkStatistics {
        summary: Some(&mut parts),
        ..Default::default()
    };
    for start in (0..ROWS).step_by(70) {
        let end = (start + 70).min(ROWS);
        let first = u64::try_from(start).unwrap();
        moist_air_enthalpy_values_stats(
            Units::Si,
            &t[start..end],
            &w[start..end],
            Store::default(),
            first,
            &mut s2,
        )
        .unwrap();
    }
    assert_eq!(whole, parts, "chunks of rows in order give equal bits");
    let (row, _) = parts.max().unwrap();
    assert!(
        row > 70,
        "the row of the largest value is the row in the whole file"
    );
}

#[test]
fn summary_for_each_group() {
    let (t, w) = inputs(ROWS);
    let (out, status) = stored(&t, &w);
    let ids: Vec<u32> = (0..ROWS).map(|i| u32::try_from(i % 3).unwrap()).collect();
    let mut sums = [RunningSummary::new(); 3];
    let mut opts = BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, Store::default(), 0, &mut opts).unwrap();
    for (g, s) in sums.iter().enumerate() {
        let rows: Vec<f64> = (0..ROWS)
            .filter(|i| i % 3 == g && status[*i] == 0)
            .map(|i| out[i])
            .collect();
        assert_eq!(s.count(), u(rows.len()));
        assert_eq!(
            s.failed(),
            (0..ROWS)
                .filter(|i| i % 3 == g && status[*i] != 0)
                .count()
                .try_into()
                .unwrap()
        );
        assert!(close(
            s.mean().unwrap(),
            rows.iter().sum::<f64>() / f(rows.len())
        ));
    }
}

#[test]
fn four_threads_with_merge() {
    let (t, w) = inputs(ROWS);
    let mut one = RunningSummary::new();
    let mut s = BulkStatistics {
        summary: Some(&mut one),
        ..Default::default()
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, Store::default(), 0, &mut s).unwrap();
    let step = ROWS / 4;
    let parts: Vec<RunningSummary> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|k| {
                let (t, w) = (&t, &w);
                scope.spawn(move || {
                    let (lo, hi) = (k * step, if k == 3 { ROWS } else { (k + 1) * step });
                    let mut sum = RunningSummary::new();
                    let mut opts = BulkStatistics {
                        summary: Some(&mut sum),
                        ..Default::default()
                    };
                    let first = u64::try_from(lo).unwrap();
                    moist_air_enthalpy_values_stats(
                        Units::Si,
                        &t[lo..hi],
                        &w[lo..hi],
                        Store::default(),
                        first,
                        &mut opts,
                    )
                    .unwrap();
                    sum
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut merged = RunningSummary::new();
    for p in &parts {
        merged.merge(p);
    }
    assert_eq!(
        (merged.count(), merged.failed()),
        (one.count(), one.failed())
    );
    assert_eq!((merged.min(), merged.max()), (one.min(), one.max()));
    assert!(close(merged.mean().unwrap(), one.mean().unwrap()));
    assert!(close(merged.std_dev().unwrap(), one.std_dev().unwrap()));
}

#[test]
fn zero_rows_and_all_rows_failed() {
    let mut sum = RunningSummary::new();
    let mut opts = BulkStatistics {
        summary: Some(&mut sum),
        ..Default::default()
    };
    moist_air_enthalpy_values_stats(Units::Si, &[], &[], Store::default(), 0, &mut opts).unwrap();
    assert_eq!(
        (sum.count(), sum.failed(), sum.mean(), sum.min(), sum.max()),
        (0, 0, None, None, None)
    );
    let (t, w) = (vec![f64::NAN; 9], vec![0.005; 9]);
    let mut sum = RunningSummary::new();
    let mut opts = BulkStatistics {
        summary: Some(&mut sum),
        ..Default::default()
    };
    moist_air_enthalpy_values_stats(Units::Si, &t, &w, Store::default(), 0, &mut opts).unwrap();
    assert_eq!(
        (sum.count(), sum.failed(), sum.mean(), sum.min(), sum.max()),
        (0, 9, None, None, None)
    );
}

#[test]
fn each_part_alone_and_all_together() {
    let (t, w) = inputs(ROWS);
    let ids: Vec<u32> = vec![1; ROWS];
    let run = |opts: &mut BulkStatistics<'_, '_>| {
        moist_air_enthalpy_values_stats(Units::Si, &t, &w, Store::default(), 0, opts).unwrap();
    };
    let mut limits = [LimitCount::new(LIMIT)];
    run(&mut BulkStatistics {
        limits: &mut limits,
        ..Default::default()
    });
    let mut counts = [0_u64; 4];
    let mut hist = Histogram::new(0.0, 80_000.0, &mut counts).unwrap();
    run(&mut BulkStatistics {
        histogram: Some(&mut hist),
        ..Default::default()
    });
    let mut sums = [RunningSummary::new(); 2];
    run(&mut BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    });
    assert_eq!(sums[0].count(), 0);
    let mut all_sum = RunningSummary::new();
    let mut all_limits = [LimitCount::new(LIMIT)];
    let mut all_counts = [0_u64; 4];
    let mut all_hist = Histogram::new(0.0, 80_000.0, &mut all_counts).unwrap();
    let mut all_groups = [RunningSummary::new(); 2];
    run(&mut BulkStatistics {
        summary: Some(&mut all_sum),
        limits: &mut all_limits,
        histogram: Some(&mut all_hist),
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut all_groups,
        }),
    });
    assert_eq!(all_sum, all_groups[1]);
    assert_eq!(all_limits[0], limits[0]);
    assert_eq!(all_hist.counts(), hist.counts());
    assert_eq!(sums[1], all_groups[1]);
}

#[test]
fn bad_options_are_refused_before_any_row() {
    let (t, w) = inputs(4);
    let mut sums = [RunningSummary::new(); 2];
    let mut opts = BulkStatistics {
        groups: Some(Groups {
            ids: &[0, 1, 2, 0],
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    let mut out = [7.0; 4];
    let store = Store {
        out: Some(&mut out),
        status: None,
    };
    let e = moist_air_enthalpy_values_stats(Units::Si, &t, &w, store, 0, &mut opts).unwrap_err();
    assert!(matches!(e, BatchError::Statistics(_)));
    assert_eq!(out, [7.0; 4]);
    let mut short = BulkStatistics {
        groups: Some(Groups {
            ids: &[0, 1],
            summaries: &mut sums,
        }),
        ..Default::default()
    };
    let e = moist_air_enthalpy_values_stats(Units::Si, &t, &w, Store::default(), 0, &mut short)
        .unwrap_err();
    assert!(matches!(e, BatchError::Statistics(_)));
    let mut none = BulkStatistics::default();
    let mut small = [0.0; 3];
    let store = Store {
        out: Some(&mut small),
        status: None,
    };
    let e = moist_air_enthalpy_values_stats(Units::Si, &t, &w, store, 0, &mut none).unwrap_err();
    assert!(matches!(e, BatchError::LengthMismatch { .. }));
}
