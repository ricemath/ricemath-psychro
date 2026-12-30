# ricemath-psychro C library (capi)

The full page is [docs/c-api.md](../docs/c-api.md). Headers are in `capi/generated/`.

## Number types

Each function that takes real numbers has these forms, in `ricemath_psychro_forms.h`:

- `_f32` takes and gives `float`. A result outside the range of `float` is an error.
- `_ratio` takes `rm_ratio { int64_t num; int64_t den; }` for each real parameter. A denominator of 0 is an error.
- `_i64` takes an `int64_t` for each real parameter. C changes an `int64_t` to `double` with no message, also above 2^53. `_i64` gives an error for such a number. An `int32_t` goes into `_i64` with no loss.
- A result that is exact is an `rm_ratio`. A result that does not fit in it is an error.

```c
int32_t band = 0;
rm_psychro_humidex_band_f32(33.9f, &band);   /* band = 2 */
rm_psychro_humidex_band_i64(34, &band);      /* band = 2 */
rm_ratio w = {0, 0};
rm_psychro_mix_fraction_for_humidity_si_ratio((rm_ratio){1, 100}, (rm_ratio){1, 250}, (rm_ratio){1, 125}, &w);
/* w = 2/3: w.num = 2, w.den = 3 */
```

The `_batch` and `_batch_stats` functions, `rm_psychro_stats_init`, `rm_psychro_stats_merge` and the `_u`
functions have no `_ratio` and no `_i64` form: the library would have to allocate the converted array.
`tools/gen_capi_forms.py` writes the forms from `docs/number-forms.tsv`.
