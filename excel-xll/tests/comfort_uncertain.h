/* Given the comfort oracle rows used by tests/c/capi_comfort_u.c, replay both
 * measured precisions. Process rows use the same committed process fixture inputs;
 * C measured exports provide deviations for outputs without an oracle deviation. */
#include "ricemath_psychro_comfort_uncertain.h"

union measured_fn {
    FARPROC generic;
    XLOPER12 *(*scalar)(double, double, double, const XLOPER12 *, const XLOPER12 *);
    XLOPER12 *(*mix)(double, double, double, double, double, double, double,
                    const XLOPER12 *, const XLOPER12 *, const XLOPER12 *,
                    const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
    XLOPER12 *(*coil)(double, double, double, double, double, double,
                     const XLOPER12 *, const XLOPER12 *, const XLOPER12 *,
                     const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
};

struct measured_scalar {
    const char *name;
    int32_t (*c64)(rm_measured, rm_measured, double, rm_measured_out *);
    int32_t (*c32)(rm_measured_f32, rm_measured_f32, double, rm_measured_out_f32 *);
};
#define MEASURED_SCALAR(name) {#name, rm_psychro_##name##_u, rm_psychro_##name##_u_f32},
static const struct measured_scalar measured_scalars[] = {
    MEASURED_SCALAR(heat_index_f)
    MEASURED_SCALAR(heat_index_c)
    MEASURED_SCALAR(wind_chill_f)
    MEASURED_SCALAR(wind_chill_c)
    MEASURED_SCALAR(humidex)
    MEASURED_SCALAR(humidex_from_rh)
};
#undef MEASURED_SCALAR

static void measured_row(const XLOPER12 *out, int index, double value, double sd,
                          int32_t note, const char *name) {
    check(out->xltype == xltypeMulti && out->val.array.columns == 3 &&
          out->val.array.rows > index, "measured output shape", name);
    if (out->xltype != xltypeMulti || out->val.array.rows <= index) { return; }
    const XLOPER12 *cell = out->val.array.lparray + (size_t)index * 3;
    check(cell[0].xltype == xltypeNum && bits(cell[0].val.num) == bits(value),
          "measured value matches C bits", name);
    check(cell[1].xltype == xltypeNum && bits(cell[1].val.num) == bits(sd),
          "measured deviation matches C bits", name);
    check(cell[2].xltype == xltypeStr && (cell[2].val.str[0] == 0) == (note == 0),
          "measured warning matches C", name);
}

static void measured_error(const XLOPER12 *out, int error, const char *name) {
    check(out->xltype == xltypeErr && out->val.err == error, "measured Excel error", name);
}

static void measured_scalar_case(HMODULE xll, size_t k, double a, double b,
                                 double sa, double sb, double fit, double want, int oracle) {
    const struct measured_scalar *row = &measured_scalars[k];
    for (int f32 = 0; f32 < 2; ++f32) {
        char key[NAME_MAX_LEN];
        (void)snprintf(key, sizeof key, "xll_%s_u%s", row->name, f32 ? "_f32" : "");
        union measured_fn const fn = {.generic = GetProcAddress(xll, key)};
        check(fn.scalar != NULL, "measured scalar export", key);
        if (fn.scalar == NULL) { continue; }
        rm_measured_out expected = {0};
        int32_t status;
        if (f32 != 0) {
            rm_measured_out_f32 out = {0};
            status = row->c32((rm_measured_f32){(float)a, (float)sa},
                              (rm_measured_f32){(float)b, (float)sb}, fit, &out);
            expected = (rm_measured_out){(double)out.value, (double)out.std_dev, out.note};
        } else {
            status = row->c64((rm_measured){a, sa}, (rm_measured){b, sb}, fit, &expected);
        }
        XLOPER12 s[2] = {{.val = {.num = sa}, .xltype = xltypeNum},
                        {.val = {.num = sb}, .xltype = xltypeNum}};
        const XLOPER12 *got = fn.scalar(a, b, fit, &s[0], &s[1]);
        if (status != 0) { measured_error(got, xlerrNum, key); continue; }
        measured_row(got, 0, expected.value, expected.std_dev, expected.note, key);
        if (oracle && !f32) {
            /* Same tolerance and floor as the C uncertainty fixture replay. */
            check(fabs(got->val.array.lparray[1].val.num - want) <= 1e-8 * fmax(fabs(want), 1e-3),
                  "measured oracle deviation", key);
        }
        measured_error(fn.scalar(NAN, b, fit, &s[0], &s[1]), xlerrNum, key);
        measured_error(fn.scalar(a, b, -1, &s[0], &s[1]), xlerrNum, key);
        for (int i = 0; i < 2; ++i) {
            XLOPER12 const saved = s[i];
            s[i].val.num = -1;
            measured_error(fn.scalar(a, b, fit, &s[0], &s[1]), xlerrNum, key);
            s[i].xltype = xltypeStr;
            measured_error(fn.scalar(a, b, fit, &s[0], &s[1]), xlerrValue, key);
            s[i] = saved;
        }
        s[0].xltype = xltypeMissing;
        s[1].xltype = xltypeNil;
        got = fn.scalar(a, b, 0, &s[0], &s[1]);
        check(got->xltype == xltypeMulti && got->val.array.lparray[1].val.num == 0,
              "blank spreads are exact", key);
    }
}

static int measured_parse(const char *line, char name[NAME_MAX_LEN], double *v) {
    size_t const length = strcspn(line, " \t");
    if (length == 0 || length >= NAME_MAX_LEN) { return 0; }
    memcpy(name, line, length);
    name[length] = '\0';
    if (!has_suffix(name, length, "_u")) { return 0; }
    const char *cursor = line + length;
    for (size_t i = 0; i < 6; ++i) {
        char *end = NULL;
        v[i] = strtod(cursor, &end);
        if (cursor == end) { return 0; }
        cursor = end;
    }
    return strspn(cursor, " \t\r\n") == strlen(cursor);
}

static void measured_comfort_fixtures(HMODULE xll) {
    FILE *file = fopen("tests/fixtures/comfort/comfort.tsv", "r");
    check(file != NULL, "measured comfort fixture opened", "comfort uncertainty");
    if (file == NULL) { return; }
    char line[1024];
    unsigned counts[6] = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        char name[NAME_MAX_LEN];
        double v[6] = {0};
        if (line[0] == '#' || !measured_parse(line, name, v)) { continue; }
        for (size_t k = 0; k < ARRAY_LEN(measured_scalars); ++k) {
            char fixture_name[NAME_MAX_LEN];
            (void)snprintf(fixture_name, sizeof fixture_name, "%s_u", measured_scalars[k].name);
            if (strcmp(name, fixture_name) != 0) { continue; }
            ++counts[k];
            measured_scalar_case(xll, k, v[0], v[1], v[2], v[3], v[4], v[5], 1);
        }
    }
    check(ferror(file) == 0, "measured comfort fixture read", "comfort uncertainty");
    (void)fclose(file);
    for (size_t k = 0; k < ARRAY_LEN(counts); ++k) {
        if (k == 1 || k == 5) { continue; }
        check(counts[k] == 50, "50 measured oracle rows", measured_scalars[k].name);
    }
    /* Non-fixture example inputs from plain_value() in tests/c/capi_comfort_u.c. */
    measured_scalar_case(xll, 1, 35, 0.6, 0.5, 0.03, 0.7, 0, 0);
    measured_scalar_case(xll, 5, 30, 0.6, 0.5, 0.03, 0, 0, 0);
}

static const XLOPER12 *measured_process_call(union measured_fn fn, int mix,
                                            const double *v, const XLOPER12 *s) {
    if (mix) {
        return fn.mix(v[0], v[1], v[2], v[3], v[4], v[5], v[6],
                      &s[0], &s[1], &s[2], &s[3], &s[4], &s[5]);
    }
    return fn.coil(v[0], v[1], v[2], v[3], v[4], v[5],
                   &s[0], &s[1], &s[2], &s[3], &s[4], &s[5]);
}

static int32_t measured_process_expected(int mix, const rm_measured *m,
                                          const double *v, rm_measured_out *expected) {
    int32_t status;
    if (mix) {
        rm_psychro_mix_result_u out = {0};
        status = rm_psychro_mix_streams_si_u(m[0], m[1], m[2], m[3], m[4], m[5], v[6], &out);
        expected[0] = out.dry_air_flow; expected[1] = out.t_dry_bulb;
        expected[2] = out.hum_ratio; expected[3] = out.enthalpy; expected[4] = out.rel_hum;
        expected[5] = (rm_measured_out){(double)out.fog, 0, 0};
    } else {
        rm_psychro_coil_loads_u out = {0};
        status = rm_psychro_coil_loads_si_u(m[0], m[1], m[2], m[3], m[4], m[5], &out);
        expected[0] = out.condensate_flow; expected[1] = out.total;
        expected[2] = out.sensible; expected[3] = out.latent; expected[4] = out.sensible_heat_ratio;
    }
    return status;
}

static void measured_process_errors(union measured_fn fn, int mix, double *v,
                                     XLOPER12 *s, const char *key) {
    for (int i = 0; i < (mix ? 7 : 6); ++i) {
        double const saved = v[i];
        v[i] = NAN;
        measured_error(measured_process_call(fn, mix, v, s), xlerrNum, key);
        v[i] = saved;
    }
    for (size_t i = 0; i < 6; ++i) {
        s[i].val.num = -1;
        measured_error(measured_process_call(fn, mix, v, s), xlerrNum, key);
        s[i].xltype = xltypeStr;
        measured_error(measured_process_call(fn, mix, v, s), xlerrValue, key);
        s[i].xltype = xltypeMissing;
    }
    const XLOPER12 *got = measured_process_call(fn, mix, v, s);
    check(got->xltype == xltypeMulti, "process blank spreads accepted", key);
    if (got->xltype == xltypeMulti) {
        for (int i = 0; i < (mix ? 6 : 5); ++i) {
            check(got->val.array.lparray[(size_t)i * 3 + 1].val.num == 0,
                  "process blank spreads exact", key);
        }
    }
}

static void measured_process_case(HMODULE xll, int mix, double *v) {
    const char *key = mix ? "xll_mix_streams_si_u" : "xll_coil_loads_si_u";
    union measured_fn const fn = {.generic = GetProcAddress(xll, key)};
    check(fn.generic != NULL, "measured process export", key);
    if (fn.generic == NULL) { return; }
    static const double spreads[2][6] = {
        {0.01, 0.2, 0.0002, 0.01, 0.2, 0.0002},
        {0.01, 0.2, 0.0002, 0.2, 0.0002, 0.5}};
    rm_measured m[6];
    XLOPER12 s[6];
    for (size_t i = 0; i < ARRAY_LEN(m); ++i) {
        /* The same input deviations as process() in tests/c/capi_comfort_u.c. */
        double const sd = spreads[mix ? 0 : 1][i];
        m[i] = (rm_measured){v[i], sd};
        s[i] = (XLOPER12){.val = {.num = sd}, .xltype = xltypeNum};
    }
    rm_measured_out expected[6] = {0};
    int32_t const status = measured_process_expected(mix, m, v, expected);
    const XLOPER12 *got = measured_process_call(fn, mix, v, s);
    if (status != 0) { measured_error(got, xlerrNum, key); return; }
    for (int i = 0; i < (mix ? 6 : 5); ++i) {
        measured_row(got, i, expected[i].value, expected[i].std_dev, expected[i].note, key);
    }
    measured_process_errors(fn, mix, v, s, key);
}

static void measured_process_fixtures(HMODULE xll) {
    FILE *file = fopen("tests/fixtures/process/si_process.jsonl", "r");
    check(file != NULL, "measured process fixture opened", "process uncertainty");
    if (file == NULL) { return; }
    char line[4096];
    unsigned counts[2] = {0};
    while (fgets(line, sizeof line, file) != NULL) {
        int const mix = strstr(line, "\"function\": \"mix_streams\"") != NULL;
        if (!mix && strstr(line, "\"function\": \"coil_loads\"") == NULL) { continue; }
        const char *inputs = strstr(line, "\"inputs\"");
        double v[7] = {0};
        const char *keys = mix ? "m1,t1,w1,m2,t2,w2,pressure" : "m,t_in,w_in,t_out,w_out,t_condensate";
        int const parsed = inputs != NULL && process_values(inputs, keys, v) == (mix ? 7 : 6);
        check(parsed, "measured process fixture parsed", "process uncertainty");
        if (!parsed) { continue; }
        ++counts[mix ? 0 : 1];
        measured_process_case(xll, mix, v);
    }
    check(ferror(file) == 0, "measured process fixture read", "process uncertainty");
    (void)fclose(file);
    check(counts[0] > 0 && counts[1] > 0, "both measured processes replayed", "process uncertainty");
}

#define MEASURED_REGISTER(name, id, shape, args, help, ...) \
    check_registered("xll_" #name, "PSYCHRO." id, TYPE_##shape);
static size_t check_comfort_uncertain(HMODULE xll) {
    XLL_COMFORT_UNCERTAIN_UDF_LIST(MEASURED_REGISTER)
    measured_comfort_fixtures(xll);
    measured_process_fixtures(xll);
    /* Example inputs from process() in tests/c/capi_comfort_u.c. */
    double mix[7] = {1, 5, 0.004, 2, 25, 0.010, 101325};
    double coil[6] = {1, 30, 0.014, 12, 0.0085, 12};
    measured_process_case(xll, 1, mix);
    measured_process_case(xll, 0, coil);
    puts("Comfort/process uncertainty replay: 14 functions checked");
    return 14;
}
#undef MEASURED_REGISTER
