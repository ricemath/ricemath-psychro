use core::fmt::Write;
use ricemath_psychro::batch::bulk::{BulkStatistics, Histogram, LimitCount, RunningSummary};
use ricemath_psychro::batch::{Store, Units, moist_air_enthalpy_values_stats};

/// One week of hourly air states; returns the text that the guide shows.
pub(crate) fn guide_output() -> Result<String, String> {
    let hours: Vec<f64> = (0..168).map(f64::from).collect();
    // Dry bulb rises from 10 degC to 30 degC and falls back each day; row 5 is a lost reading.
    let mut t_dry_bulb: Vec<f64> = hours
        .iter()
        .map(|h| 10.0 + (h % 24.0 - 12.0).abs().mul_add(-5.0 / 3.0, 20.0))
        .collect();
    t_dry_bulb[5] = f64::NAN;
    let hum_ratio = vec![0.010; 168];

    let mut summary = RunningSummary::new();
    let mut limits = [LimitCount::new(50_000.0)]; // J/kg dry air
    let mut bins = [0_u64; 8];
    let mut histogram = Histogram::new(20_000.0, 80_000.0, &mut bins).map_err(|e| format!("{e:?}"))?;
    let mut stats = BulkStatistics {
        summary: Some(&mut summary),
        limits: &mut limits,
        histogram: Some(&mut histogram),
        groups: None,
    };
    // No result column is stored: Store::default() asks for the statistics only.
    moist_air_enthalpy_values_stats(
        Units::Si,
        &t_dry_bulb,
        &hum_ratio,
        Store::default(),
        0,
        &mut stats,
    )
    .map_err(|e| format!("{e}"))?;

    let mut text = String::new();
    let _ = writeln!(
        text,
        "good rows: {}, failed rows: {}",
        summary.count(),
        summary.failed()
    );
    let _ = writeln!(
        text,
        "hours at or above the limit: {}",
        limits[0].at_or_above
    );
    if let (Some((row, value)), Some(mean)) = (summary.max(), summary.mean()) {
        let _ = writeln!(
            text,
            "largest: {value:.0} J/kg in row {row}; mean: {mean:.0} J/kg"
        );
    }
    if let Some((low, high)) = histogram.quantile_bounds(0.5) {
        let _ = writeln!(text, "median is between {low:.0} and {high:.0} J/kg");
    }
    Ok(text)
}
