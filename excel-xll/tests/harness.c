/* A stand-in for Excel: loads the XLL, records its registrations and calls its UDFs.
 * Usage: harness.exe <xll> [<fixture results> <fixture folder>] (the last two are for replay). */
/* windows.h goes first; the headers after it name what this file uses from it. */
#include <windows.h> // IWYU pragma: keep

#include <errhandlingapi.h>
#include <libloaderapi.h>
#include <minwindef.h>
#include <stringapiset.h>
#include <wchar.h>
#include <winnls.h>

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
    size_t length = 0;
    if (oper->xltype == xltypeStr) {
        size_t const counted = (size_t)oper->val.str[0];
        while (length < counted && length < NAME_MAX_LEN - 1) {
            out[length] = (char)oper->val.str[length + 1];
            ++length;
        }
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

static union entry find(HMODULE xll, const char *procedure) {
    union entry const found = {.generic = GetProcAddress(xll, procedure)};
    check(found.generic != NULL, "exported", procedure);
    return found;
}

struct inputs {
    const char *name;
    double valid[3];
    double invalid[3];
};

/* IP inputs: one valid and one invalid set for each UDF. */
static const struct inputs cases[] = {
    {"calc_from_rel_hum_ip", {77.0, 0.5, 14.696}, {77.0, 1.5, 14.696}},
    {"calc_from_t_dew_point_ip", {77.0, 55.0, 14.696}, {77.0, 90.0, 14.696}},
    {"calc_from_t_wet_bulb_ip", {77.0, 65.0, 14.696}, {77.0, 90.0, 14.696}},
    {"degree_of_saturation_ip", {77.0, 0.01, 14.696}, {77.0, -1.0, 14.696}},
};

static const struct inputs *find_case(const char *name) {
    for (size_t i = 0; i < ARRAY_LEN(cases); ++i) {
        if (strcmp(cases[i].name, name) == 0) {
            return &cases[i];
        }
    }
    check(0, "no inputs in the harness", name);
    return NULL;
}

/* `out` holds the `count` values of the C function for the valid input. */
static void run_udf(union entry found, const struct inputs *in, const double *out, size_t count) {
    if (found.generic == NULL) {
        return;
    }
    const double *v = in->valid;
    const XLOPER12 *got = found.udf(v[0], v[1], v[2]);
    if (count > 1) {
        int const is_row = got->xltype == xltypeMulti && got->val.array.rows == 1 &&
                           got->val.array.columns == (int32_t)count;
        check(is_row, "a row of values", in->name);
        count = is_row ? count : 0;
        got = is_row ? got->val.array.lparray : got;
    }
    for (size_t i = 0; i < count; ++i) {
        check(got[i].xltype == xltypeNum && memcmp(&got[i].val.num, &out[i], sizeof out[i]) == 0,
              "bits of the C function", in->name);
    }
    v = in->invalid;
    got = found.udf(v[0], v[1], v[2]);
    check(got->xltype == xltypeErr && got->val.err == xlerrNum, "#NUM! for invalid input",
          in->name);
}

#define COUNT_B3R1 1
#define COUNT_B3R7 7
#define OUT_B3R1 &out[0]
#define OUT_B3R7 &out[0], &out[1], &out[2], &out[3], &out[4], &out[5], &out[6]

#define RUN_TEST(name, id, shape, args, help, h1, h2, h3)                            \
    {                                                                                \
        check_registered("xll_" #name, "PSYCHRO." id);                               \
        const struct inputs *const in = find_case(#name);                            \
        if (in != NULL) {                                                            \
            const double *const v = in->valid;                                       \
            double out[COUNT_##shape] = {0.0};                                       \
            check(rm_psychro_##name(v[0], v[1], v[2], OUT_##shape) == 0,             \
                  "C function accepts the input", in->name);                         \
            run_udf(find(xll, "xll_" #name), in, out, COUNT_##shape);                \
        }                                                                            \
        ++rows;                                                                      \
    }

int main(int argc, char **argv) {
    if (argc < 2) {
        puts("usage: harness.exe <xll> [<fixture results> <fixture folder>]");
        return 2;
    }
    wchar_t path[MAX_PATH];
    HMODULE const xll = MultiByteToWideChar(CP_ACP, 0, argv[1], -1, path, MAX_PATH) == 0
                            ? NULL
                            : LoadLibraryW(path);
    if (xll == NULL) {
        printf("FAIL: cannot load %s (error %lu)\n", argv[1], GetLastError());
        return 1;
    }
    union entry const open = find(xll, "xlAutoOpen");
    union entry const close = find(xll, "xlAutoClose");
    check(open.generic != NULL && open.automatic() == 1, "returns 1", "xlAutoOpen");

    size_t rows = 0;
    XLL_UDF_LIST(RUN_TEST)
    check(seen_count == rows, "one registration for each row", "xlAutoOpen");
    check(close.generic != NULL && close.automatic() == 1, "returns 1", "xlAutoClose");

    /* msvcrt has no %zu. */
    printf("XLL harness: %u UDFs, %d checks, %d failures\n", (unsigned)rows, checks, failures);
    return failures == 0 ? 0 : 1;
}
