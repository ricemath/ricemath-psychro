//! The active lane kernels give the bits of the scalar functions.
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;
use ricemath_psychro::batch::{self, Units};
use ricemath_psychro::{Error, ip, si};
use std::io::Write;

type Value = Result<f64, Error>;

struct Case {
    name: &'static str,
    args: &'static [&'static str],
    batch: fn(Units, [&[f64]; 3], &mut [Value]),
    scalar: [fn(f64, f64, f64) -> Value; 2],
}
macro_rules! cases {
    ($($name:ident($a:ident, $b:ident $(,$c:ident)?)),* $(,)?) => {
        [$(Case {
            name: stringify!($name), args: &[stringify!($a), stringify!($b) $(,stringify!($c))?],
            batch: |u, [$a, $b, _p], out| { $(let $c = _p;)? batch::$name(u, $a, $b $(,$c)?, out).unwrap() },
            scalar: [|$a, $b, _p| { $(let $c = _p;)? si::$name($a, $b $(,$c)?) },
                     |$a, $b, _p| { $(let $c = _p;)? ip::$name($a, $b $(,$c)?) }],
        }),*]
    };
}

/// Calls `f` for each batch function in each unit system.
fn each_case(mut f: impl FnMut(&Case, Units)) {
    let cases = cases!(
        moist_air_enthalpy(t_dry_bulb, hum_ratio),
        t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, hum_ratio),
        moist_air_volume(t_dry_bulb, hum_ratio, pressure),
        moist_air_density(t_dry_bulb, hum_ratio, pressure),
        dry_air_density(t_dry_bulb, pressure),
        hum_ratio_from_vap_pres(vap_pres, pressure)
    );
    for c in &cases {
        f(c, Units::Si);
        f(c, Units::Ip);
    }
}

fn verify(c: &Case, u: Units, [a, b, p]: [&[f64]; 3]) {
    let mut out = vec![Ok(-99.0); a.len()];
    (c.batch)(u, [a, b, p], &mut out);
    let scalar = c.scalar[usize::from(u == Units::Ip)];
    for (((&a, &b), &p), got) in a.iter().zip(b).zip(p).zip(out) {
        let (got, want) = (got.map(f64::to_bits), scalar(a, b, p).map(f64::to_bits));
        assert_eq!(got, want, "{} {a:e} {b:e} {p:e}", c.name);
    }
}

#[test]
#[cfg(all(feature = "simd", target_arch = "aarch64", target_feature = "neon"))]
fn neon_dispatch_matches_build_and_override() {
    // Given a NEON target, std alone permits the scalar environment override.
    let forced = cfg!(feature = "std")
        && std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL").is_some_and(|value| value == "scalar");
    let want = if forced { "scalar" } else { "aarch64 neon" };
    // When the selected kernel is queried, its name reflects that contract.
    assert_eq!(batch::batch_kernel(), want);
}

#[test]
fn dispatch_matches_scalar_functions() {
    writeln!(std::io::stdout(), "batch kernel: {}", batch::batch_kernel()).ok();
    // Given the default build, even without std, dispatch must stay scalar.
    #[cfg(not(feature = "simd"))]
    assert_eq!(batch::batch_kernel(), "scalar");
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    let avx2 = std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL").is_none_or(|v| v != "scalar")
        && std::is_x86_feature_detected!("avx2")
        && std::is_x86_feature_detected!("fma");
    #[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
    let avx2 = false;
    #[cfg(all(feature = "simd", target_arch = "aarch64", target_feature = "neon"))]
    let neon = std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL").is_none_or(|v| v != "scalar");
    #[cfg(not(all(feature = "simd", target_arch = "aarch64", target_feature = "neon")))]
    let neon = false;
    // Without `std` the build target decides, not the host.
    if cfg!(feature = "std") {
        let want = if avx2 {
            "x86-64-v3 avx2"
        } else if neon {
            "aarch64 neon"
        } else {
            "scalar"
        };
        assert_eq!(batch::batch_kernel(), want);
    }
    each_case(|c, u| {
        let variant = if u == Units::Si { "si" } else { "ip" };
        let mut cols = [Vec::new(), Vec::new(), Vec::new()];
        for (_, name, path) in common::fixture_files() {
            if name != c.name {
                continue;
            }
            for row in common::read_rows(&path) {
                if row["variant"] == variant {
                    let args = common::args_of(&row["inputs"]);
                    for (col, name) in cols.iter_mut().zip(c.args) {
                        col.push(args[*name]);
                    }
                }
            }
        }
        let [a, b, mut p] = cols;
        p.resize(a.len(), 1.0);
        assert!(!a.is_empty(), "{} {variant}", c.name);
        verify(c, u, [&a, &b, &p]);
    });
}

