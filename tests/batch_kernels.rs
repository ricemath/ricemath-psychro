//! The active lane kernels give the bits of the scalar functions.
#[expect(
    dead_code,
    reason = "shared fixture helpers are partially used by this target"
)]
mod common;
use ricemath_psychro::batch::{self, Units};
use ricemath_psychro::{Error, ip, si};
use std::io::Write;

type Value = Result<f64, Error>;

#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    args: &'static [&'static str],
    batch: fn(Units, [&[f64]; 3], &mut [Value]),
    scalar: [fn(f64, f64, f64) -> Value; 2],
}
macro_rules! cases {
    ($($name:ident($a:ident, $b:ident $(,$c:ident)?)),* $(,)?) => {
        fn cases() -> impl Iterator<Item = (Case, Units)> { [$(Case {
            name: stringify!($name), args: &[stringify!($a), stringify!($b) $(,stringify!($c))?],
            batch: |u, [$a, $b, _p], out| { $(let $c = _p;)? batch::$name(u, $a, $b $(,$c)?, out).unwrap() },
            scalar: [|$a, $b, _p| { $(let $c = _p;)? si::$name($a, $b $(,$c)?) },
                     |$a, $b, _p| { $(let $c = _p;)? ip::$name($a, $b $(,$c)?) }],
        }),*].into_iter().flat_map(|c| [(c, Units::Si), (c, Units::Ip)]) }
    };
}
cases!(
    moist_air_enthalpy(t_dry_bulb, hum_ratio),
    t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio),
    moist_air_volume(t_dry_bulb, hum_ratio, pressure),
    moist_air_density(t_dry_bulb, hum_ratio, pressure),
    dry_air_density(t_dry_bulb, pressure),
    hum_ratio_from_vap_pres(vap_pres, pressure)
);

fn verify(c: &Case, u: Units, [a, b, p]: [&[f64]; 3]) {
    let mut out = vec![Ok(-99.0); a.len()];
    (c.batch)(u, [a, b, p], &mut out);
    let scalar = c.scalar[usize::from(u == Units::Ip)];
    for (((&a, &b), &p), got) in a.iter().zip(b).zip(p).zip(out) {
        match (got, scalar(a, b, p)) {
            (Ok(x), Ok(y)) => assert_eq!(x.to_bits(), y.to_bits(), "{} {a:e} {b:e} {p:e}", c.name),
            (x, y) => assert_eq!(x, y, "{} {a:e} {b:e} {p:e}", c.name),
        }
    }
}

/// The kernel name that this build, this host and the environment must give.
fn expected_kernel() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    {
        let avx2 = if cfg!(feature = "std") {
            std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL").is_none_or(|v| v != "scalar")
                && std::is_x86_feature_detected!("avx2")
                && std::is_x86_feature_detected!("fma")
        } else {
            cfg!(target_feature = "avx2")
        };
        if avx2 {
            return "x86-64-v3 avx2";
        }
    }
    "scalar"
}

#[test]
fn dispatch_matches_scalar_functions() {
    let line = format!("batch kernel: {}\n", batch::batch_kernel());
    std::io::stdout().write_all(line.as_bytes()).ok();
    assert_eq!(batch::batch_kernel(), expected_kernel());
    for (c, u) in cases() {
        let variant = if u == Units::Si { "si" } else { "ip" };
        let mut cols = [Vec::new(), Vec::new(), Vec::new()];
        for (_, _, path) in common::fixture_files()
            .into_iter()
            .filter(|(_, name, _)| name == c.name)
        {
            for row in common::read_rows(&path) {
                if row["variant"] != variant {
                    continue;
                }
                let args = common::args_of(&row["inputs"]);
                for (col, name) in cols.iter_mut().zip(c.args) {
                    col.push(args[*name]);
                }
            }
        }
        let [a, b, mut p] = cols;
        p.resize(a.len(), 1.0);
        assert!(!a.is_empty(), "{} {variant}", c.name);
        verify(&c, u, [&a, &b, &p]);
    }
}

#[test]
fn odd_lane_counts() {
    for (c, u) in cases() {
        for n in 1..=17_u32 {
            // Every lane differs, so a lane written to the wrong place is seen.
            let step = |i: u32| f64::from(i);
            let a: Vec<f64> = (0..n).map(|i| 20.0 + step(i)).collect();
            let b: Vec<f64> = (0..n).map(|i| 0.001 * step(i + 1)).collect();
            let p: Vec<f64> = (0..n).map(|i| 101_325.0 - 100.0 * step(i)).collect();
            verify(&c, u, [&a, &b, &p]);
        }
    }
}

#[test]
fn special_values() {
    let values = [
        -0.0,
        0.0,
        5e-324,
        f64::MIN_POSITIVE,
        9.999_999e-8,
        1e-7,
        1.000_001e-7,
        1e-300,
        0.01,
        1.0,
        20.0,
        101_325.0,
        1e300,
        f64::MAX,
    ];
    let mut cols = [Vec::new(), Vec::new(), Vec::new()];
    for a in values {
        for b in values {
            for p in values {
                for (col, v) in cols.iter_mut().zip([a, b, p]) {
                    col.push(v);
                }
            }
        }
    }
    let [a, b, p] = cols;
    for (c, u) in cases() {
        verify(&c, u, [&a, &b, &p]);
    }
}
