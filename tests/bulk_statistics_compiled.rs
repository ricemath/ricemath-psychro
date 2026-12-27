//! Rust reference for the C#, Go and Java bulk statistics tests. Generated test data goes
//! under target/, never into the source fixtures. Run before the language tests in the gate.
use core::fmt::Write;
use ricemath_psychro::batch::bulk::{
    BulkStatistics, Groups, Histogram, LimitCount, RunningSummary,
};
use ricemath_psychro::batch::{self, Store, Units};

fn fields(s: &RunningSummary, text: &mut String) {
    let (min_row, min) = s.min().unwrap_or((0, f64::NAN));
    let (max_row, max) = s.max().unwrap_or((0, f64::NAN));
    write!(
        text,
        "\t{}\t{}\t{}\t{}\t{min}\t{min_row}\t{max}\t{max_row}",
        s.count(),
        s.failed(),
        s.mean().unwrap_or(f64::NAN),
        s.std_dev().unwrap_or(f64::NAN)
    )
    .unwrap();
}

#[test]
fn compiled_bindings_reference() {
    let names = [
        "moist_air_enthalpy",
        "t_dry_bulb_from_enthalpy_and_hum_ratio",
        "moist_air_volume",
        "moist_air_density",
        "dry_air_density",
        "hum_ratio_from_vap_pres",
    ];
    let mut text = String::new();
    for (k, name) in names.iter().enumerate() {
        for (unit, units) in [("si", Units::Si), ("ip", Units::Ip)] {
            for (n, failed) in [(0, false), (1, false), (8, true), (1000, false)] {
                reference_case(k, name, unit, units, n, failed, &mut text);
            }
        }
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bulk-reference.tsv"), text).unwrap();
}

fn reference_case(
    k: usize,
    name: &str,
    unit: &str,
    units: Units,
    n: i32,
    failed: bool,
    text: &mut String,
) {
    let a: Vec<_> = (0..n)
        .map(|i| {
            if failed || i % 7 == 3 {
                f64::NAN
            } else {
                f64::from(i % 45)
            }
        })
        .collect();
    let b: Vec<_> = (0..n)
        .map(|i| {
            if k >= 4 {
                101_325.0
            } else {
                0.002 + 0.00001 * f64::from(i % 100)
            }
        })
        .collect();
    let ids: Vec<_> = (0..n).map(|i| u32::try_from(i % 3).unwrap()).collect();
    let mut sum = RunningSummary::new();
    let mut limits = [LimitCount::new(50000.0)];
    let mut counts = [0; 10];
    let mut hist = Histogram::new(0.0, 100_000.0, &mut counts).unwrap();
    let mut groups = [RunningSummary::new(); 3];
    let mut stats = BulkStatistics {
        summary: Some(&mut sum),
        limits: &mut limits,
        histogram: Some(&mut hist),
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut groups,
        }),
    };
    run(k, units, &a, &b, &mut stats);
    write!(text, "{name}\t{unit}\t{n}\t{failed}").unwrap();
    fields(&sum, text);
    write!(text, "\t{}\t{}", limits[0].below, limits[0].at_or_above).unwrap();
    for c in hist.counts() {
        write!(text, "\t{c}").unwrap();
    }
    write!(text, "\t{}\t{}", hist.below(), hist.above()).unwrap();
    for g in &groups {
        fields(g, text);
    }
    text.push('\n');
}

fn run(k: usize, units: Units, a: &[f64], b: &[f64], stats: &mut BulkStatistics<'_, '_>) {
    let p = vec![101_325.0; a.len()];
    let call = match k {
        0 => batch::moist_air_enthalpy_values_stats(units, a, b, Store::default(), 0, stats),
        1 => batch::t_dry_bulb_from_enthalpy_and_hum_ratio_values_stats(
            units,
            a,
            b,
            Store::default(),
            0,
            stats,
        ),
        2 => batch::moist_air_volume_values_stats(units, a, b, &p, Store::default(), 0, stats),
        3 => batch::moist_air_density_values_stats(units, a, b, &p, Store::default(), 0, stats),
        4 => batch::dry_air_density_values_stats(units, a, b, Store::default(), 0, stats),
        _ => batch::hum_ratio_from_vap_pres_values_stats(units, a, b, Store::default(), 0, stats),
    };
    call.unwrap();
}
