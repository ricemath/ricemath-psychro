/* A stand-in for Excel: loads the XLL, records its registrations and calls its UDFs.
 * Usage: harness.exe <xll> [<fixture results> <fixture folder>] (the last two are for replay). */
#include <windows.h> // IWYU pragma: keep
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_psychro.h" // IWYU pragma: keep (used through XLL_UDF_LIST)
#include "udf_list.h"
#include "xll_abi.h"
#define ARRAY_LEN(a) (sizeof(a) / sizeof((a)[0]))
#define NAME_MAX_LEN 64

union entry {
    FARPROC generic;
    int (*automatic)(void);
};

__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);

/* The procedure, type text and Excel name of each registration. */
static char seen[512][3][NAME_MAX_LEN];
static size_t seen_count;
static XCHAR module_name[] = L"\x07xll.xll";
static int checks, failures;

static void check(int passed, const char *what, const char *name) {
    ++checks;
    if (!passed) {
        ++failures;
        printf("FAIL: %s: %s\n", name, what);
    }
}

/* Copy a counted string to a C string, cut to the size of `out`. */
static void plain(const XLOPER12 *oper, char out[NAME_MAX_LEN]) {
    size_t const counted = oper->xltype == xltypeStr ? (size_t)oper->val.str[0] : 0;
    size_t length = 0;
    for (; length < counted && length < NAME_MAX_LEN - 1; ++length) {
        out[length] = (char)oper->val.str[length + 1];
    }
    out[length] = '\0';
}

__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result) {
    if (xlfn == xlGetName && result != NULL) {
        result->val.str = module_name;
        result->xltype = xltypeStr;
    } else if (xlfn == xlfRegister && count >= 4 && seen_count < ARRAY_LEN(seen)) {
        for (size_t i = 0; i < 3; ++i) {
            plain(opers[i + 1], seen[seen_count][i]);
        }
        size_t const length = strlen(seen[seen_count][0]);
        int const measured = length >= 2 && strcmp(seen[seen_count][0] + length - 2, "_u") == 0;
        int const comfort_measured = length >= 6 && strcmp(seen[seen_count][0] + length - 6, "_u_f32") == 0;
        int const extended = strchr(seen[seen_count][1], 'Q') != NULL &&
                             (measured || comfort_measured) && count != 16;
        int expected = measured ? 16 : 17;
        if (extended) { expected = 10 + (int)strlen(seen[seen_count][1]) - 2; }
        check(count == expected, "registration argument count", seen[seen_count][0]);
        ++seen_count;
    } else if (xlfn == xlCoerce && count >= 1 && result != NULL) {
        *result = *opers[0];
    } else if (xlfn != xlFree) {
        return 32; /* any code but success */
    }
    return xlretSuccess;
}

static void check_registered(const char *procedure, const char *excel_name, const char *type) {
    size_t matches = 0;
    for (size_t i = 0; i < seen_count; ++i) {
        if (strcmp(seen[i][2], excel_name) == 0) {
            ++matches;
            check(strcmp(seen[i][0], procedure) == 0, "procedure name", excel_name);
            check(strcmp(seen[i][1], type) == 0, "type text", excel_name);
        }
    }
    check(matches == 1, "registered once", excel_name);
}

/* The bit pattern of a double, so that the comparison is exact. */
static uint64_t bits(double value) {
    uint64_t pattern = 0;
    memcpy(&pattern, &value, sizeof pattern);
    return pattern;
}

/* A UDF takes one to seven doubles. */
union udf_fn {
    FARPROC generic;
    XLOPER12 *(*one)(double);
    XLOPER12 *(*two)(double, double);
    XLOPER12 *(*three)(double, double, double);
    XLOPER12 *(*four)(double, double, double, double);
    XLOPER12 *(*five)(double, double, double, double, double);
    XLOPER12 *(*six)(double, double, double, double, double, double);
    XLOPER12 *(*seven)(double, double, double, double, double, double, double);
};

static const XLOPER12 *call_udf(union udf_fn fn, int nargs, const double *v) {
    static const XLOPER12 none = {.xltype = xltypeMissing};
    if (nargs == 1 && fn.one != NULL) {
        return fn.one(v[0]);
    }
    if (nargs == 2 && fn.two != NULL) {
        return fn.two(v[0], v[1]);
    }
    if (nargs == 3 && fn.three != NULL) {
        return fn.three(v[0], v[1], v[2]);
    }
    if (nargs == 4 && fn.four != NULL) {
        return fn.four(v[0], v[1], v[2], v[3]);
    }
    if (nargs == 5 && fn.five != NULL) {
        return fn.five(v[0], v[1], v[2], v[3], v[4]);
    }
    if (nargs == 6 && fn.six != NULL) {
        return fn.six(v[0], v[1], v[2], v[3], v[4], v[5]);
    }
    if (nargs == 7 && fn.seven != NULL) {
        return fn.seven(v[0], v[1], v[2], v[3], v[4], v[5], v[6]);
    }
    return &none; /* no such UDF: the caller's check of the result type fails */
}

