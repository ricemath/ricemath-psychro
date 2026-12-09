//! NEON lane kernels, 2 lanes of f64. Same operations in the same order as the scalar
//! kernels, with separate multiply and add, so every lane has the same bits.
use crate::batch::kernel;
use crate::system::{MIN_HUM_RATIO, MOLAR_MASS_RATIO, VOLUME_FACTOR};
use core::arch::aarch64::{
    float64x2_t, vaddq_f64 as add, vbslq_f64, vcgtq_f64, vdivq_f64 as div, vdupq_n_f64 as splat,
    vld1q_f64, vmulq_f64 as mul, vst1q_f64, vsubq_f64 as sub,
};

const WIDTH: usize = 2;

/// Applies `f` to every full vector and returns the number of lanes written.
#[target_feature(enable = "neon")]
unsafe fn vectors<const N: usize>(
    inputs: [&[f64]; N],
    out: &mut [f64],
    f: impl Fn([float64x2_t; N]) -> float64x2_t,
) -> usize {
    let mut chunks = inputs.map(|x| x.chunks_exact(WIDTH));
    let mut done = 0;
    for out in out.chunks_exact_mut(WIDTH) {
        let mut v = [splat(0.0); N];
        for (v, chunks) in v.iter_mut().zip(&mut chunks) {
            let Some(chunk) = chunks.next() else {
                return done;
            };
            // SAFETY: `chunk` holds exactly 2 f64 values; the load needs no alignment.
            *v = unsafe { vld1q_f64(chunk.as_ptr()) };
        }
        let result = f(v);
        // SAFETY: `out` holds exactly 2 f64 values; the store needs no alignment.
        unsafe { vst1q_f64(out.as_mut_ptr(), result) };
        done += WIDTH;
    }
    done
}

macro_rules! kernel {
    ($name:ident([$($x:ident),+] $(,$arg:ident)*), $body:expr) => {
        /// NEON version of the scalar kernel of the same name.
        ///
        /// # Safety
        /// The build target must support NEON.
        #[target_feature(enable = "neon")]
        pub(super) unsafe fn $name($($x: &[f64],)+ $($arg: f64,)* out: &mut [f64]) {
            $(let $arg = (splat($arg), $arg);)*
            // SAFETY: the caller guarantees NEON.
            let done = unsafe {
                vectors([$($x),+], out, |[$($x),+]| {
                    $(let $arg = $arg.0;)*
                    $body
                })
            };
            // Lanes past the last full vector.
            let out = out.get_mut(done..).unwrap_or_default();
            kernel::$name($($x.get(done..).unwrap_or_default(),)+ $($arg.1,)* out);
        }
    };
}

