/* Comfort replay uses the same committed oracle table as tests/c/capi_comfort.c.
 * The or-air functions replay their strict counterparts' rows. Humidex RH inputs
 * are obtained from each dew point with the core C conversion, not the XLL. */
#include "ricemath_psychro_comfort.h"

struct comfort_row {
    const char *name;
    int nargs;
};
#define COMFORT_ROW(name, id, shape, args, help, h1, h2, h3) {#name, NARGS_##shape},
static const struct comfort_row comfort_rows[] = {XLL_COMFORT_UDF_LIST(COMFORT_ROW)};
#undef COMFORT_ROW

static const XLOPER12 *comfort_call(HMODULE xll, const char *name, const double *v, int nargs) {
    char procedure[NAME_MAX_LEN];
    (void)snprintf(procedure, sizeof procedure, "xll_%s", name);
    union udf_fn const fn = {.generic = GetProcAddress(xll, procedure)};
    return call_udf(fn, nargs, v);
}

static void comfort_value(HMODULE xll, const char *name, const double *v, int nargs,
                          double expected) {
    const XLOPER12 *got = comfort_call(xll, name, v, nargs);
    /* Same relative tolerance and floor as tests/c/capi_comfort.c. */
    double const scale = fmax(fabs(expected), 1e-3);
    check(got->xltype == xltypeNum && fabs(got->val.num - expected) <= 1e-9 * scale,
          "comfort fixture value", name);
}

static int32_t comfort_band(double h) {
    if (h < 20) { return 0; }
    if (h < 30) { return 1; }
    if (h < 40) { return 2; }
    return h <= 45 ? 3 : 4;
}

static void comfort_fixture_row(HMODULE xll, const char *name, double a, double b,
                                double expected) {
    double const v[2] = {a, b};
    comfort_value(xll, name, v, 2, expected);
    if (strncmp(name, "humidex", 7) != 0) {
        char fallback[NAME_MAX_LEN + sizeof "_or_air"];
        (void)snprintf(fallback, sizeof fallback, "%s_or_air", name);
        comfort_value(xll, fallback, v, 2, expected);
    } else {
        double rh = 0;
        int32_t const status = rm_psychro_rel_hum_from_t_dew_point_si(a, b, &rh);
        double const from_rh[2] = {a, rh};
        check(status == 0, "convert fixture dew point to RH", name);
        comfort_value(xll, "humidex_from_rh", from_rh, 2, expected);
        comfort_value(xll, "humidex_band", &expected, 1, (double)comfort_band(expected));
    }
    if (strcmp(name, "heat_index_f") == 0) {
        comfort_value(xll, "heat_index_in_fitted_range", v, 2, 1);
    }
}

static int comfort_parse(const char *line, char name[NAME_MAX_LEN], double v[3]) {
    size_t const length = strcspn(line, " \t");
    if (length == 0 || length >= NAME_MAX_LEN) { return 0; }
    memcpy(name, line, length);
    name[length] = '\0';
    /* The same table also contains uncertainty rows, outside this scalar replay. */
    if (has_suffix(name, length, "_u")) { return 2; }
    const char *cursor = line + length;
    for (size_t i = 0; i < 3; ++i) {
        char *end = NULL;
        v[i] = strtod(cursor, &end);
        if (cursor == end) { return 0; }
        cursor = end;
    }
    return strspn(cursor, " \t\r\n") == strlen(cursor);
}

