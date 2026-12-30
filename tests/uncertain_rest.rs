// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Monte Carlo test with a fixed seed for each generated form.
use ricemath_psychro::uncertain::Measured;

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}

/// Compares each standard deviation with the spread of 4000 samples; 5 % is more than four times
/// the error of the sample.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        let off = (got[j].1 - spread).abs();
        assert!(
            off <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn heat_index_f_or_air_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::heat_index_f_or_air_u(m(95.0, 0.3), m(0.6, 0.003))
        .unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_psychro::comfort::heat_index_f_or_air(*a0, *a1).unwrap()];
    check(
        "heat_index_f_or_air",
        [95.0, 0.6],
        [0.3, 0.003],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn heat_index_c_or_air_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::heat_index_c_or_air_u(m(32.0, 0.2), m(0.6, 0.003))
        .unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_psychro::comfort::heat_index_c_or_air(*a0, *a1).unwrap()];
    check(
        "heat_index_c_or_air",
        [32.0, 0.6],
        [0.2, 0.003],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn wind_chill_f_or_air_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::wind_chill_f_or_air_u(m(20.0, 0.2), m(15.0, 0.3))
        .unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_psychro::comfort::wind_chill_f_or_air(*a0, *a1).unwrap()];
    check(
        "wind_chill_f_or_air",
        [20.0, 15.0],
        [0.2, 0.3],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn wind_chill_c_or_air_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::wind_chill_c_or_air_u(m(-5.0, 0.2), m(30.0, 0.5))
        .unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_psychro::comfort::wind_chill_c_or_air(*a0, *a1).unwrap()];
    check(
        "wind_chill_c_or_air",
        [-5.0, 30.0],
        [0.2, 0.5],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn mix_fraction_for_temperature_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::mix_fraction_for_temperature_u(
        m(30.0, 0.1),
        m(0.012, 0.00005),
        m(10.0, 0.1),
        m(0.004, 0.00005),
        m(20.0, 0.1),
        m(101_325.0, 0.0),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4, a5]: &[f64; 6]| {
        [
            ricemath_psychro::process::mix_fraction_for_temperature(*a0, *a1, *a2, *a3, *a4, *a5)
                .unwrap(),
        ]
    };
    check(
        "mix_fraction_for_temperature",
        [30.0, 0.012, 10.0, 0.004, 20.0, 101_325.0],
        [0.1, 0.00005, 0.1, 0.00005, 0.1, 0.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn mix_fraction_for_humidity_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::mix_fraction_for_humidity_u(
        m(0.010, 0.00003),
        m(0.004, 0.00002),
        m(0.008, 0.00003),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_psychro::process::mix_fraction_for_humidity(*a0, *a1, *a2).unwrap()]
    };
    check(
        "mix_fraction_for_humidity",
        [0.010, 0.004, 0.008],
        [0.00003, 0.00002, 0.00003],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn sensible_heat_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::sensible_heat_u(
        m(1.0, 0.005),
        m(10.0, 0.1),
        m(20.0, 0.1),
        m(0.005, 0.00002),
        m(101_325.0, 0.0),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        [ricemath_psychro::process::sensible_heat(*a0, *a1, *a2, *a3, *a4).unwrap()]
    };
    check(
        "sensible_heat",
        [1.0, 10.0, 20.0, 0.005, 101_325.0],
        [0.005, 0.1, 0.1, 0.00002, 0.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn bypass_factor_of_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::bypass_factor_of_u(
        m(80_000.0, 200.0),
        m(40_000.0, 200.0),
        m(30_000.0, 200.0),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_psychro::process::bypass_factor_of(*a0, *a1, *a2).unwrap()]
    };
    check(
        "bypass_factor_of",
        [80_000.0, 40_000.0, 30_000.0],
        [200.0, 200.0, 200.0],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn dry_air_mass_flow_u_agrees_with_monte_carlo() {
    let r = ricemath_psychro::uncertain_rest::dry_air_mass_flow_u(
        m(1.0, 0.005),
        m(20.0, 0.1),
        m(0.005, 0.00002),
        m(101_325.0, 0.0),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_psychro::process::dry_air_mass_flow(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "dry_air_mass_flow",
        [1.0, 20.0, 0.005, 101_325.0],
        [0.005, 0.1, 0.00002, 0.0],
        f,
        [(r.value, r.std_dev)],
    );
}
