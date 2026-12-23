//! Batch lanes preserve the scalar contract, including error precedence.
mod common;
#[path = "common/contract.rs"]
mod helper_contract;
use ricemath_psychro::batch::{self, BatchError, Units};
use ricemath_psychro::{Error, ip, si};
type Value = Result<f64, Error>;
type Batch = fn(Units, &[f64], &[f64], &[f64], &mut [Value]) -> Result<(), BatchError>;
type Values = fn(Units, &[f64], &[f64], &[f64], &mut [f64], &mut [i32]) -> Result<(), BatchError>;
type Scalar = fn(f64, f64, f64) -> Value;
#[derive(Clone, Copy)]
struct Case {
    name: &'static str,
    args: &'static [&'static str],
    batch: Batch,
    values: Values,
    scalar: [Scalar; 2],
}
macro_rules! cases {
    ($($name:ident, $values:ident($a:ident, $b:ident $(,$c:ident)?)),* $(,)?) => {
        fn cases() -> impl Iterator<Item = (Case, Units)> { vec![$(Case {
            name: stringify!($name), args: &[stringify!($a), stringify!($b) $(,stringify!($c))?],
            batch: |u, $a, $b, _p, out| { $(let $c = _p;)? batch::$name(u, $a, $b $(,$c)?, out) },
            values: |u, $a, $b, _p, out, status| { $(let $c = _p;)? batch::$values(u, $a, $b $(,$c)?, out, status) },
            scalar: [|$a, $b, _p| { $(let $c = _p;)? si::$name($a, $b $(,$c)?) },
                     |$a, $b, _p| { $(let $c = _p;)? ip::$name($a, $b $(,$c)?) }],
        }),*].into_iter().flat_map(|c| [(c, Units::Si), (c, Units::Ip)]) }
    };
}
cases!(
    moist_air_enthalpy,
    moist_air_enthalpy_values(t_dry_bulb, hum_ratio),
    t_dry_bulb_from_enthalpy_and_hum_ratio,
    t_dry_bulb_from_enthalpy_and_hum_ratio_values(enthalpy, hum_ratio),
    moist_air_volume,
    moist_air_volume_values(t_dry_bulb, hum_ratio, pressure),
    moist_air_density,
    moist_air_density_values(t_dry_bulb, hum_ratio, pressure),
    dry_air_density,
    dry_air_density_values(t_dry_bulb, pressure),
    hum_ratio_from_vap_pres,
    hum_ratio_from_vap_pres_values(vap_pres, pressure)
);
fn same(x: Value, y: Value) {
    match (x, y) {
        (Ok(x), Ok(y)) => assert_eq!(x.to_bits(), y.to_bits()),
        (x, y) => assert_eq!(x, y),
    }
}
fn verify(c: &Case, u: Units, a: &[f64], b: &[f64], p: &[f64]) {
    let mut out = vec![Ok(-99.0); a.len()];
    (c.batch)(u, a, b, p, &mut out).unwrap();
    let mut values = vec![0.0; a.len()];
    let mut status = vec![-1; a.len()];
    (c.values)(u, a, b, p, &mut values, &mut status).unwrap();
    for ((old, value), code) in out.iter().zip(values).zip(status) {
        match old {
            Ok(expected) => {
                assert_eq!(value.to_bits(), expected.to_bits());
                assert_eq!(code, 0);
            }
            Err(error) => {
                assert!(value.is_nan());
                let kind = match error.kind() {
                    ricemath_psychro::ErrorKind::OutOfRange => 1,
                    ricemath_psychro::ErrorKind::InconsistentInputs => 2,
                    ricemath_psychro::ErrorKind::NoConvergence => 3,
                    _ => 4,
                };
                let position = c
                    .args
                    .iter()
                    .position(|name| *name == error.input())
                    .map_or(0, |i| i + 1);
                assert_eq!(code, kind + 256 * i32::try_from(position).unwrap());
            }
        }
    }
    let scalar = c.scalar[usize::from(u == Units::Ip)];
    for (((&a, &b), &p), result) in a.iter().zip(b).zip(p).zip(out) {
        same(result, scalar(a, b, p));
    }
}
#[test]
fn fixture_lanes_equal_scalar() {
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
                for (col, name) in cols.iter_mut().zip(c.args.iter()) {
                    col.push(args[*name]);
                }
            }
        }
        let [a, b, mut p] = cols;
        if c.args.len() == 2 {
            p.resize(a.len(), 1.0);
        }
        assert!(!a.is_empty(), "{} {variant}", c.name);
        verify(&c, u, &a, &b, &p);
    }
}
#[test]
fn chunk_edges() {
    for (c, u) in cases() {
        for n in [0, 1, 63, 64, 65, 200] {
            verify(&c, u, &vec![20.0; n], &vec![0.01; n], &vec![101_325.0; n]);
        }
    }
}
#[test]
fn edge_lanes() {
    let edges = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
    ]
    .into_iter()
    .chain([
        -1.0, -0.0, 0.0, 1e-8, 1e-7, -273.15, -274.0, -459.67, -460.0, 1.0, 2.0,
    ]);
    for (c, u) in cases() {
        let mut lanes = [Vec::new(), Vec::new(), Vec::new()];
        for a in edges.clone() {
            for b in edges.clone() {
                for p in edges.clone() {
                    for (col, value) in lanes.iter_mut().zip([a, b, p]) {
                        col.push(value);
                    }
                }
            }
        }
        let [a, b, p] = lanes;
        verify(&c, u, &a, &b, &p);
    }
}
#[test]
fn length_mismatch() {
    for (c, u) in cases() {
        for argument in 1..=c.args.len() {
            for found in [1, 3] {
                let mut cols = [vec![20.0; 2], vec![0.01; 2], vec![101_325.0; 2]];
                if argument < c.args.len() {
                    cols[argument].resize(found, 1.0);
                }
                let mut out = vec![Ok(-99.0); if argument == c.args.len() { found } else { 2 }];
                let [a, b, p] = cols;
                assert_eq!(
                    (c.batch)(u, &a, &b, &p, &mut out),
                    Err(BatchError::LengthMismatch {
                        argument: c.args.get(argument).copied().unwrap_or("out"),
                        expected: 2,
                        found
                    })
                );
                assert_eq!(out, vec![Ok(-99.0); out.len()]);
            }
        }
    }
}
#[test]
fn kernel_name() {
    assert_eq!(batch::BATCH_CHUNK, 64);
    // Given no SIMD feature, querying dispatch always reports the scalar kernel.
    #[cfg(not(feature = "simd"))]
    assert_eq!(batch::batch_kernel(), "scalar");
}

