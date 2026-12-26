//! The `Measured` type is the shared type of `ricemath-core`: it goes into a `_u` function with no
//! conversion, and `from_fraction` gives an input with no uncertainty.

use ricemath_psychro::{Fraction, UncertainError, si};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let t = num_core::measured::Measured::new(25.0_f64, 0.2).unwrap();
    let rh = num_core::measured::Measured::new(0.5_f64, 0.02).unwrap();
    let pw = si::vap_pres_from_rel_hum_u(t, rh).unwrap();
    assert_eq!(
        pw.value.to_bits(),
        si::vap_pres_from_rel_hum(25.0, 0.5).unwrap().to_bits()
    );
    assert!(pw.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_an_input_with_no_uncertainty() {
    let m =
        num_core::measured::Measured::<f64>::from_fraction(Fraction::new(1, 2).unwrap()).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    let rh =
        ricemath_psychro::Measured::<f64>::from_fraction(Fraction::new(1, 2).unwrap()).unwrap();
    let t = ricemath_psychro::Measured::exact(25.0_f64);
    let pw = si::vap_pres_from_rel_hum_u(t, rh).unwrap();
    assert_eq!(pw.std_dev, 0.0);
}

fn convert(sd: f64) -> Result<(), UncertainError> {
    ricemath_psychro::Measured::new(1.0, sd)?;
    Ok(())
}

#[test]
fn bad_std_dev_text_is_the_same_as_before() {
    let e = convert(-1.0).unwrap_err();
    assert_eq!(e, UncertainError::BadStdDev { input: "" });
    assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
}
