//! Scalar lane kernels; operation order matches the scalar API.
use crate::system::{MIN_HUM_RATIO, MOLAR_MASS_RATIO, VOLUME_FACTOR};
macro_rules! unary {
    ($name:ident($x:ident $(,$arg:ident)*), $body:expr) => {
        pub(crate) fn $name($x: &[f64], $($arg: f64,)* out: &mut [f64]) {
            for (&$x, out) in $x.iter().zip(out) { *out = $body; }
        }
    };
}
macro_rules! binary {
    ($name:ident($x:ident,$y:ident $(,$arg:ident)*), $body:expr) => {
        pub(crate) fn $name($x: &[f64], $y: &[f64], $($arg: f64,)* out: &mut [f64]) {
            for ((&$x, &$y), out) in $x.iter().zip($y).zip(out) { *out = $body; }
        }
    };
}
unary!(floor_hum_ratio(w), w.max(MIN_HUM_RATIO));
unary!(absolute(t, zero_offset), t + zero_offset);
binary!(
    enthalpy(t, w, cp_air, latent_heat, cp_vapour, enthalpy_scale),
    enthalpy_scale * (cp_air * t + w * (latent_heat + cp_vapour * t))
);
binary!(
    t_from_enthalpy(h, w, cp_air, latent_heat, cp_vapour, enthalpy_scale),
    (h / enthalpy_scale - latent_heat * w) / (cp_air + cp_vapour * w)
);
binary!(density_from_volume(w, v), (1.0 + w) / v);
binary!(
    dry_density(t_abs, p, r_da, pressure_factor),
    pressure_factor * p / (r_da * t_abs)
);
binary!(hum_ratio_from_pw(pw, p), MOLAR_MASS_RATIO * pw / (p - pw));
pub(crate) fn volume(
    t_abs: &[f64],
    w: &[f64],
    p: &[f64],
    r_da: f64,
    pressure_factor: f64,
    out: &mut [f64],
) {
    for (((&t_abs, &w), &p), out) in t_abs.iter().zip(w).zip(p).zip(out) {
        *out = r_da * t_abs * (1.0 + VOLUME_FACTOR * w) / (pressure_factor * p);
    }
}
