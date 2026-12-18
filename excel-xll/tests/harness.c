/* A stand-in for Excel: loads the XLL, records its registrations and calls its UDFs.
 * Usage: harness.exe <xll> [<fixture results> <fixture folder>] (the last two are for replay). */
#include <windows.h> // IWYU pragma: keep
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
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

/* Replay of the fixture results file through the registered UDFs. A line is:
 *   F64 <function> <ip|si> <input bits> <code> <output bits or -> <kind> <input>
 * F32 lines are for the f32 UDFs (part 4). The line END <n> closes the file. */
#define REPLAY_LINE_MAX 4096
#define REPLAY_FIELDS 8
#define REPLAY_VALUES 8
#define REPLAY_SHOWN 10

struct replay_row {
    const char *key; /* the C function without rm_psychro_, such as dry_air_density_ip */
    int nargs;
    int count;
};
#define REPLAY_ROW(name, id, shape, args, help, h1, h2, h3) {#name, NARGS_##shape, COUNT_##shape},
static const struct replay_row replay_rows[] = {XLL_UDF_LIST(REPLAY_ROW)};

struct replay_totals {
    unsigned lines, replayed, differences, unregistered, other_kind;
    int ended;
};

/* Split `line` at spaces into `fields`; returns the field count. */
static size_t split_fields(char *line, char *fields[REPLAY_FIELDS]) {
    size_t count = 0;
    char *cursor = line;
    while (*cursor != '\0' && count < REPLAY_FIELDS) {
        fields[count++] = cursor;
        while (*cursor != '\0' && *cursor != ' ' && *cursor != '\n' && *cursor != '\r') {
            ++cursor;
        }
        if (*cursor != '\0') {
            *cursor++ = '\0';
        }
    }
    return count;
}

/* Hex values separated by commas; a lone - is none. Returns the number of values, or -1. */
static int parse_bits(const char *text, uint64_t out[REPLAY_VALUES]) {
    int count = 0;
    if (strcmp(text, "-") == 0) {
        return 0;
    }
    while (*text != '\0' && count < REPLAY_VALUES) {
        char *end = NULL;
        out[count++] = strtoull(text, &end, 16);
        if (end == text || (*end != ',' && *end != '\0')) {
            return -1;
        }
        text = *end == ',' ? end + 1 : end;
    }
    return *text == '\0' ? count : -1;
}

static double from_bits(uint64_t pattern) {
    double value = 0.0;
    memcpy(&value, &pattern, sizeof value);
    return value;
}

/* The mapped error of a nonzero status code: kinds 1 to 4 are #NUM!, else #VALUE!. */
static int32_t mapped_error(const char *code) {
    long const kind = strtol(code, NULL, 10);
    return kind >= 1 && kind <= 4 ? xlerrNum : xlerrValue;
}

/* The calc_ fixture rows echo the known input in the struct; the C export has no such output.
 * Returns the index of that value in the row, or -1 for other functions. */
static int echoed_slot(const char *key) {
    if (strncmp(key, "calc_from_rel_hum_", 18) == 0) {
        return 3;
    }
    if (strncmp(key, "calc_from_t_dew_point_", 22) == 0) {
        return 2;
    }
    if (strncmp(key, "calc_from_t_wet_bulb_", 21) == 0) {
        return 1;
    }
    return -1;
}

/* Remove value `slot` of `out`; returns the new count. */
static int drop_slot(uint64_t out[REPLAY_VALUES], int count, int slot) {
    for (int i = slot; i + 1 < count; ++i) {
        out[i] = out[i + 1];
    }
    return count - 1;
}

/* 1 when the UDF result `got` is what the line says. */
static int replay_matches(const XLOPER12 *got, const char *code, const uint64_t *out, int count,
                          int expected) {
    if (strcmp(code, "0") != 0) {
        return got->xltype == xltypeErr && got->val.err == mapped_error(code);
    }
    if (count != expected) {
        return 0;
    }
    if (count > 1) {
        if (got->xltype != xltypeMulti || got->val.array.rows != 1 ||
            got->val.array.columns != count) {
            return 0;
        }
        got = got->val.array.lparray;
    }
    for (int i = 0; i < count; ++i) {
        if (got[i].xltype != xltypeNum || bits(got[i].val.num) != out[i]) {
            return 0;
        }
    }
    return 1;
}