/* One valid input for each argument name, in IP and in SI units. */
struct sample {
    const char *name;
    double ip, si;
};
static const struct sample samples[] = {
    {"t_dry_bulb", 77, 25},   {"rel_hum", 0.5, 0.5},          {"pressure", 14.696, 101325},
    {"hum_ratio", 0.01, 0.01}, {"t_wet_bulb", 65, 18},        {"t_dew_point", 55, 12},
    {"vap_pres", 0.2, 1400},  {"enthalpy", 30, 50000},        {"specific_hum", 0.01, 0.01},
    {"altitude", 1000, 300},  {"station_pressure", 14, 95000}, {"sea_level_pressure", 14.696, 101325},
    {"t_rankine", 537, 298},  {"t_fahrenheit", 77, 25},       {"volume", 13.5, 0.85},
    {"t_kelvin", 537, 298},   {"t_celsius", 77, 25},
};
#define INVALID_INPUT (-1e30)

/* `_si` and `_si_f32` use SI samples. `_ip` and `_ip_f32` use IP samples. */
static int has_suffix(const char *text, size_t length, const char *suffix) {
    size_t const suffix_len = strlen(suffix);
    return length >= suffix_len && strncmp(text + (length - suffix_len), suffix, suffix_len) == 0;
}

static int unit_si(const char *name) {
    size_t const length = strlen(name);
    if (has_suffix(name, length, "_si_f32")) {
        return 1;
    }
    return has_suffix(name, length, "_si");
}

/* The values of the comma separated argument names `args`; `si` selects the unit system. */
static void sample_inputs(const char *args, int si, double v[3]) {
    for (size_t n = 0; n < 3 && *args != '\0'; ++n) {
        size_t const length = strcspn(args, ",");
        v[n] = INVALID_INPUT;
        for (size_t i = 0; i < ARRAY_LEN(samples); ++i) {
            if (strlen(samples[i].name) == length && strncmp(samples[i].name, args, length) == 0) {
                v[n] = si ? samples[i].si : samples[i].ip;
            }
        }
        args += length + (args[length] == ',' ? 1 : 0);
    }
}

/* `out` holds the `count` values of the C function; status is its status. */
static void check_result(const XLOPER12 *got, int32_t status, const double *out, size_t count,
                         const char *procedure) {
    if (status != 0) {
        check(got->xltype == xltypeErr && got->val.err == xlerrNum, "#NUM! for invalid input",
              procedure);
        return;
    }
    if (count > 1) {
        int const is_row = got->xltype == xltypeMulti && got->val.array.rows == 1 &&
                           got->val.array.columns == (int32_t)count;
        check(is_row, "a row of values", procedure);
        count = is_row ? count : 0;
        got = is_row ? got->val.array.lparray : got;
    }
    for (size_t i = 0; i < count; ++i) {
        check(got[i].xltype == xltypeNum && bits(got[i].val.num) == bits(out[i]),
              "bits of the C function", procedure);
    }
}

/* The valid input gives the C bits; the invalid input gives the mapped error of the C status, or
 * the C bits when the C function has no input check (its status is 0). */
static void run_udf(HMODULE xll, const char *procedure, int nargs, const double *valid,
                    const double *invalid, int32_t (*c_call)(const double *, double *),
                    size_t count) {
    union udf_fn const found = {.generic = GetProcAddress(xll, procedure)};
    double out[COUNT_B3R7] = {0.0};
    check(found.generic != NULL, "exported", procedure);
    if (found.generic == NULL) {
        return;
    }
    check(c_call(valid, out) == 0, "C accepts the valid input", procedure);
    check_result(call_udf(found, nargs, valid), 0, out, count, procedure);
    double bad_out[COUNT_B3R7] = {0.0};
    int32_t const status = c_call(invalid, bad_out);
    check_result(call_udf(found, nargs, invalid), status, bad_out, count, procedure);
}

