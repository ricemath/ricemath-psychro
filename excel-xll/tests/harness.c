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

typedef XLOPER12 *(*udf3)(double, double, double);
typedef int (*auto_fn)(void);

__declspec(dllexport) int MdCallBack12(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);

struct registration {
    char procedure[NAME_MAX_LEN];
    char type_text[NAME_MAX_LEN];
    char excel_name[NAME_MAX_LEN];
};

static struct registration seen[512];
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
        plain(opers[1], seen[seen_count].procedure);
        plain(opers[2], seen[seen_count].type_text);
        plain(opers[3], seen[seen_count].excel_name);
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
        if (strcmp(seen[i].excel_name, excel_name) == 0) {
            ++matches;
            check(strcmp(seen[i].procedure, procedure) == 0, "procedure name", excel_name);
            check(strcmp(seen[i].type_text, "QBBB$") == 0, "type text", excel_name);
        }
    }
    check(matches == 1, "registered once", excel_name);
}

static int same_bits(const XLOPER12 *cell, double expected) {
    union {
        double number;
        uint64_t bits;
    } const got = {.number = cell->val.num}, want = {.number = expected};
    return cell->xltype == xltypeNum && got.bits == want.bits;
}

static int is_num_error(const XLOPER12 *cell) {
    return cell->xltype == xltypeErr && cell->val.err == xlerrNum;
}

static udf3 find_udf(HMODULE xll, const char *procedure) {
    union {
        FARPROC generic;
        udf3 typed;
    } entry;
    entry.generic = GetProcAddress(xll, procedure);
    check(entry.typed != NULL, "exported", procedure);
    return entry.typed;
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

typedef int32_t (*fn_b3r1)(double, double, double, double *);
typedef int32_t (*fn_b3r7)(double, double, double, double *, double *, double *, double *, double *,
                           double *, double *);

static void run_B3R1(udf3 udf, fn_b3r1 function, const struct inputs *in) {
    const double *v = in->valid;
    double out = 0.0;
    check(function(v[0], v[1], v[2], &out) == 0, "C function accepts the input", in->name);
    check(same_bits(udf(v[0], v[1], v[2]), out), "bits of the C function", in->name);
    v = in->invalid;
    check(is_num_error(udf(v[0], v[1], v[2])), "#NUM! for invalid input", in->name);
}

static void run_B3R7(udf3 udf, fn_b3r7 function, const struct inputs *in) {
    const double *v = in->valid;
    double out[7] = {0.0};
    check(function(v[0], v[1], v[2], &out[0], &out[1], &out[2], &out[3], &out[4], &out[5],
                   &out[6]) == 0,
          "C function accepts the input", in->name);
    const XLOPER12 *got = udf(v[0], v[1], v[2]);
    int const is_row = got->xltype == xltypeMulti && got->val.array.rows == 1 &&
                       got->val.array.columns == (int32_t)ARRAY_LEN(out);
    check(is_row, "a row of seven", in->name);
    for (size_t i = 0; is_row && i < ARRAY_LEN(out); ++i) {
        check(same_bits(&got->val.array.lparray[i], out[i]), "bits of the C function", in->name);
    }
    v = in->invalid;
    check(is_num_error(udf(v[0], v[1], v[2])), "#NUM! for invalid input", in->name);
}

#define DEFINE_TEST(name, id, shape, args, help, h1, h2, h3)  \
    static void test_##name(HMODULE xll) {                    \
        check_registered("xll_" #name, "PSYCHRO." id);        \
        udf3 const udf = find_udf(xll, "xll_" #name);         \
        const struct inputs *const in = find_case(#name);     \
        if (udf != NULL && in != NULL) {                      \
            run_##shape(udf, rm_psychro_##name, in);          \
        }                                                     \
    }
XLL_UDF_LIST(DEFINE_TEST)

#define RUN_TEST(name, id, shape, args, help, h1, h2, h3) \
    test_##name(xll);                                     \
    ++rows;

static auto_fn find_auto(HMODULE xll, const char *procedure) {
    union {
        FARPROC generic;
        auto_fn typed;
    } entry;
    entry.generic = GetProcAddress(xll, procedure);
    return entry.typed;
}

static HMODULE load(const char *file) {
    wchar_t path[MAX_PATH];
    if (MultiByteToWideChar(CP_ACP, 0, file, -1, path, MAX_PATH) == 0) {
        return NULL;
    }
    return LoadLibraryW(path);
}

int main(int argc, char **argv) {
    if (argc < 2) {
        puts("usage: harness.exe <xll> [<fixture results> <fixture folder>]");
        return 2;
    }
    HMODULE const xll = load(argv[1]);
    if (xll == NULL) {
        printf("FAIL: cannot load %s (error %lu)\n", argv[1], GetLastError());
        return 1;
    }
    auto_fn const open = find_auto(xll, "xlAutoOpen");
    auto_fn const close = find_auto(xll, "xlAutoClose");
    check(open != NULL && open() == 1, "returns 1", "xlAutoOpen");

    size_t rows = 0;
    XLL_UDF_LIST(RUN_TEST)
    check(seen_count == rows, "one registration for each row", "xlAutoOpen");
    check(close != NULL && close() == 1, "returns 1", "xlAutoClose");

    /* msvcrt has no %zu. */
    printf("XLL harness: %u UDFs, %d checks, %d failures\n", (unsigned)rows, checks, failures);
    return failures == 0 ? 0 : 1;
}