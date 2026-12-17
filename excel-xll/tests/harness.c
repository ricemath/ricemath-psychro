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

/* A UDF takes one, two or three doubles. */
union udf_fn {
    FARPROC generic;
    XLOPER12 *(*one)(double);
    XLOPER12 *(*two)(double, double);
    XLOPER12 *(*three)(double, double, double);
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

#define DEFINE_TEST(name, id, shape, args, help, h1, h2, h3)                                     \
    static int32_t c_##name(const double *v, double *out) {                                      \
        float fl[COUNT_B3R7] = {0.0F};                                                           \
        (void)fl;                                                                                \
        return CALL_##shape(name, v, out);                                                       \
    }                                                                                            \
    static void test_##name(HMODULE xll) {                                                       \
        double valid[3] = {0.0, 0.0, 0.0};                                                       \
        double invalid[3] = {INVALID_INPUT, INVALID_INPUT, INVALID_INPUT};                       \
        sample_inputs(args, strcmp(&#name[strlen(#name) - 2], "si") == 0, valid);                \
        check_registered("xll_" #name, "PSYCHRO." id, TYPE_##shape);                             \
        run_udf(xll, "xll_" #name, NARGS_##shape, valid, invalid, c_##name, COUNT_##shape);      \
    }
XLL_UDF_LIST(DEFINE_TEST)

#define RUN_TEST(name, id, shape, args, help, h1, h2, h3) test_##name(xll), ++rows;

#include "replay.c" // NOLINT(bugprone-suspicious-include)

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
    XLL_UDF_LIST(RUN_TEST)
    check(seen_count == rows, "one registration for each row", "xlAutoOpen");
    check(close.automatic != NULL && close.automatic() == 1,"returns 1", "xlAutoClose");
    if (argc >= 3) {
        replay_results(xll, argv[2]);
    }
    printf("XLL harness: %u UDFs, %d checks, %d failures\n", (unsigned)rows, checks, failures); // no %zu
    return failures == 0 ? 0 : 1;
}
