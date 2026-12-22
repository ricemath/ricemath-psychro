//! The dew point on the ice side of the triple point keeps its derivative with the humidity ratio.
use ricemath_psychro::si;

#[test]
fn dew_point_on_the_ice_side_has_the_implicit_derivative() -> Result<(), String> {
    let p = si::t_dew_point_from_hum_ratio_propagate(
        &[-5.0, 0.002, 101_325.0],
        &[0.005, 2e-6, 101.0],
        None,
    )
    .map_err(|e| e.to_string())?;
    assert_eq!(
        p.output.value,
        si::t_dew_point_from_hum_ratio(-5.0, 0.002, 101_325.0).map_err(|e| e.to_string())?
    );
    assert_eq!(p.gradient[0], 0.0);
    let h = 1e-9;
    let fd = (si::t_dew_point_from_hum_ratio(-5.0, 0.002 + h, 101_325.0)
        .map_err(|e| e.to_string())?
        - si::t_dew_point_from_hum_ratio(-5.0, 0.002 - h, 101_325.0).map_err(|e| e.to_string())?)
        / (2.0 * h);
    assert!((p.gradient[1] - fd).abs() < 1e-5 * fd.abs());
    Ok(())
}