#define UTYPE_B1R1 "QBQ$"
#define UTYPE_B2R1 "QBBQQ$"
#define UTYPE_B3R1 "QBBBQQQ$"
#define UTYPE_B3R7 "QBBBQQQ$"
#define UTYPE_F1R1 "QBQ$"
#define UTYPE_F2R1 "QBBQQ$"
#define UTYPE_F3R1 "QBBBQQQ$"
#define UTYPE_F3R7 "QBBBQQQ$"
#define DEFINE_TEST(name, id, shape, args, help, h1, h2, h3)                                     \
    static int32_t c_##name(const double *v, double *out) {                                      \
        float fl[COUNT_B3R7] = {0.0F};                                                           \
        (void)fl;                                                                                \
        return CALL_##shape(name, v, out);                                                       \
    }                                                                                            \
    static void test_##name(HMODULE xll) {                                                       \
        double valid[3] = {0.0, 0.0, 0.0};                                                       \
        double invalid[3] = {INVALID_INPUT, INVALID_INPUT, INVALID_INPUT};                       \
        sample_inputs(args, unit_si(#name), valid);                                              \
        check_registered("xll_" #name, "PSYCHRO." id, TYPE_##shape);                             \
        check_registered("xll_" #name "_u", "PSYCHRO." id "_U", UTYPE_##shape); \
        run_udf(xll, "xll_" #name, NARGS_##shape, valid, invalid, c_##name, COUNT_##shape);      \
    }
XLL_CORE_UDF_LIST(DEFINE_TEST)

#define RUN_TEST(name, id, shape, args, help, h1, h2, h3) test_##name(xll), ++rows;

#include "replay.h"
#include "uncertain.h"
#include "comfort.h"
#include "process.h"
#include "comfort_uncertain.h"
#include "docs.h"

/* Numeric C exports end in _ip, _si, _ip_f32 or _si_f32. Error helpers and callbacks are not UDFs. */
#define UDF_NAME(name, id, shape, args, help, h1, h2, h3) #name,
static const char *const udf_names[] = {XLL_CORE_UDF_LIST(UDF_NAME)};
#undef UDF_NAME
#define EXPORT_NAME_MAX 80
#define HEADER_LINE_MAX 4096

static int ident_char(char c) {
    int const digit = c >= '0' && c <= '9';
    int const upper = c >= 'A' && c <= 'Z';
    int const lower = c >= 'a' && c <= 'z';
    return digit || upper || lower || c == '_';
}

static int is_numeric_export(const char *text, size_t length) {
    return has_suffix(text, length, "_ip_f32") || has_suffix(text, length, "_si_f32") ||
           has_suffix(text, length, "_ip") || has_suffix(text, length, "_si");
}

static int row_for(const char *export_name) {
    static const char prefix[] = "rm_psychro_";
    const char *bare = export_name;
    if (strncmp(export_name, prefix, sizeof prefix - 1) == 0) {
        bare = export_name + (sizeof prefix - 1);
    }
    for (size_t i = 0; i < ARRAY_LEN(udf_names); ++i) {
        if (strcmp(udf_names[i], bare) == 0) {
            return 1;
        }
    }
    return 0;
}

/* Copy one numeric `rm_psychro_...(` name at `at` into `out`. Returns 1 when it is in scope. */
static int copy_numeric_export(const char *at, char out[EXPORT_NAME_MAX]) {
    size_t length = 0;
    while (ident_char(at[length]) != 0) {
        ++length;
    }
    if (at[length] != '(' || length >= EXPORT_NAME_MAX || is_numeric_export(at, length) == 0) {
        return 0;
    }
    memcpy(out, at, length);
    out[length] = '\0';
    return 1;
}

static size_t exports_on_line(const char *line) {
    size_t found = 0;
    const char *at = strstr(line, "rm_psychro_");
    while (at != NULL) {
        char name[EXPORT_NAME_MAX];
        if (copy_numeric_export(at, name) != 0) {
            ++found;
            check(row_for(name), "missing UDF row", name);
        }
        at = strstr(at + (sizeof "rm_psychro_" - 1), "rm_psychro_");
    }
    return found;
}

/* Every numeric export in the C header has one UDF row. A missing row fails and names the export. */
static void check_c_exports(void) {
    static const char path[] = "capi/generated/ricemath_psychro.h";
    FILE *file = fopen(path, "r");
    char line[HEADER_LINE_MAX];
    size_t found = 0;
    check(file != NULL, "header opened", path);
    if (file == NULL) {
        return;
    }
    while (fgets(line, HEADER_LINE_MAX, file) != NULL) {
        found += exports_on_line(line);
    }
    check(ferror(file) == 0, "header read", path);
    fclose(file);
    check(found == ARRAY_LEN(udf_names), "one row for each numeric export", path);
}

int main(int argc, char **argv) {
    XCHAR path[MAX_PATH];
    int const named = argc >= 2 && MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) != 0;
    HMODULE const xll = named ? LoadLibraryW(path) : NULL;
    if (xll == NULL) {
        puts("FAIL: cannot load the XLL; usage: harness.exe <xll> [<results> <fixtures>]");
        return 1;
    }
    union entry const open = {.generic = GetProcAddress(xll, "xlAutoOpen")};
    union entry const close = {.generic = GetProcAddress(xll, "xlAutoClose")};
    check(open.automatic != NULL && open.automatic() == 1,"returns 1", "xlAutoOpen");
    size_t rows = 0;
    XLL_CORE_UDF_LIST(RUN_TEST)
    size_t const extra_count = check_comfort(xll) + check_process(xll) + check_comfort_uncertain(xll);
    check(seen_count == rows * 2 + extra_count, "one registration for each row", "xlAutoOpen");
    rows += extra_count;
    check(close.automatic != NULL && close.automatic() == 1,"returns 1", "xlAutoClose");
    check_uncertain_reference(xll);
    check_uncertain_cells(xll);
    check_c_exports();
    check_document(xll);
    if (argc >= 3) {
        replay_results(xll, argv[2]);
    }
    printf("XLL harness: %u UDFs, %d checks, %d failures\n", (unsigned)rows, checks, failures); // no %zu
    return failures == 0 ? 0 : 1;
}
