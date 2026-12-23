/* Reference replay and cell behavior of the uncertainty UDFs, included by harness.c. */
#include <math.h>
#include <stdlib.h>

union uncertain_fn {
    FARPROC generic;
    XLOPER12 *(*one)(double, const XLOPER12 *);
    XLOPER12 *(*two)(double, double, const XLOPER12 *, const XLOPER12 *);
    XLOPER12 *(*three)(double, double, double, const XLOPER12 *, const XLOPER12 *, const XLOPER12 *);
};

static const XLOPER12 *call_uncertain(HMODULE xll, const char *key, int n, const double *v,
                                    const XLOPER12 *s) {
    union uncertain_fn const fn = {.generic = GetProcAddress(xll, key)};
    static const XLOPER12 absent = {.xltype = xltypeMissing};
    
    if (n == 1 && fn.one != NULL) { return fn.one(v[0], &s[0]);
}
    if (n == 2 && fn.two != NULL) { return fn.two(v[0], v[1], &s[0], &s[1]);
}
    if (n == 3 && fn.three != NULL) {
        return fn.three(v[0], v[1], v[2], &s[0], &s[1], &s[2]);
    }
    return &absent;
}

static int parse_csv(const char *text, double out[3]) {
    int n = 0;
    const char *cursor = text;
    while (*cursor != '\0' && n < 3) {
        char *end = NULL;
        out[n++] = strtod(cursor, &end);
        if (end == cursor || *end != ',') { break;
}
        cursor = end + 1;
    }
    return n;
}

static int output_index(const char *fn, const char *field) {
    if (strncmp(fn, "calc_from_", 10) != 0) { return 0;
}
    const char *const fields[] = {"hum_ratio", "t_wet_bulb", "t_dew_point", "rel_hum",
        "vap_pres", "moist_air_enthalpy", "moist_air_volume", "degree_of_saturation"};
    int index = 0;
    const int skip = echoed_slot(fn);
    for (int i = 0; i < 8; ++i) {
        if (i == skip) { continue;
}
        if (strcmp(fields[i], field) == 0) { return index;
}
        ++index;
    }
    return -1;
}

static void uncertain_reference_row(HMODULE xll, const char *unit, const char *fn,
                                    const char *field, const char *inputs, const char *grad) {
    double v[3] = {0};
    double g[3] = {0};
    int const n = parse_csv(inputs, v);
    (void)parse_csv(grad, g);
    XLOPER12 s[3] = {0};
    double variance = 0;
    for (int i = 0; i < n; ++i) {
        s[i] = (XLOPER12){.val = {.num = v[i] == 0 ? 1e-4 : fabs(v[i]) * 1e-4}, .xltype = xltypeNum};
        double const term = g[i] * s[i].val.num;
        variance += term * term;
    }
    double const expected = sqrt(variance);
    for (int f32 = 0; f32 < 2; ++f32) {
        char key[256];
        (void)snprintf(key, sizeof key, "xll_%s_%s%s", fn, unit, f32 ? "_f32" : "");
        union udf_fn const plain_fn = {.generic = GetProcAddress(xll, key)};
        const XLOPER12 *plain_value = call_udf(plain_fn, n, v);
        int const index = output_index(key + 4, field);
        if (index < 0) { check(0, "output name", field); continue; }
        double const nominal = plain_value->xltype == xltypeNum ? plain_value->val.num
            : plain_value->val.array.lparray[index].val.num;
        (void)snprintf(key, sizeof key, "xll_%s_%s%s_u", fn, unit, f32 ? "_f32" : "");
        const XLOPER12 *out = call_uncertain(xll, key, n, v, s);
        check(out->xltype == xltypeMulti && out->val.array.columns == 3, "uncertain row", key);
        if (out->xltype != xltypeMulti) { continue;
}
        const XLOPER12 *cell = &out->val.array.lparray[(size_t)index * 3];
        check(cell[0].xltype == xltypeNum && bits(cell[0].val.num) == bits(nominal), "nominal bits", key);
        double const tolerance = f32 ? 1e-4 : 1e-9;
        check(cell[1].xltype == xltypeNum && fabs(cell[1].val.num - expected) <= tolerance * fmax(expected, 1e-300), "reference std_dev", key);
    }
}

static void check_uncertain_reference(HMODULE xll) {
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    check(file != NULL, "reference opens", "uncertainty");
    if (file == NULL) { return;
}
    char line[2048];
    char unit[8];
    char fn[128];
    char field[64];
    char inputs[256];
    char grad[512];
    unsigned rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (line[0] == '#') { continue;
}
        int const count = sscanf(line, "%7s %127s %63s %255s %511s", unit, fn, field, inputs, grad);
        check(count == 5, "reference parses", "uncertainty");
        if (count != 5) { continue;
}
        uncertain_reference_row(xll, unit, fn, field, inputs, grad);
        ++rows;
    }
    (void)fclose(file);
    check(rows > 300, "all reference rows", "uncertainty");
    printf("XLL uncertainty reference: %u rows at f64 and f32\n", rows);
}

static void check_uncertain_cells(HMODULE xll) {
    double const v[3] = {20, 0, 0};
    XLOPER12 s[3] = {{.xltype = xltypeNil}, {.xltype = xltypeMissing}, {.xltype = xltypeMissing}};
    const char *key = "xll_t_kelvin_from_t_celsius_si_u";
    const XLOPER12 *out = call_uncertain(xll, key, 1, v, s);
    check(out->xltype == xltypeMulti && out->val.array.lparray[1].val.num == 0, "empty means exact", key);
    s[0].xltype = xltypeMissing;
    out = call_uncertain(xll, key, 1, v, s);
    check(out->xltype == xltypeMulti && out->val.array.lparray[1].val.num == 0, "missing means exact", key);
    static XCHAR bad_text[] = L"\3bad";
    s[0] = (XLOPER12){.val = {.str = bad_text}, .xltype = xltypeStr};
    out = call_uncertain(xll, key, 1, v, s);
    check(out->xltype == xltypeErr && out->val.err == xlerrValue, "text spread is VALUE", key);
    double const bad[] = {-1, INFINITY, NAN};
    for (size_t i = 0; i < ARRAY_LEN(bad); ++i) {
        s[0] = (XLOPER12){.val = {.num = bad[i]}, .xltype = xltypeNum};
        out = call_uncertain(xll, key, 1, v, s);
        check(out->xltype == xltypeErr && out->val.err == xlerrNum, "bad std_dev", key);
    }
    double const nearby[3] = {25, 0.99, 101325};
    s[0] = (XLOPER12){.val = {.num = 0}, .xltype = xltypeNum};
    s[1] = (XLOPER12){.val = {.num = 0.01}, .xltype = xltypeNum};
    out = call_uncertain(xll, "xll_calc_from_rel_hum_si_u", 3, nearby, s);
    check(out->xltype == xltypeMulti && out->val.array.lparray[2].val.str[0] > 0, "near_limit note", key);
    char warning[NAME_MAX_LEN];
    plain(&out->val.array.lparray[2], warning);
    check(strstr(warning, "rel_hum") != NULL, "warning names input", key);
    double const jump[3] = {2, 0.69, 101325};
    s[0].val.num = 0.05;
    out = call_uncertain(xll, "xll_calc_from_rel_hum_si_u", 3, jump, s);
    check(out->xltype == xltypeMulti && out->val.array.lparray[3].val.err == xlerrNA
          && out->val.array.lparray[4].val.err == xlerrNA && out->val.array.lparray[0].xltype == xltypeNum,
          "unavailable output only", key);
}
