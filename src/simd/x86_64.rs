//! AVX2 lane kernels, 4 lanes of f64. Same operations in the same order as the scalar
//! kernels, with no fused multiply-add, so every lane has the same bits.
use crate::batch::kernel;
use crate::system::{MIN_HUM_RATIO, MOLAR_MASS_RATIO, VOLUME_FACTOR};
use core::arch::x86_64::{
    __m256d, _mm256_add_pd as add, _mm256_div_pd as div, _mm256_loadu_pd, _mm256_max_pd as max,
    _mm256_mul_pd as mul, _mm256_set1_pd as splat, _mm256_setzero_pd, _mm256_storeu_pd,
    _mm256_sub_pd as sub,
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
            $(let $arg = (splat($arg), $arg);)*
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

// `max` gives the second operand for a NaN lane, as `f64::max` does; the minimum is not zero,
// so the sign of a zero lane cannot matter.
kernel!(floor_hum_ratio([w]), max(w, splat(MIN_HUM_RATIO)));
kernel!(absolute([t], zero_offset), add(t, zero_offset));
kernel!(
    enthalpy([t, w], cp_air, latent_heat, cp_vapour, enthalpy_scale),
    mul(
        enthalpy_scale,
        add(mul(cp_air, t), mul(w, add(latent_heat, mul(cp_vapour, t))))
    )
);
kernel!(
    t_from_enthalpy([h, w], cp_air, latent_heat, cp_vapour, enthalpy_scale),
    div(
        sub(div(h, enthalpy_scale), mul(latent_heat, w)),
        add(cp_air, mul(cp_vapour, w))
    )
);
kernel!(
    volume([t_abs, w, p], r_da, pressure_factor),
    div(
        mul(
            mul(r_da, t_abs),
            add(splat(1.0), mul(splat(VOLUME_FACTOR), w))
        ),
        mul(pressure_factor, p)
    )
);
kernel!(density_from_volume([w, v]), div(add(splat(1.0), w), v));
kernel!(
    dry_density([t_abs, p], r_da, pressure_factor),
    div(mul(pressure_factor, p), mul(r_da, t_abs))
);
kernel!(
    hum_ratio_from_pw([pw, p]),
    div(mul(splat(MOLAR_MASS_RATIO), pw), sub(p, pw))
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
        let n = SPECIAL.len();
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        [(1, 200.0), (n, 2.0), (n * n, 200_000.0)].map(|(stride, scale)| {
            let special = (0..n * n * n).filter_map(|i| SPECIAL.get(i / stride % n).copied());
            let random = (0..RANDOM).map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let [.., a, b, c, d] = state.to_le_bytes();
                let unit = f64::from(u32::from_le_bytes([a, b, c, d])) / f64::from(u32::MAX);
                (unit - 0.25) * scale
            });
            special.chain(random).collect()
        })
    }

    type Kernel<'a> = &'a dyn Fn([&[f64]; 3], &mut [f64]);

    /// Whole columns, then every lane count from 1 to 17 over the first lanes.
    fn compare(simd: Kernel<'_>, scalar: Kernel<'_>) {
        let cols = columns();
        let all = cols[0].len();
        let counts = (1..=17).flat_map(|n| (0..200).map(move |i| (i * n, n)));
        for (start, n) in core::iter::once((0, all)).chain(counts) {
            let input = cols
                .each_ref()
                .map(|c| c.get(start..start + n).unwrap_or_default());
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
            std::io::stdout().write_all(b"SKIPPED: no avx2\n").ok();
        }
        found
    }

    #[test]
    fn avx2_kernels_equal_scalar_kernels() {
        if !detected() {
            return;
        }
        macro_rules! check {
            ($name:ident[$($col:literal),+] $($k:expr),*) => {
                compare(
                    // SAFETY: AVX2 was detected above.
                    &|c, out| unsafe { super::$name($(c[$col],)+ $($k,)* out) },
                    &|c, out| kernel::$name($(c[$col],)+ $($k,)* out),
                )
            };
        }
        check!(floor_hum_ratio[0]);
        check!(density_from_volume[0, 1]);
        check!(hum_ratio_from_pw[0, 2]);
        for s in [&system::SI, &system::IP] {
            let (air, heat) = (s.cp_air, s.latent_heat);
            let (vapour, scale) = (s.cp_vapour, s.enthalpy_scale);
            check!(absolute[0] s.zero_offset);
            check!(enthalpy[0, 1] air, heat, vapour, scale);
            check!(t_from_enthalpy[0, 1] air, heat, vapour, scale);
            check!(volume[0, 1, 2] s.r_da, s.pressure_factor);
            check!(dry_density[0, 2] s.r_da, s.pressure_factor);
        }
    }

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
