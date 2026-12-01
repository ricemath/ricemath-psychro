//! Lane kernel dispatch. The scalar kernels are the bit-exact reference.
//!
//! This is the one module of the crate that may use `unsafe`.
use crate::batch::kernel;

#[cfg(target_arch = "x86_64")]
mod x86_64;

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod aarch64;

/// NEON is selected by the build target; std permits a scalar override.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn use_neon() -> bool {
    #[cfg(feature = "std")]
    {
        static USE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *USE.get_or_init(|| {
            std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL").is_none_or(|v| v != "scalar")
        })
    }
    #[cfg(not(feature = "std"))]
    {
        true
    }
}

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
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    if use_neon() {
        return "aarch64 neon";
    }
    "scalar"
}

/// One function per kernel: slice arguments in `[]`, scalar arguments after them.
macro_rules! dispatch {
    ($name:ident[$($x:ident),+] $($k:ident)*) => {
        pub(crate) fn $name($($x: &[f64],)+ $($k: f64,)* out: &mut [f64]) {
            #[cfg(target_arch = "x86_64")]
            if use_avx2() {
                // SAFETY: `use_avx2` is true only when the CPU (or the build target) has AVX2.
                return unsafe { x86_64::$name($($x,)+ $($k,)* out) };
            }
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            if use_neon() {
                // SAFETY: this branch is compiled only for targets with NEON.
                return unsafe { aarch64::$name($($x,)+ $($k,)* out) };
            }
            kernel::$name($($x,)+ $($k,)* out);
        }
    };
}
dispatch!(floor_hum_ratio[w]);
dispatch!(absolute[t] zero_offset);
dispatch!(enthalpy[t, w] cp_air latent_heat cp_vapour enthalpy_scale);
dispatch!(t_from_enthalpy[h, w] cp_air latent_heat cp_vapour enthalpy_scale);
dispatch!(volume[t_abs, w, p] r_da pressure_factor);
dispatch!(density_from_volume[w, v]);
dispatch!(dry_density[t_abs, p] r_da pressure_factor);
dispatch!(hum_ratio_from_pw[pw, p]);
