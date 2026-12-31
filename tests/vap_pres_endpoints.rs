//! Given independent 50-digit endpoints, check exact bits and adjacent inverse limits.
use ricemath_psychro::{Error, ErrorKind, ip, ip32, si, si32};
type Pws<T> = fn(T) -> Result<T, Error>;
type Dew<T> = fn(T, T) -> Result<T, Error>;

#[test]
fn rounded_endpoints_and_inverse_neighbors() {
    let data = include_str!("sverif/generated/vap_pres_ends.tsv");
    for line in data.lines().filter(|line| !line.starts_with('#')) {
        let c: Vec<_> = line.split('\t').collect();
        let t: f64 = c[2].parse().unwrap();
        let want: f64 = c[3].parse().unwrap();
        let (low, high): (f64, f64) = if c[0] == "si" {
            (-100.0, 200.0)
        } else {
            (-148.0, 392.0)
        };
        if c[1] == "f64" {
            let (pws, dew): (Pws<f64>, Dew<f64>) = if c[0] == "si" {
                (si::sat_vap_pres, si::t_dew_point_from_vap_pres)
            } else {
                (ip::sat_vap_pres, ip::t_dew_point_from_vap_pres)
            };
            assert_eq!(pws(t).unwrap().to_bits(), want.to_bits(), "{line}");
            assert_eq!(
                pws(t).unwrap(),
                if c[0] == "si" {
                    si::vap_pres_from_t_dew_point(t)
                } else {
                    ip::vap_pres_from_t_dew_point(t)
                }
                .unwrap()
            );
            assert!(dew(high, want).is_ok(), "{line}");
            let outside = f64::from_bits(if t == low {
                want.to_bits() - 1
            } else {
                want.to_bits() + 1
            });
            let inside = f64::from_bits(if t == low {
                want.to_bits() + 1
            } else {
                want.to_bits() - 1
            });
            let error = dew(high, outside).unwrap_err();
            assert_eq!(
                (error.kind(), error.input()),
                (ErrorKind::OutOfRange, "vap_pres")
            );
            assert!(dew(high, inside).is_ok(), "{line}");
            assert!(dew(f64::NAN, want).is_err());
            assert!(dew(high + 1.0, want).is_err());
        } else {
            let (pws, dew): (Pws<f32>, Dew<f32>) = if c[0] == "si" {
                (si32::sat_vap_pres, si32::t_dew_point_from_vap_pres)
            } else {
                (ip32::sat_vap_pres, ip32::t_dew_point_from_vap_pres)
            };
            let want = want as f32;
            assert_eq!(pws(t as f32).unwrap().to_bits(), want.to_bits(), "{line}");
            assert!(dew(high as f32, want).is_ok(), "{line}");
            let outside = f32::from_bits(if t == low {
                want.to_bits() - 1
            } else {
                want.to_bits() + 1
            });
            let inside = f32::from_bits(if t == low {
                want.to_bits() + 1
            } else {
                want.to_bits() - 1
            });
            let error = dew(high as f32, outside).unwrap_err();
            assert_eq!(
                (error.kind(), error.input()),
                (ErrorKind::OutOfRange, "vap_pres")
            );
            assert!(dew(high as f32, inside).is_ok(), "{line}");
            assert!(dew(f32::NAN, want).is_err());
            assert!(dew(high as f32 + 1.0, want).is_err());
        }
    }
}