#[test]
fn odd_lane_counts() {
    each_case(|c, u| {
        for n in 1..=17 {
            // Every lane differs, so a lane written to the wrong place is seen.
            let lanes = |start: f64, step: f64| -> Vec<f64> {
                (0..n).map(|i| start + step * f64::from(i)).collect()
            };
            let (a, b) = (lanes(20.0, 1.0), lanes(0.001, 0.001));
            verify(c, u, [&a, &b, &lanes(101_325.0, -100.0)]);
        }
    });
}

#[test]
fn special_values() {
    let values = [-0.0, 0.0, 5e-324, f64::MIN_POSITIVE, 1e-300, f64::MAX];
    let near_floor = [9.999_999e-8, 1e-7, 1.000_001e-7];
    let usual = [0.01, 1.0, 20.0, 101_325.0, 1e300];
    let values: Vec<f64> = [&values[..], &near_floor, &usual].concat();
    let n = values.len();
    let [a, b, p] = [1, n, n * n]
        .map(|stride| -> Vec<f64> { (0..n * n * n).map(|i| values[i / stride % n]).collect() });
    each_case(|c, u| verify(c, u, [&a, &b, &p]));
}

#[cfg(all(feature = "simd", feature = "std"))]
fn batch_bits() -> Vec<u8> {
    let mut bits = Vec::new();
    each_case(|c, u| {
        // Include SIMD tails, chunk boundaries, floors, signed zero and lane errors.
        for n in [0, 1, 3, 4, 17, 63, 64, 65, 129] {
            let values = [
                -0.0,
                0.0,
                1e-8,
                1e-7,
                0.01,
                20.0,
                50_000.0,
                f64::MIN_POSITIVE,
                f64::INFINITY,
                f64::NAN,
            ];
            let a: Vec<_> = (0..n).map(|i| values[i % values.len()]).collect();
            let b: Vec<_> = (0..n).map(|i| values[(i + 3) % values.len()]).collect();
            let pressures = [101_325.0, 14.696, 0.0, -1.0, f64::INFINITY, f64::NAN];
            let p: Vec<_> = (0..n).map(|i| pressures[i % pressures.len()]).collect();
            let mut out = vec![Ok(0.0); n];
            (c.batch)(u, [&a, &b, &p], &mut out);
            for value in out {
                writeln!(bits, "{:?}", value.map(f64::to_bits)).unwrap();
            }
        }
    });
    bits
}

#[test]
#[cfg(all(feature = "simd", feature = "std"))]
fn simd_and_forced_scalar_are_bit_equal() {
    const CHILD: &str = "RICEMATH_PSYCHRO_BITS_CHILD";
    if std::env::var_os(CHILD).is_some() {
        if std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL").is_some() {
            assert_eq!(batch::batch_kernel(), "scalar");
        }
        std::io::stdout().write_all(&batch_bits()).unwrap();
        return;
    }
    // Given independent dispatch caches, when both paths run the same inputs,
    // then every batch result (including errors) has identical bits.
    let run = |scalar| {
        let exe = std::env::current_exe().unwrap();
        // Cross-target children need the same runner and sysroot as their parent.
        let runner = if cfg!(target_arch = "aarch64") {
            std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER").unwrap_or_default()
        } else {
            String::new()
        };
        let mut parts = runner.split_whitespace();
        let mut command = if let Some(runner) = parts.next() {
            let mut command = std::process::Command::new(runner);
            command.args(parts).arg(exe);
            command
        } else {
            std::process::Command::new(exe)
        };
        command.args([
            "--exact",
            "simd_and_forced_scalar_are_bit_equal",
            "--nocapture",
            "--quiet",
        ]);
        command.env(CHILD, "1");
        if scalar {
            command.env("RICEMATH_PSYCHRO_BATCH_KERNEL", "scalar");
        } else {
            command.env_remove("RICEMATH_PSYCHRO_BATCH_KERNEL");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("Ok(") || line.starts_with("Err("))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let scalar = run(true);
    assert_ne!(scalar, Vec::<String>::new());
    assert_eq!(scalar, run(false));
}
