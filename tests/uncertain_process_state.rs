//! Monte Carlo test (fixed seed) of the `_u` forms that return a process state.
use ricemath_psychro::process::{self, ProcessState};
use ricemath_psychro::{Measured, Uncertain};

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

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

fn fields(s: ProcessState) -> [f64; 4] {
    [s.t_dry_bulb, s.hum_ratio, s.enthalpy, s.rel_hum]
}

fn check<const N: usize>(
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> ProcessState,
    got: [Uncertain<f64>; 4],
) {
    let mut random = Random(20_261_226);
    let centre = fields(f(&x));
    let (mut sum, mut square) = ([0.0; 4], [0.0; 4]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in fields(f(&y)).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..4 {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].value.to_bits(), centre[j].to_bits(), "value {j}");
        assert!(
            (got[j].std_dev - spread).abs() <= 0.05 * spread + 1e-300,
            "field {j}: {} and {spread}",
            got[j].std_dev
        );
    }
}

fn array(r: process::ProcessStateU) -> [Uncertain<f64>; 4] {
    [r.t_dry_bulb, r.hum_ratio, r.enthalpy, r.rel_hum]
}

#[test]
fn humidify_steam_u_agrees_with_monte_carlo() {
    let p = 101_325.0;
    let r = process::humidify_steam_u(
        m(1.0, 0.005),
        m(20.0, 0.1),
        m(0.005, 0.00002),
        m(0.002, 0.00001),
        m(2.676e6, 5000.0),
        p,
    )
    .unwrap();
    let f = |[a, b, c, d, e]: &[f64; 5]| process::humidify_steam(*a, *b, *c, *d, *e, p).unwrap();
    check(
        [1.0, 20.0, 0.005, 0.002, 2.676e6],
        [0.005, 0.1, 0.00002, 0.00001, 5000.0],
        f,
        array(r),
    );
}

#[test]
fn humidify_adiabatic_u_agrees_with_monte_carlo() {
    let p = 101_325.0;
    let r =
        process::humidify_adiabatic_u(m(35.0, 0.1), m(0.010, 0.0001), m(0.8, 0.005), p).unwrap();
    let f = |[a, b, c]: &[f64; 3]| process::humidify_adiabatic(*a, *b, *c, p).unwrap();
    check([35.0, 0.010, 0.8], [0.1, 0.0001, 0.005], f, array(r));
}

#[test]
fn coil_bypass_u_agrees_with_monte_carlo() {
    let p = 101_325.0;
    let r = process::coil_bypass_u(
        m(28.0, 0.1),
        m(0.012, 0.0001),
        m(8.0, 0.1),
        m(0.2, 0.005),
        p,
    )
    .unwrap();
    let f = |[a, b, c, d]: &[f64; 4]| process::coil_bypass(*a, *b, *c, *d, p).unwrap();
    check(
        [28.0, 0.012, 8.0, 0.2],
        [0.1, 0.0001, 0.1, 0.005],
        f,
        array(r),
    );
}
