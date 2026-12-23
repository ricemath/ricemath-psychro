//! Plain batch ABI helpers. Inputs and outputs must occupy disjoint storage.
macro_rules! batch_api {
    ($symbol:ident, $run:ident, $units:ident, $typ:ident, $($input:ident),+) => {
        /// Evaluate equal-length columns; failed lanes contain NaN and a scalar status.
        ///
        /// # Safety
        /// For nonzero `count`, pointers must be aligned and valid for `count`
        /// elements. Output columns must be disjoint from inputs and each other.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $symbol(count: usize, $($input: *const $typ,)+ out: *mut $typ, status: *mut i32) -> i32 {
            if count == 0 { return 0; }
            if $( $input.is_null() || )+ out.is_null() || status.is_null() { return 5; }
            if count > isize::MAX as usize / core::mem::size_of::<$typ>() { return 9; }
            $(
                // SAFETY: non-null above; caller guarantees valid aligned input storage.
                let $input = unsafe { core::slice::from_raw_parts($input, count) };
            )+
            // SAFETY: caller guarantees writable, aligned, disjoint output storage.
            let out = unsafe { core::slice::from_raw_parts_mut(out, count) };
            // SAFETY: caller guarantees writable, aligned, disjoint status storage.
            let status = unsafe { core::slice::from_raw_parts_mut(status, count) };
            batch_api!(@run $typ, $run, $units, out, status, $($input),+);
            0
        }
    };
    (@run f64, $run:ident, $units:ident, $out:ident, $status:ident, $($input:ident),+) => {
        let _ = ricemath_psychro::batch::$run(ricemath_psychro::batch::Units::$units, $($input,)+ $out, $status);
    };
    (@run f32, $run:ident, $units:ident, $out:ident, $status:ident, $($input:ident),+) => {
        const CHUNK: usize = ricemath_psychro::batch::BATCH_CHUNK;
        for offset in (0..$out.len()).step_by(CHUNK) {
            let n = ($out.len() - offset).min(CHUNK);
            $(let $input = {
                let mut wide = [0.0; CHUNK];
                for (v, &x) in wide.iter_mut().zip($input.iter().skip(offset).take(n)) { *v = f64::from(x); }
                wide
            };)+
            let mut values = [0.0; CHUNK];
            let mut codes = [0; CHUNK];
            let _ = ricemath_psychro::batch::$run(ricemath_psychro::batch::Units::$units,
                $($input.get(..n).unwrap_or(&[]),)+ values.get_mut(..n).unwrap_or(&mut []), codes.get_mut(..n).unwrap_or(&mut []));
            for ((v, &x), (status, &code)) in $out.iter_mut().skip(offset).zip(&values).take(n)
                .zip($status.iter_mut().skip(offset).zip(&codes)) {
                #[expect(clippy::cast_possible_truncation, reason = "f32 API rounds once after the f64 computation")]
                { *v = x as f32; }
                *status = code;
            }
        }
    };
}
