//! Regression for finding F6: the temperature offsets follow the decimal constant near zero.
use ricemath_psychro::{ip, si};

#[test]
fn offset_conversion_near_zero_keeps_the_decimal_remainder() {
    // The binary -273.15 is not the decimal -273.15, so the sum is a small nonzero number.
    let k = si::t_kelvin_from_t_celsius(-273.15).expect("finite");
    assert!(k != 0.0 && k.abs() < 1e-12, "{k}");
    let r = ip::t_rankine_from_t_fahrenheit(-459.67).expect("finite");
    assert!(r != 0.0 && r.abs() < 1e-12, "{r}");
    // Away from zero the result is unchanged.
    assert_eq!(si::t_kelvin_from_t_celsius(25.0).expect("finite"), 298.15);
}
