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
    XLOPER12 *(*udf)(double, double, double);
    int (*automatic)(void);
};

__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);

/* The procedure, type text and Excel name of each registration. */
static char seen[512][3][NAME_MAX_LEN];
static size_t seen_count;
static XCHAR module_name[] = L"\x07xll.xll";
static int checks;
static int failures;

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

static void check_registered(const char *procedure, const char *excel_name) {
    size_t matches = 0;
    for (size_t i = 0; i < seen_count; ++i) {
        if (strcmp(seen[i][2], excel_name) == 0) {
            ++matches;
            check(strcmp(seen[i][0], procedure) == 0, "procedure name", excel_name);
            check(strcmp(seen[i][1], "QBBB$") == 0, "type text", excel_name);
        }
    }
    check(matches == 1, "registered once", excel_name);
}

struct inputs {
    double valid[3];
    double invalid[3];
};

/* IP inputs: one valid and one invalid set for each UDF, named in_<name>. */
static const struct inputs in_calc_from_rel_hum_ip = {{77, 0.5, 14.696}, {77, 1.5, 14.696}};
static const struct inputs in_calc_from_t_dew_point_ip = {{77, 55, 14.696}, {77, 90, 14.696}};
static const struct inputs in_calc_from_t_wet_bulb_ip = {{77, 65, 14.696}, {77, 90, 14.696}};
static const struct inputs in_degree_of_saturation_ip = {{77, 0.01, 14.696}, {77, -1, 14.696}};

/* The bit pattern of a double, so that the comparison is exact. */
static uint64_t bits(double value) {
    uint64_t pattern = 0;
    memcpy(&pattern, &value, sizeof pattern);
    return pattern;
}

/* `out` holds the `count` values of the C function for the valid input. */
static void run_udf(HMODULE xll, const char *procedure, const struct inputs *in, const double *out,
                    size_t count) {
    union entry const found = {.generic = GetProcAddress(xll, procedure)};
    check(found.udf != NULL, "exported", procedure);
    if (found.udf == NULL) {
        return;
    }
    const double *v = in->valid;
    const XLOPER12 *got = found.udf(v[0], v[1], v[2]);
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
    v = in->invalid;
    got = found.udf(v[0], v[1], v[2]);
    check(got->xltype == xltypeErr && got->val.err == xlerrNum, "#NUM! for invalid input",
          procedure);
}

#define DEFINE_TEST(name, id, shape, args, help, h1, h2, h3)                                \
    static void test_##name(HMODULE xll) {                                                  \
        const double *const v = in_##name.valid;                                            \
        double out[COUNT_##shape] = {0.0};                                                  \
        check_registered("xll_" #name, "PSYCHRO." id);                                      \
        check(rm_psychro_##name(v[0], v[1], v[2], OUT_##shape) == 0, "C accepts", #name);   \
        run_udf(xll, "xll_" #name, &in_##name, out, COUNT_##shape);                         \
    }
XLL_UDF_LIST(DEFINE_TEST)

#define RUN_TEST(name, id, shape, args, help, h1, h2, h3) \
    test_##name(xll), ++rows;

int main(int argc, char **argv) {
    XCHAR path[MAX_PATH];
    HMODULE const xll =
        argc < 2 || MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0
            ? NULL
            : LoadLibraryW(path);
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
    /* msvcrt has no %zu. */
    printf("XLL harness: %u UDFs, %d checks, %d failures\n", (unsigned)rows, checks, failures);
    return failures == 0 ? 0 : 1;
}
