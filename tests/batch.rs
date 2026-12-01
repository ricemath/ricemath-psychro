//! Batch lanes preserve the scalar contract, including error precedence.
#[expect(
    dead_code,
    reason = "shared fixture helpers are partially used by this target"
)]
mod common;
use ricemath_psychro::{
    Error,
    batch::{self, BatchError, Units},
    ip, si,
};
type Value = Result<f64, Error>;
type Batch = fn(Units, &[f64], &[f64], &[f64], &mut [Value]) -> Result<(), BatchError>;
type Scalar = fn(f64, f64, f64) -> Value;
struct Case {
    name: &'static str,
    args: &'static [&'static str],
    batch: Batch,
    scalar: [Scalar; 2],
}
macro_rules! cases {
    ($($name:ident($a:ident, $b:ident $(,$c:ident)?)),* $(,)?) => {
        fn cases() -> Vec<Case> { vec![$(Case {
            name: stringify!($name), args: &[stringify!($a), stringify!($b) $(,stringify!($c))?],
            batch: |u, $a, $b, _p, out| { $(let $c = _p;)? batch::$name(u, $a, $b $(,$c)?, out) },
            scalar: [|$a, $b, _p| { $(let $c = _p;)? si::$name($a, $b $(,$c)?) },
                     |$a, $b, _p| { $(let $c = _p;)? ip::$name($a, $b $(,$c)?) }],
        }),*] }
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
fn same(x: Value, y: Value) {
    match (x, y) {
        (Ok(x), Ok(y)) => assert_eq!(x.to_bits(), y.to_bits()),
        (x, y) => assert_eq!(x, y),
    }
}
fn verify(c: &Case, u: Units, a: &[f64], b: &[f64], p: &[f64]) {
    let mut out = vec![Ok(-99.0); a.len()];
    (c.batch)(u, a, b, p, &mut out).unwrap();
    let scalar = c.scalar[usize::from(u == Units::Ip)];
    for (((&a, &b), &p), result) in a.iter().zip(b).zip(p).zip(out) {
        same(result, scalar(a, b, p));
    }
}
#[test]
fn fixture_lanes_equal_scalar() {
    for c in cases() {
        for (u, variant) in [(Units::Si, "si"), (Units::Ip, "ip")] {
            let mut cols = [Vec::new(), Vec::new(), Vec::new()];
            for (_, name, path) in common::fixture_files() {
                if name != c.name {
                    continue;
                }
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
}
#[test]
fn chunk_edges() {
    for c in cases() {
        for u in [Units::Si, Units::Ip] {
            for n in [0, 1, 63, 64, 65, 200] {
                verify(&c, u, &vec![20.0; n], &vec![0.01; n], &vec![101_325.0; n]);
            }
        }
    }
}
#[test]
fn edge_lanes() {
    let edges = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        -1.0,
        -0.0,
        0.0,
        1e-8,
        1e-7,
        -273.15,
        -274.0,
        -459.67,
        -460.0,
        1.0,
        2.0,
        f64::MAX,
        f64::MIN_POSITIVE,
        f64::from_bits(1),
    ];
    for c in cases() {
        for u in [Units::Si, Units::Ip] {
            let mut lanes = [Vec::new(), Vec::new(), Vec::new()];
            for &a in &edges {
                for &b in &edges {
                    for &p in &edges {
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
}
#[test]
fn length_mismatch() {
    for c in cases() {
        for u in [Units::Si, Units::Ip] {
            for argument in 1..=c.args.len() {
                for found in [1, 3] {
                    let mut cols = [vec![20.0; 2], vec![0.01; 2], vec![101_325.0; 2]];
                    if argument < c.args.len() {
                        cols[argument].resize(found, 1.0);
                    }
                    let mut out = vec![Ok(-99.0); if argument == c.args.len() { found } else { 2 }];
                    let before = out.clone();
                    let [a, b, p] = cols;
                    assert_eq!(
                        (c.batch)(u, &a, &b, &p, &mut out),
                        Err(BatchError::LengthMismatch {
                            argument: if argument == c.args.len() {
                                "out"
                            } else {
                                c.args[argument]
                            },
                            expected: 2,
                            found
                        })
                    );
                    assert_eq!(out, before);
                }
            }
        }
    }
}
#[test]
fn kernel_name() {
    assert_eq!(batch::batch_kernel(), "scalar");
    assert_eq!(batch::BATCH_CHUNK, 64);
}
