use ricemath_psychro::{ip, si};
#[test]
fn probe() {
    for (a, b, c) in [(si::sat_vap_pres(-100.0), si::sat_vap_pres(200.0), 0), (ip::sat_vap_pres(-148.0), ip::sat_vap_pres(392.0), 1)] {
        println!("PROBE {c} {:e} {:e} {:?} {:?}", a.unwrap(), b.unwrap(), a.unwrap().to_bits(), b.unwrap().to_bits());
    }
}
