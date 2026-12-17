/* The ricemath psychro XLL: Excel worksheet functions over the C library. */
#include <windows.h> // IWYU pragma: keep

#include <stddef.h>
#include <stdint.h>

#include "ricemath_psychro.h"
#include "udf_list.h"
#include "xll_abi.h"
#define XLL_EXPORT __declspec(dllexport)
#define ARRAY_LEN(a) (sizeof(a) / sizeof((a)[0]))
#define TEXT_MAX 255 /* the most characters of a counted string here */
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

/* One number, a row of `count` numbers, or the error of the C library's status. */
static XLOPER12 *answer(int32_t status, const double *out, int32_t count) {
    static _Thread_local XLOPER12 cells[COUNT_B3R7];
    if (status != 0) {
        /* The four input and value kinds are #NUM!. */
        int32_t const kind = rm_psychro_error_kind(status);
        return error_result(kind >= 1 && kind <= 4 ? xlerrNum : xlerrValue);
    }
    if (count == 1) {
        result.val.num = out[0];
        result.xltype = xltypeNum;
        return &result;
    }
    for (int32_t i = 0; i < count && i < (int32_t)ARRAY_LEN(cells); ++i) {
        cells[i].val.num = out[i];
        cells[i].xltype = xltypeNum;
    }
    result.val.array.lparray = cells;
    result.val.array.rows = 1;
    result.val.array.columns = count;
    result.xltype = xltypeMulti;
    return &result;
}

#define DEFINE_UDF(name, id, shape, args, help, h1, h2, h3)                 \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c);   \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c) {  \
        double out[COUNT_##shape] = {0.0};                                  \
        return answer(rm_psychro_##name(a, b, c, OUT_##shape), out, COUNT_##shape); \
    }
XLL_UDF_LIST(DEFINE_UDF)

/* The arguments of xlfRegister for each UDF. "QBBB$" fits every shape so far; $ = thread safe.
 * NULL: the module name (the first), the function type (the sixth), else no value. */
#define UDF_ROW(name, id, shape, args, help, h1, h2, h3)                              \
    {NULL, #name, "QBBB$", id, args, NULL, "ricemath psychro", NULL, \
     NULL, help, h1, h2, h3},
static const char *const udfs[][REGISTER_COUNT] = {XLL_UDF_LIST(UDF_ROW)};

/* Make a counted string of the ASCII texts `prefix` and `source`, cut at TEXT_MAX characters. */
static XLOPER12 text(XCHAR buffer[TEXT_MAX + 1], const char *prefix, const char *source) {
    size_t length = 0;
    for (; length < TEXT_MAX && *prefix != '\0'; ++prefix) {
        buffer[++length] = (XCHAR)(unsigned char)*prefix;
    }
    for (; length < TEXT_MAX && *source != '\0'; ++source) {
        buffer[++length] = (XCHAR)(unsigned char)*source;
    }
    buffer[0] = (XCHAR)length;
    return (XLOPER12){.val = {.str = buffer}, .xltype = xltypeStr};
}

static int register_udf(const XLOPER12 *module, const char *const texts[REGISTER_COUNT]) {
    static XCHAR buffers[REGISTER_COUNT][TEXT_MAX + 1];
    XLOPER12 opers[REGISTER_COUNT];
    XLOPER12 *pointers[REGISTER_COUNT];
    XLOPER12 id = {.xltype = xltypeMissing};

    for (size_t i = 0; i < ARRAY_LEN(opers); ++i) {
        /* The second argument is the export, xll_<name>; the fourth is the Excel name, PSYCHRO.<id>. */
        const char *prefix = i == 1 ? "xll_" : "";
        if (i == 3) {
            prefix = "PSYCHRO.";
        }
        opers[i] = texts[i] != NULL ? text(buffers[i], prefix, texts[i])
                                    : (XLOPER12){.xltype = xltypeMissing};
        pointers[i] = &opers[i];
    }
    opers[0] = *module;
    opers[5] = (XLOPER12){.val = {.num = 1.0}, .xltype = xltypeNum}; /* a worksheet function */
    return excel12v(xlfRegister, REGISTER_COUNT, pointers, &id) == xlretSuccess &&
           id.xltype != xltypeErr;
}

XLL_EXPORT int WINAPI xlAutoOpen(void) {
    /* The cast through void (*)(void) is the accepted way to type a FARPROC. */
    excel12v = (xll_callback12)(void (*)(void))GetProcAddress(GetModuleHandleW(NULL),
                                                              "MdCallBack12");
    XLOPER12 module = {.xltype = xltypeMissing};
    if (excel12v == NULL || excel12v(xlGetName, 0, NULL, &module) != xlretSuccess) {
        return 0;
    }
    int registered = 1;
    for (size_t i = 0; i < ARRAY_LEN(udfs); ++i) {
        registered &= register_udf(&module, udfs[i]);
    }
    XLOPER12 *pointers[1] = {&module};
    (void)excel12v(xlFree, 1, pointers, NULL);
    return registered;
}

XLL_EXPORT int WINAPI xlAutoClose(void) { return 1; }

XLL_EXPORT XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static XCHAR name[TEXT_MAX + 1];
    static XLOPER12 info;
    if (action == NULL || !((action->xltype == xltypeNum && (int32_t)action->val.num == 1) ||
                            (action->xltype == xltypeInt && action->val.w == 1))) {
        return error_result(xlerrValue);
    }
    info = text(name, "", "ricemath psychro");
    return &info;
}