#[test]
fn value_status_shape_errors_do_not_write() {
    // Given unequal output lengths, when a plain batch runs, then both outputs stay intact.
    for (c, u) in cases() {
        let mut values = [99.0];
        let mut status = [77, 88];
        let result = (c.values)(u, &[20.0], &[0.01], &[101_325.0], &mut values, &mut status);
        assert!(matches!(
            result,
            Err(BatchError::LengthMismatch {
                argument: "status",
                ..
            })
        ));
        assert_eq!(values, [99.0]);
        assert_eq!(status, [77, 88]);
    }
}

#[test]
fn documented_value_status_example() {
    // Given the documented SI example, when evaluated, then the printed values match every page.
    let (mut out, mut status) = ([0.0; 2], [-1; 2]);
    batch::moist_air_enthalpy_values(
        Units::Si,
        &[20.0, f64::NAN],
        &[0.01, 0.01],
        &mut out,
        &mut status,
    )
    .unwrap();
    let printed = format!(
        "{:.2} {}\n{} {}",
        out[0],
        status[0],
        out[1].is_nan(),
        status[1]
    );
    assert_eq!(printed, "45502.00 0\ntrue 260");
    for page in [
        "README.md",
        "docs/c-api.md",
        "docs/python.md",
        "docs/python-notes.md",
        "python/README.md",
    ] {
        let text = std::fs::read_to_string(page).unwrap();
        assert!(text.contains(&format!("```text\n{printed}\n```")), "{page}");
    }
}
