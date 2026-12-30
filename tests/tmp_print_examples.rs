//! Temporary.
use ricemath_psychro::si;
use ricemath_psychro::uncertain::Measured;
#[test]
fn print_examples() {
    println!("F64 {:?}", si::dry_air_density(25.0, 101_325.0));
    println!("F32 {:?}", si::dry_air_density_f32(25.0_f32, 101_325.0_f32));
    println!("RATIO {:?}", si::dry_air_density_ratio(25_i64, 101_325_i64));
    println!(
        "RATIO2 {:?}",
        si::dry_air_density_ratio((1, 2), 101_325_i64)
    );
    println!(
        "U {:?}",
        si::sat_vap_pres_u(Measured::new(25.0, 0.1).unwrap()).map(|m| m.value)
    );
}