// Select the minimum for NaN and both zero signs, matching the scalar positive floor.
kernel!(
    floor_hum_ratio([w]),
    vbslq_f64(vcgtq_f64(w, splat(MIN_HUM_RATIO)), w, splat(MIN_HUM_RATIO))
);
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
            let random = (0..100_000).map(|_| {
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

    /// Whole columns, then every lane count from 1 to 9 over the first lanes.
    fn compare(simd: Kernel<'_>, scalar: Kernel<'_>) {
        let cols = columns();
        let all = cols[0].len();
        let counts = (1..=9).flat_map(|n| (0..200).map(move |i| (i * n, n)));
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

    #[test]
    fn special_values_have_distinct_bits() {
        let bits: std::collections::HashSet<u64> = SPECIAL.iter().map(|x| x.to_bits()).collect();
        assert_eq!(bits.len(), SPECIAL.len());
    }

    #[test]
    fn columns_hold_every_special_triple_then_spread_lanes() {
        let n = SPECIAL.len();
        let cols = columns();
        let special: Vec<u64> = SPECIAL.iter().map(|x| x.to_bits()).collect();
        let mut triples = std::collections::HashSet::new();
        for i in 0..n * n * n {
            let t = cols.each_ref().map(|c| c[i].to_bits());
            assert!(
                t.iter().all(|b| special.contains(b)),
                "lane {i} is not special"
            );
            triples.insert(t);
        }
        assert_eq!(triples.len(), n * n * n);
        let mut tails = Vec::new();
        for (col, scale) in cols.iter().zip([200.0, 2.0, 200_000.0]) {
            assert_eq!(col.len(), n * n * n + 100_000);
            let tail = &col[n * n * n..];
            let (lo, hi) = tail
                .iter()
                .fold((f64::MAX, f64::MIN), |(l, h), &x| (l.min(x), h.max(x)));
            assert!(
                lo >= -0.25 * scale && lo < -0.249 * scale,
                "low {lo} for {scale}"
            );
            assert!(
                hi <= 0.75 * scale && hi > 0.749 * scale,
                "high {hi} for {scale}"
            );
            let mean = tail.iter().sum::<f64>() / 100_000.0 / scale;
            assert!((mean - 0.25).abs() < 0.01, "mean {mean} for {scale}");
            let distinct: std::collections::HashSet<u64> =
                tail.iter().map(|x| (x / scale).to_bits()).collect();
            assert!(distinct.len() > 99_000, "{} distinct lanes", distinct.len());
            tails.push(distinct);
        }
        assert!(tails[0].intersection(&tails[1]).count() < 100);
        assert!(tails[1].intersection(&tails[2]).count() < 100);
    }

    #[test]
    fn compare_feeds_whole_column_then_adjacent_windows() {
        let calls = core::cell::RefCell::new(Vec::new());
        let record = |c: [&[f64]; 3], out: &mut [f64]| {
            assert!(c.iter().all(|col| col.len() == out.len()));
            out.copy_from_slice(c[1]);
            calls.borrow_mut().push(c[1].to_vec());
        };
        compare(&record, &record);
        let calls = calls.into_inner();
        assert_eq!(calls.len(), 2 * (1 + 9 * 200));
        let whole = &calls[0];
        assert_eq!(whole, &columns()[1]);
        for (k, n) in (1..=9).enumerate() {
            let first = 2 + k * 400;
            let joined: Vec<f64> = calls[first..first + 400]
                .iter()
                .step_by(2)
                .flatten()
                .copied()
                .collect();
            assert_eq!(joined.len(), 200 * n);
            assert!(
                joined
                    .iter()
                    .zip(whole)
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
                "windows of {n}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "lane 0 of 1 at 0")]
    fn compare_reports_a_lane_whose_bits_differ() {
        compare(&|c, out| out.copy_from_slice(c[0]), &|c, out| {
            out.copy_from_slice(c[0]);
            if out.len() == 1 {
                out[0] = -out[0];
            }
        });
    }

    #[test]
    fn neon_kernels_equal_scalar_kernels() {
        macro_rules! check {
            ($name:ident[$($col:literal),+] $($k:expr),*) => {
                compare(
                    // SAFETY: this module is compiled only for targets with NEON.
                    &|c, out| unsafe { super::$name($(c[$col],)+ $($k,)* out) },
                    &|c, out| kernel::$name($(c[$col],)+ $($k,)* out),
                )
            };
        }
        // Column 0 includes both zero signs and values on either side of the floor.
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
    fn dispatch_honours_scalar_override() {
        let forced = std::env::var_os("RICEMATH_PSYCHRO_BATCH_KERNEL")
            .is_some_and(|value| value == "scalar");
        let want = if forced { "scalar" } else { "aarch64 neon" };
        assert_eq!(crate::simd::kernel_name(), want);
    }

    #[test]
    fn floor_special_values_equal_scalar() {
        let values = [
            f64::NAN,
            f64::from_bits(0xfff8_0000_0000_0001),
            f64::from_bits(0x7ff0_0000_0000_0001),
            f64::INFINITY,
            f64::NEG_INFINITY,
            -0.0,
            0.0,
            MIN_HUM_RATIO,
        ];
        let (mut got, mut want) = ([0.0; 8], [0.0; 8]);
        // SAFETY: this module is compiled only for targets with NEON.
        unsafe { floor_hum_ratio(&values, &mut got) };
        kernel::floor_hum_ratio(&values, &mut want);
        assert_eq!(got.map(f64::to_bits), want.map(f64::to_bits));
    }
}
