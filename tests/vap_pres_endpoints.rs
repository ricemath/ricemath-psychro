//! Given independent 50-digit endpoints, check exact bits and adjacent inverse limits.
use ricemath_psychro::{Error, ErrorKind, ip, ip32, si, si32};
type Pws<T> = fn(T) -> Result<T, Error>;
type Dew<T> = fn(T, T) -> Result<T, Error>;

macro_rules! endpoint_test {
    ($name:ident, $float:ty, $width:literal, $si:ident, $ip:ident) => {
        #[test]
        fn $name() {
            for line in include_str!("sverif/generated/vap_pres_ends.tsv")
                .lines()
                .filter(|line| !line.starts_with('#'))
            {
                let c: Vec<_> = line.split('\t').collect();
                if c[1] != $width {
                    continue;
                }
                let t: $float = c[2].parse().unwrap();
                let want: $float = c[3].parse().unwrap();
                let (pws, dew, forward, high): (Pws<$float>, Dew<$float>, Pws<$float>, $float) =
                    if c[0] == "si" {
                        (
                            $si::sat_vap_pres,
                            $si::t_dew_point_from_vap_pres,
                            $si::vap_pres_from_t_dew_point,
                            200.0,
                        )
                    } else {
                        (
                            $ip::sat_vap_pres,
                            $ip::t_dew_point_from_vap_pres,
                            $ip::vap_pres_from_t_dew_point,
                            392.0,
                        )
                    };
                assert_eq!(pws(t).unwrap().to_bits(), want.to_bits(), "{line}");
                assert_eq!(forward(t).unwrap().to_bits(), want.to_bits(), "{line}");
                assert!(dew(high, want).is_ok(), "{line}");
                let (outside, inside) = if t < 0.0 {
                    (want.to_bits() - 1, want.to_bits() + 1)
                } else {
                    (want.to_bits() + 1, want.to_bits() - 1)
                };
                let error = dew(high, <$float>::from_bits(outside)).unwrap_err();
                assert_eq!(
                    (error.kind(), error.input()),
                    (ErrorKind::OutOfRange, "vap_pres")
                );
                assert!(dew(high, <$float>::from_bits(inside)).is_ok(), "{line}");
                assert!(dew(<$float>::NAN, want).is_err());
                assert!(dew(high + 1.0, want).is_err());
            }
        }
    };
}
endpoint_test!(rounded_endpoints_and_inverse_neighbors, f64, "f64", si, ip);
endpoint_test!(
    rounded_f32_endpoints_and_inverse_neighbors,
    f32,
    "f32",
    si32,
    ip32
);

#[test]
fn numbered_f32_form_uses_the_same_inclusive_domain() {
    for line in include_str!("sverif/generated/vap_pres_ends.tsv")
        .lines()
        .skip(1)
    {
        let c: Vec<_> = line.split('\t').collect();
        if c[1] != "f32" {
            continue;
        }
        let pw: f32 = c[3].parse().unwrap();
        let (dew, high): (Dew<f32>, f32) = if c[0] == "si" {
            (si::t_dew_point_from_vap_pres_f32, 200.0)
        } else {
            (ip::t_dew_point_from_vap_pres_f32, 392.0)
        };
        assert!(dew(high, pw).is_ok(), "{line}");
    }
}

#[test]
fn saturated_upper_endpoint_survives_humidity_ratio_round_trip() {
    // Given each upper endpoint at twice its saturation pressure, when humidity
    // is converted back to dew/wet bulb, then both inversions accept the state.
    type Inverse = fn(f64, f64, f64) -> Result<f64, Error>;
    type Case = (Pws<f64>, Dew<f64>, Inverse, Inverse, f64);
    let cases: [Case; 2] = [
        (
            si::sat_vap_pres,
            si::sat_hum_ratio,
            si::t_dew_point_from_hum_ratio,
            si::t_wet_bulb_from_hum_ratio,
            200.0,
        ),
        (
            ip::sat_vap_pres,
            ip::sat_hum_ratio,
            ip::t_dew_point_from_hum_ratio,
            ip::t_wet_bulb_from_hum_ratio,
            392.0,
        ),
    ];
    for (sat, ratio, dew, wet, high) in cases {
        let pressure = 2.0 * sat(high).unwrap();
        let hum = ratio(high, pressure).unwrap();
        assert!(dew(high, hum, pressure).is_ok(), "dew at {high}: {hum:?}");
        assert!(wet(high, hum, pressure).is_ok(), "wet at {high}: {hum:?}");
    }
}

#[test]
fn saturated_endpoints_survive_humidity_ratio_at_fixed_pressure() {
    // Given saturation at each range end and a fixed total pressure, when its
    // humidity ratio is inverted, then the dew and wet bulb solvers accept it.
    type Inverse = fn(f64, f64, f64) -> Result<f64, Error>;
    type Case = (f64, f64, f64, Dew<f64>, Inverse, Inverse);
    let cases: [Case; 2] = [
        (
            -100.0,
            200.0,
            10_000_000.0,
            si::sat_hum_ratio,
            si::t_dew_point_from_hum_ratio,
            si::t_wet_bulb_from_hum_ratio,
        ),
        (
            -148.0,
            392.0,
            2_000.0,
            ip::sat_hum_ratio,
            ip::t_dew_point_from_hum_ratio,
            ip::t_wet_bulb_from_hum_ratio,
        ),
    ];
    for (low, high, pressure, sat_ratio, dew, wet) in cases {
        for end in [low, high] {
            let ratio = sat_ratio(end, pressure).unwrap();
            assert!(
                dew(high, ratio, pressure).is_ok(),
                "dew at {end}, {ratio:?}"
            );
            assert!(
                wet(high, ratio, pressure).is_ok(),
                "wet at {end}, {ratio:?}"
            );
            if end.to_bits() == high.to_bits() {
                let outside = f64::from_bits(ratio.to_bits() + 1);
                let error = dew(high, outside, pressure).unwrap_err();
                assert_eq!(
                    (error.kind(), error.input()),
                    (ErrorKind::OutOfRange, "hum_ratio")
                );
            }
        }
    }
}