static void comfort_fixtures(HMODULE xll) {
    static const char *const names[] = {
        "heat_index_f", "heat_index_c", "wind_chill_f", "wind_chill_c", "humidex"};
    unsigned counts[ARRAY_LEN(names)] = {0};
    FILE *file = fopen("tests/fixtures/comfort/comfort.tsv", "r");
    check(file != NULL, "comfort fixture opened", "comfort");
    if (file == NULL) { return; }
    char line[1024];
    while (fgets(line, sizeof line, file) != NULL) {
        char name[NAME_MAX_LEN];
        double v[3] = {0};
        if (line[0] == '#') { continue; }
        int const parsed = comfort_parse(line, name, v);
        check(parsed != 0, "comfort row parsed", "comfort");
        if (parsed == 0 || parsed == 2) { continue; }
        size_t index = 0;
        while (index < ARRAY_LEN(names) && strcmp(name, names[index]) != 0) { ++index; }
        check(index < ARRAY_LEN(names), "known comfort function", name);
        if (index == ARRAY_LEN(names)) { continue; }
        ++counts[index];
        comfort_fixture_row(xll, name, v[0], v[1], v[2]);
    }
    check(ferror(file) == 0, "comfort fixture read", "comfort");
    (void)fclose(file);
    for (size_t i = 0; i < ARRAY_LEN(names); ++i) {
        check(counts[i] >= 200, "200 fixture rows per function", names[i]);
    }
}

/* Boundary cases from the comfort C/Rust tests, including NaN integer results. */
static void comfort_boundaries(HMODULE xll) {
    static const double fallback[][2] = {{70, 0.9}, {20, 0.9}, {60, 10}, {20, 10}, {0, 1}};
    static const char *const names[] = {"heat_index_f_or_air", "heat_index_c_or_air",
        "wind_chill_f_or_air", "wind_chill_c_or_air", "wind_chill_c_or_air"};
    for (size_t i = 0; i < ARRAY_LEN(names); ++i) {
        comfort_value(xll, names[i], fallback[i], 2, fallback[i][0]);
    }
    static const double bands[] = {19.9, 20, 29.5, 30, 40, 45, 45.1};
    for (size_t i = 0; i < ARRAY_LEN(bands); ++i) {
        comfort_value(xll, "humidex_band", &bands[i], 1, (double)comfort_band(bands[i]));
    }
    double const nan_input[2] = {NAN, 0.5};
    double const outside[2] = {70, 0.85};
    comfort_value(xll, "humidex_band", nan_input, 1, 0);
    comfort_value(xll, "heat_index_in_fitted_range", nan_input, 2, 0);
    comfort_value(xll, "heat_index_in_fitted_range", outside, 2, 0);
    for (size_t i = 0; i < ARRAY_LEN(comfort_rows); ++i) {
        if (strcmp(comfort_rows[i].name, "humidex_band") == 0 ||
            strcmp(comfort_rows[i].name, "heat_index_in_fitted_range") == 0) { continue; }
        const XLOPER12 *got = comfort_call(xll, comfort_rows[i].name, nan_input, 2);
        check(got->xltype == xltypeErr && got->val.err == xlerrNum,
              "#NUM! for nonfinite input", comfort_rows[i].name);
    }
    static const double invalid[][2] = {{70, 0.5}, {20, 25}, {60, 10}, {30, 1.5}};
    static const char *const strict[] = {"heat_index_f", "humidex", "wind_chill_f", "humidex_from_rh"};
    for (size_t i = 0; i < ARRAY_LEN(strict); ++i) {
        const XLOPER12 *got = comfort_call(xll, strict[i], invalid[i], 2);
        check(got->xltype == xltypeErr && got->val.err == xlerrNum,
              "#NUM! for invalid input", strict[i]);
    }
}

#define COMFORT_REGISTER(name, id, shape, args, help, h1, h2, h3) \
    check_registered("xll_" #name, "PSYCHRO." id, TYPE_##shape);
static size_t check_comfort(HMODULE xll) {
    XLL_COMFORT_UDF_LIST(COMFORT_REGISTER)
    comfort_fixtures(xll);
    comfort_boundaries(xll);
    printf("Comfort replay: %u functions checked\n", (unsigned)ARRAY_LEN(comfort_rows));
    return ARRAY_LEN(comfort_rows);
}
#undef COMFORT_REGISTER
