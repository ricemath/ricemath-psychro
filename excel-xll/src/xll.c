/* The ricemath psychro XLL: Excel worksheet functions over the C library. */
/* windows.h goes first; the headers after it name what this file uses from it. */
#include <windows.h> // IWYU pragma: keep

#include <libloaderapi.h>
#include <minwindef.h>

#include <stddef.h>
#include <stdint.h>
#include <string.h>
#include <wchar.h>

#include "ricemath_psychro.h"
#include "udf_list.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define ARRAY_LEN(a) (sizeof(a) / sizeof((a)[0]))
/* A counted string holds at most 255 characters here. */
#define TEXT_MAX 255
#define ARGS_MAX 3
#define REGISTER_COUNT (10 + ARGS_MAX)

XLL_EXPORT int WINAPI xlAutoOpen(void);
XLL_EXPORT int WINAPI xlAutoClose(void);
XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);

static xll_callback12 excel12v;

static _Thread_local XLOPER12 result;

static XLOPER12 *error_result(int32_t error) {
    result.val.err = error;
    result.xltype = xltypeErr;
    return &result;
}

/* A status of the C library: its four input and value kinds are #NUM!. */
static XLOPER12 *status_result(int32_t status) {
    int32_t const kind = rm_psychro_error_kind(status);
    return error_result(kind >= 1 && kind <= 4 ? xlerrNum : xlerrValue);
}

typedef int32_t (*fn_b3r1)(double, double, double, double *);
typedef int32_t (*fn_b3r7)(double, double, double, double *, double *, double *, double *, double *,
                           double *, double *);

static XLOPER12 *call_B3R1(fn_b3r1 function, double a, double b, double c) {
    double out = 0.0;
    int32_t const status = function(a, b, c, &out);
    if (status != 0) {
        return status_result(status);
    }
    result.val.num = out;
    result.xltype = xltypeNum;
    return &result;
}

static XLOPER12 *call_B3R7(fn_b3r7 function, double a, double b, double c) {
    static _Thread_local XLOPER12 cells[7];
    double out[7] = {0.0};
    int32_t const status =
        function(a, b, c, &out[0], &out[1], &out[2], &out[3], &out[4], &out[5], &out[6]);
    if (status != 0) {
        return status_result(status);
    }
    for (size_t i = 0; i < ARRAY_LEN(cells); ++i) {
        cells[i].val.num = out[i];
        cells[i].xltype = xltypeNum;
    }
    result.val.array.lparray = cells;
    result.val.array.rows = 1;
    result.val.array.columns = (int32_t)ARRAY_LEN(cells);
    result.xltype = xltypeMulti;
    return &result;
}

#define DEFINE_UDF(name, id, shape, args, help, h1, h2, h3)            \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c) { \
        return call_##shape(rm_psychro_##name, a, b, c);               \
    }
XLL_UDF_LIST(DEFINE_UDF)

struct udf {
    const char *procedure;
    const char *excel_name;
    const char *args;
    const char *help;
    const char *arg_help[ARGS_MAX];
};

#define UDF_ROW(name, id, shape, args, help, h1, h2, h3) \
    {"xll_" #name, "PSYCHRO." id, args, help, {h1, h2, h3}},
static const struct udf udfs[] = {XLL_UDF_LIST(UDF_ROW)};

/* Make a counted string of ASCII text in `buffer`, cut at TEXT_MAX characters. */
static XLOPER12 text(XCHAR buffer[TEXT_MAX + 1], const char *source) {
    size_t length = strlen(source);
    if (length > TEXT_MAX) {
        length = TEXT_MAX;
    }
    for (size_t i = 0; i < length; ++i) {
        buffer[i + 1] = (XCHAR)(unsigned char)source[i];
    }
    buffer[0] = (XCHAR)length;
    XLOPER12 oper = {.xltype = xltypeStr};
    oper.val.str = buffer;
    return oper;
}

static int register_udf(const XLOPER12 *module, const struct udf *row) {
    static XCHAR buffers[REGISTER_COUNT][TEXT_MAX + 1];
    XLOPER12 opers[REGISTER_COUNT];
    XLOPER12 *pointers[REGISTER_COUNT];
    XLOPER12 id = {.xltype = xltypeMissing};

    /* "QBBB$" fits every shape so far; $ = thread safe. NULL: set below or missing. */
    const char *const texts[REGISTER_COUNT] = {
        NULL,        row->procedure,   "QBBB$",          row->excel_name,  row->args,
        NULL,        "ricemath psychro", NULL,           NULL,             row->help,
        row->arg_help[0], row->arg_help[1], row->arg_help[2]};

    for (size_t i = 0; i < ARRAY_LEN(opers); ++i) {
        opers[i] = texts[i] != NULL ? text(buffers[i], texts[i])
                                    : (XLOPER12){.xltype = xltypeMissing};
        pointers[i] = &opers[i];
    }
    opers[0] = *module;
    opers[5] = (XLOPER12){.val = {.num = 1.0}, .xltype = xltypeNum}; /* a worksheet function */
    return excel12v(xlfRegister, REGISTER_COUNT, pointers, &id) == xlretSuccess &&
           id.xltype != xltypeErr;
}

XLL_EXPORT int WINAPI xlAutoOpen(void) {
    union {
        FARPROC generic;
        xll_callback12 typed;
    } entry;
    entry.generic = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    excel12v = entry.typed;
    if (excel12v == NULL) {
        return 0;
    }

    XLOPER12 module = {.xltype = xltypeMissing};
    if (excel12v(xlGetName, 0, NULL, &module) != xlretSuccess) {
        return 0;
    }
    int registered = 1;
    for (size_t i = 0; i < ARRAY_LEN(udfs); ++i) {
        registered &= register_udf(&module, &udfs[i]);
    }
    XLOPER12 *pointers[1] = {&module};
    (void)excel12v(xlFree, 1, pointers, NULL);
    return registered;
}

XLL_EXPORT int WINAPI xlAutoClose(void) {
    return 1;
}

XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[TEXT_MAX + 1];
    static XLOPER12 info;
    int const wants_name =
        action != NULL && ((action->xltype == xltypeNum && (int32_t)action->val.num == 1) ||
                           (action->xltype == xltypeInt && action->val.w == 1));
    if (!wants_name) {
        return error_result(xlerrValue);
    }
    info = text(name, "ricemath psychro");
    return &info;
}