/* Replay one F64 line; `fn` is the UDF of row `row`. Returns 1 when it differs. */
static int replay_line(union udf_fn fn, const struct replay_row *row, char *fields[REPLAY_FIELDS]) {
    uint64_t in[REPLAY_VALUES] = {0};
    uint64_t out[REPLAY_VALUES] = {0};
    int const in_count = parse_bits(fields[3], in);
    int out_count = parse_bits(fields[5], out);
    int const slot = echoed_slot(row->key);
    if (slot >= 0 && out_count == row->count + 1 && strcmp(fields[4], "0") == 0) {
        out_count = drop_slot(out, out_count, slot);
    }
    if (in_count != row->nargs || out_count < 0) {
        return 1;
    }
    double v[3] = {0.0, 0.0, 0.0};
    for (int i = 0; i < in_count; ++i) {
        v[i] = from_bits(in[i]);
    }
    return !replay_matches(call_udf(fn, row->nargs, v), fields[4], out, out_count, row->count);
}

static int find_row(const char *name, const char *variant) {
    char key[NAME_MAX_LEN];
    if (snprintf(key, sizeof key, "%s_%s", name, variant) >= (int)sizeof key) {
        return -1;
    }
    for (size_t i = 0; i < ARRAY_LEN(replay_rows); ++i) {
        if (strcmp(replay_rows[i].key, key) == 0) {
            return (int)i;
        }
    }
    return -1;
}

/* Count one line into the totals; replay it when its UDF is registered. */
static void replay_one(HMODULE xll, char *line, struct replay_totals *totals,
                       union udf_fn found[ARRAY_LEN(replay_rows)]) {
    char *fields[REPLAY_FIELDS] = {NULL};
    ++totals->lines;
    totals->ended = strncmp(line, "END ", 4) == 0;
    if (split_fields(line, fields) < REPLAY_FIELDS || strcmp(fields[0], "F64") != 0) {
        ++totals->other_kind;
        return;
    }
    int const index = find_row(fields[1], fields[2]);
    if (index < 0) {
        ++totals->unregistered;
        return;
    }
    size_t const at = (size_t)index;
    if (found[at].generic == NULL) {
        char procedure[NAME_MAX_LEN];
        (void)snprintf(procedure, sizeof procedure, "xll_%s", replay_rows[at].key);
        found[at].generic = GetProcAddress(xll, procedure);
    }
    ++checks;
    ++totals->replayed;
    if (found[at].generic == NULL || replay_line(found[at], &replay_rows[at], fields)) {
        ++failures;
        ++totals->differences;
        if (totals->differences <= REPLAY_SHOWN) {
            printf("FAIL: replay line %u: %s differs from the results file\n", totals->lines,
                   replay_rows[at].key);
        }
    }
}

/* Replay the results file. A missing file is a failure. */
static void replay_results(HMODULE xll, const char *path) {
    FILE *file = fopen(path, "r");
    static char line[REPLAY_LINE_MAX];
    static union udf_fn found[ARRAY_LEN(replay_rows)];
    struct replay_totals totals = {0, 0, 0, 0, 0, 0};
    check(file != NULL, "cannot open the results file", path);
    if (file == NULL) {
        return;
    }
    while (fgets(line, sizeof line, file) != NULL) {
        replay_one(xll, line, &totals, found);
    }
    (void)fclose(file);
    check(totals.lines > 1 && totals.ended, "results file ends with END", path);
    printf("Replay: %u lines, %u replayed, %u differences, %u of functions not registered yet, "
           "%u other (F32, END)\n",
           totals.lines, totals.replayed, totals.differences, totals.unregistered,
           totals.other_kind);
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
    XLL_UDF_LIST(RUN_TEST)
    check(seen_count == rows, "one registration for each row", "xlAutoOpen");
    check(close.automatic != NULL && close.automatic() == 1,"returns 1", "xlAutoClose");
    if (argc >= 3) {
        replay_results(xll, argv[2]);
    }
    printf("XLL harness: %u UDFs, %d checks, %d failures\n", (unsigned)rows, checks, failures); // no %zu
    return failures == 0 ? 0 : 1;
}
