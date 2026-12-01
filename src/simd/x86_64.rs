//! AVX2 lane kernels, 4 lanes of f64. Same operations in the same order as the scalar
//! kernels, with no fused multiply-add, so every lane has the same bits.
use crate::batch::kernel;
use crate::system::{MIN_HUM_RATIO, MOLAR_MASS_RATIO, VOLUME_FACTOR};
use core::arch::x86_64::{
    __m256d, _mm256_add_pd, _mm256_div_pd, _mm256_loadu_pd, _mm256_max_pd, _mm256_mul_pd,
    _mm256_set1_pd, _mm256_setzero_pd, _mm256_storeu_pd, _mm256_sub_pd,
};

const WIDTH: usize = 4;

/// Applies `f` to every full vector and returns the number of lanes written.
///
/// # Safety
/// The CPU must support AVX2.
#[target_feature(enable = "avx2")]
unsafe fn vectors<const N: usize>(
    inputs: [&[f64]; N],
    out: &mut [f64],
    f: impl Fn([__m256d; N]) -> __m256d,
) -> usize {
    let mut chunks = inputs.map(|x| x.chunks_exact(WIDTH));
    let mut done = 0;
    for out in out.chunks_exact_mut(WIDTH) {
        let mut v = [_mm256_setzero_pd(); N];
        for (v, chunks) in v.iter_mut().zip(&mut chunks) {
            let Some(chunk) = chunks.next() else {
                return done;
            };
            // SAFETY: `chunk` holds exactly 4 f64 values; the load needs no alignment.
            *v = unsafe { _mm256_loadu_pd(chunk.as_ptr()) };
        }
        let result = f(v);
        // SAFETY: `out` holds exactly 4 f64 values; the store needs no alignment.
        unsafe { _mm256_storeu_pd(out.as_mut_ptr(), result) };
        done += WIDTH;
    }
    done
}

/// Lanes past the last full vector.
fn tail(x: &[f64], done: usize) -> &[f64] {
    x.get(done..).unwrap_or_default()
}

macro_rules! kernel {
    ($name:ident([$($x:ident),+] $(,$arg:ident)*), $body:expr) => {
        /// AVX2 version of the scalar kernel of the same name.
        ///
        /// # Safety
        /// The CPU must support AVX2.
        #[target_feature(enable = "avx2")]
        pub(super) unsafe fn $name($($x: &[f64],)+ $($arg: f64,)* out: &mut [f64]) {
            $(let $arg = (_mm256_set1_pd($arg), $arg);)*
            // SAFETY: the caller guarantees AVX2.
            let done = unsafe {
                vectors([$($x),+], out, |[$($x),+]| {
                    $(let $arg = $arg.0;)*
                    $body
                })
            };
            let out = out.get_mut(done..).unwrap_or_default();
            kernel::$name($(tail($x, done),)+ $($arg.1,)* out);
        }
    };
}

