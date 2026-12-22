//! scratch
use ricemath_psychro::si;
#[test]
fn dbg() {
    println!("{:?}", si::t_dew_point_from_hum_ratio_propagate(&[-5.0, 0.002, 101325.0], &[0.005, 2e-6, 101.0], None));
    println!("{:?}", si::t_dew_point_from_hum_ratio(-5.0, 0.002, 101325.0));
}
