//! Time per call of the plain scalar functions `si::sat_vap_pres` and `si::calc_from_rel_hum`.
//!
//! Run from the repository root: `cargo bench --offline --locked --bench plain_calls`.
//! Add `-- --quick` for a short run. The method is written in `docs/benchmarks.md`.
use core::error::Error as StdError;
use core::hint::black_box;
use ricemath_psychro::si;
use std::io::{self, Write};
use std::time::Instant;

type Fallible<T> = Result<T, Box<dyn StdError>>;

const RUNS: usize = 7;

/// Median nanoseconds per call over `RUNS` runs of `calls` calls each.
/// The temperature of call k is `-20 + 60 * (k % 1000) / 1000` degC, so the compiler cannot
/// fold the call away and the inputs stay in the normal range.
fn median_ns(calls: u32, call: impl Fn(f64) -> Fallible<f64>) -> Fallible<f64> {
    let mut runs = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let mut sink = 0.0_f64;
        let start = Instant::now();
        for k in 0..calls {
            let t = -20.0 + 60.0 * f64::from(k % 1000) / 1000.0;
            sink += call(black_box(t))?;
        }
        let elapsed = start.elapsed().as_secs_f64();
        black_box(sink);
        runs.push(elapsed * 1e9 / f64::from(calls));
    }
    runs.sort_by(f64::total_cmp);
    runs.get(RUNS / 2).copied().ok_or_else(|| "no run".into())
}

fn main() -> Fallible<()> {
    let quick = std::env::args().any(|a| a == "--quick");
    let calls = if quick { 20_000 } else { 2_000_000 };
    let sat = median_ns(calls, |t| Ok(si::sat_vap_pres(t)?))?;
    let calc = median_ns(calls, |t| {
        let air = si::calc_from_rel_hum(t, black_box(0.5), black_box(101_325.0))?;
        Ok(air.hum_ratio)
    })?;
    let mut out = io::stdout().lock();
    writeln!(
        out,
        "sat_vap_pres: {sat:.1} ns per call (median of {RUNS} runs of {calls} calls)"
    )?;
    writeln!(
        out,
        "calc_from_rel_hum: {calc:.1} ns per call (median of {RUNS} runs of {calls} calls)"
    )?;
    Ok(())
}