// `max_pd` gives the second operand for a NaN lane, as `f64::max` does; the minimum is not zero,
// so the sign of a zero lane cannot matter.
kernel!(
    floor_hum_ratio([w]),
    _mm256_max_pd(w, _mm256_set1_pd(MIN_HUM_RATIO))
);
kernel!(absolute([t], zero_offset), _mm256_add_pd(t, zero_offset));
kernel!(
    enthalpy([t, w], cp_air, latent_heat, cp_vapour, enthalpy_scale),
    _mm256_mul_pd(
        enthalpy_scale,
        _mm256_add_pd(
            _mm256_mul_pd(cp_air, t),
            _mm256_mul_pd(w, _mm256_add_pd(latent_heat, _mm256_mul_pd(cp_vapour, t))),
        ),
    )
);
kernel!(
    t_from_enthalpy([h, w], cp_air, latent_heat, cp_vapour, enthalpy_scale),
    _mm256_div_pd(
        _mm256_sub_pd(
            _mm256_div_pd(h, enthalpy_scale),
            _mm256_mul_pd(latent_heat, w),
        ),
        _mm256_add_pd(cp_air, _mm256_mul_pd(cp_vapour, w)),
    )
);
kernel!(
    volume([t_abs, w, p], r_da, pressure_factor),
    _mm256_div_pd(
        _mm256_mul_pd(
            _mm256_mul_pd(r_da, t_abs),
            _mm256_add_pd(
                _mm256_set1_pd(1.0),
                _mm256_mul_pd(_mm256_set1_pd(VOLUME_FACTOR), w),
            ),
        ),
        _mm256_mul_pd(pressure_factor, p),
    )
);
kernel!(
    density_from_volume([w, v]),
    _mm256_div_pd(_mm256_add_pd(_mm256_set1_pd(1.0), w), v)
);
kernel!(
    dry_density([t_abs, p], r_da, pressure_factor),
    _mm256_div_pd(
        _mm256_mul_pd(pressure_factor, p),
        _mm256_mul_pd(r_da, t_abs),
    )
);
kernel!(
    hum_ratio_from_pw([pw, p]),
    _mm256_div_pd(
        _mm256_mul_pd(_mm256_set1_pd(MOLAR_MASS_RATIO), pw),
        _mm256_sub_pd(p, pw),
    )
);

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::system;
    use std::io::Write;

    const RANDOM: usize = 100_000;
    const SPECIAL: [f64; 14] = [
        -0.0,
        0.0,
        5e-324,
        -5e-324,
        f64::MIN_POSITIVE,
        1e-7,
        9.999_999e-8,
        1.000_001e-7,
        -1.0,
        1.0,
        1e300,
        -1e300,
        f64::MAX,
        f64::MIN,
    ];

    /// Three columns: every triple of special values, then pseudo-random lanes (xorshift).
    fn columns() -> [Vec<f64>; 3] {
        let mut cols = [Vec::new(), Vec::new(), Vec::new()];
        for a in SPECIAL {
            for b in SPECIAL {
                for c in SPECIAL {
                    for (col, v) in cols.iter_mut().zip([a, b, c]) {
                        col.push(v);
                    }
                }
            }
        }
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        for _ in 0..RANDOM {
            for (col, scale) in cols.iter_mut().zip([200.0, 2.0, 200_000.0]) {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let unit = f64::from(u32::try_from(state >> 32).unwrap()) / f64::from(u32::MAX);
                col.push((unit - 0.25) * scale);
            }
        }
        cols
    }

    type Kernel<'a> = &'a dyn Fn([&[f64]; 3], &mut [f64]);

    /// Whole columns, then every lane count from 1 to 17 over the first lanes.
    fn compare(simd: Kernel<'_>, scalar: Kernel<'_>) {
        let cols = columns();
        let all = cols[0].len();
        let counts = (1..=17).flat_map(|n| (0..200).map(move |i| (i * n, n)));
        for (start, n) in core::iter::once((0, all)).chain(counts) {
            let input = cols.each_ref().map(|c| &c[start..start + n]);
            let (mut got, mut want) = (vec![-99.0; n], vec![-99.0; n]);
            simd(input, &mut got);
            scalar(input, &mut want);
            for (i, (got, want)) in got.iter().zip(&want).enumerate() {
                assert_eq!(got.to_bits(), want.to_bits(), "lane {i} of {n} at {start}");
            }
        }
    }

    fn detected() -> bool {
        let found = std::is_x86_feature_detected!("avx2");
        if !found {
            writeln!(std::io::stdout(), "SKIPPED: no avx2").unwrap();
        }
        found
    }

    macro_rules! check {
        ($name:ident, |$c:ident| ($($arg:expr),+)) => {
            #[test]
            fn $name() {
                if !detected() {
                    return;
                }
                for s in [&system::SI, &system::IP] {
                    // Not every kernel uses a constant of the unit system.
                    let _ = s;
                    compare(
                        // SAFETY: AVX2 was detected above.
                        &|$c, out| unsafe { super::$name($($arg,)+ out) },
                        &|$c, out| kernel::$name($($arg,)+ out),
                    );
                }
            }
        };
    }
    check!(floor_hum_ratio, |c| (c[0]));
    check!(absolute, |c| (c[0], system::IP.zero_offset));
    check!(density_from_volume, |c| (c[0], c[1]));
    check!(hum_ratio_from_pw, |c| (c[0], c[2]));

    macro_rules! check_system {
        ($name:ident, |$c:ident, $s:ident| ($($arg:expr),+)) => {
            #[test]
            fn $name() {
                if !detected() {
                    return;
                }
                for $s in [&system::SI, &system::IP] {
                    compare(
                        // SAFETY: AVX2 was detected above.
                        &|$c, out| unsafe { super::$name($($arg,)+ out) },
                        &|$c, out| kernel::$name($($arg,)+ out),
                    );
                }
            }
        };
    }
    check_system!(enthalpy, |c, s| (
        c[0],
        c[1],
        s.cp_air,
        s.latent_heat,
        s.cp_vapour,
        s.enthalpy_scale
    ));
    check_system!(t_from_enthalpy, |c, s| (
        c[0],
        c[1],
        s.cp_air,
        s.latent_heat,
        s.cp_vapour,
        s.enthalpy_scale
    ));
    check_system!(volume, |c, s| (
        c[0],
        c[1],
        c[2],
        s.r_da,
        s.pressure_factor
    ));
    check_system!(dry_density, |c, s| (c[0], c[2], s.r_da, s.pressure_factor));

    #[test]
    fn max_pd_equals_f64_max_for_the_floor() {
        if !detected() {
            return;
        }
        for v in SPECIAL {
            let mut out = [-99.0; WIDTH];
            // SAFETY: AVX2 was detected above.
            unsafe { super::floor_hum_ratio(&[v; WIDTH], &mut out) };
            for out in out {
                assert_eq!(out.to_bits(), v.max(MIN_HUM_RATIO).to_bits(), "{v:e}");
            }
        }
    }
}
