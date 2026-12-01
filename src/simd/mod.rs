//! Lane kernel dispatch. The scalar kernels are the bit-exact reference.
//!
//! This is the one module of the crate that may use `unsafe`.
use crate::batch::kernel;

#[cfg(target_arch = "x86_64")]
mod x86_64;

/// Whether the AVX2 kernels are active; the choice is made once.
#[cfg(all(target_arch = "x86_64", feature = "std"))]
fn use_avx2() -> bool {
    static USE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *USE.get_or_init(|| {
        std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL").is_none_or(|v| v != "scalar")
            && std::is_x86_feature_detected!("avx2")
            && std::is_x86_feature_detected!("fma")
    })
}

/// Without `std` there is no run-time detection: the build target decides.
#[cfg(all(target_arch = "x86_64", not(feature = "std")))]
const fn use_avx2() -> bool {
    cfg!(target_feature = "avx2")
}

/// Name of the kernels that the functions below call.
pub(crate) fn kernel_name() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if use_avx2() {
        return "x86-64-v3 avx2";
    }
    "scalar"
}

macro_rules! dispatch {
    ($name:ident($($arg:ident: $ty:ty),+ $(,)?)) => {
        pub(crate) fn $name($($arg: $ty,)+ out: &mut [f64]) {
            #[cfg(target_arch = "x86_64")]
            if use_avx2() {
                // SAFETY: `use_avx2` is true only when the CPU (or the build target) has AVX2.
                return unsafe { x86_64::$name($($arg,)+ out) };
            }
            kernel::$name($($arg,)+ out);
        }
    };
}
dispatch!(floor_hum_ratio(w: &[f64]));
dispatch!(absolute(t: &[f64], zero_offset: f64));
dispatch!(
    enthalpy(
        t: &[f64],
        w: &[f64],
        cp_air: f64,
        latent_heat: f64,
        cp_vapour: f64,
        enthalpy_scale: f64,
    )
);
dispatch!(
    t_from_enthalpy(
        h: &[f64],
        w: &[f64],
        cp_air: f64,
        latent_heat: f64,
        cp_vapour: f64,
        enthalpy_scale: f64,
    )
);
dispatch!(volume(t_abs: &[f64], w: &[f64], p: &[f64], r_da: f64, pressure_factor: f64));
dispatch!(density_from_volume(w: &[f64], v: &[f64]));
dispatch!(dry_density(t_abs: &[f64], p: &[f64], r_da: f64, pressure_factor: f64));
dispatch!(hum_ratio_from_pw(pw: &[f64], p: &[f64]));
