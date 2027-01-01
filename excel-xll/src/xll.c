/* The ricemath psychro XLL: Excel worksheet functions over the C library. */
#include <windows.h> // IWYU pragma: keep

#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_psychro.h"
#include "ricemath_psychro_comfort.h"
#include "udf_list.h"
#include "xll_abi.h"
#define XLL_EXPORT __declspec(dllexport)
#define ARRAY_LEN(a) (sizeof(a) / sizeof((a)[0]))
#define TEXT_MAX 255 /* the most characters of a counted string here */
#define ARGS_MAX 7
#define REGISTER_MAX 23
#define UNCERTAIN_REGISTER_COUNT 16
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

/* One helper per shape. The C function writes `out`; answer maps its status. */
typedef int32_t (*rm_b1)(double, double *);
typedef int32_t (*rm_b2)(double, double, double *);
typedef int32_t (*rm_b3)(double, double, double, double *);
typedef int32_t (*rm_b7)(double, double, double, double *, double *, double *, double *, double *,
                         double *, double *);

typedef int32_t (*rm_f1)(float, float *);
typedef int32_t (*rm_f2)(float, float, float *);
typedef int32_t (*rm_f3)(float, float, float, float *);
typedef int32_t (*rm_f7)(float, float, float, float *, float *, float *, float *, float *, float *,
                         float *);

static XLOPER12 *helper_b1(rm_b1 fn, double a) {
    double out = 0.0;
    return answer(fn(a, &out), &out, COUNT_B1R1);
}

static XLOPER12 *helper_b2(rm_b2 fn, double a, double b) {
    double out = 0.0;
    return answer(fn(a, b, &out), &out, COUNT_B2R1);
}

static XLOPER12 *helper_b3(rm_b3 fn, double a, double b, double c) {
    double out = 0.0;
    return answer(fn(a, b, c, &out), &out, COUNT_B3R1);
}

static XLOPER12 *helper_b7(rm_b7 fn, double a, double b, double c) {
    double out[COUNT_B3R7] = {0.0};
    return answer(fn(a, b, c, &out[0], &out[1], &out[2], &out[3], &out[4], &out[5], &out[6]), out,
                  COUNT_B3R7);
}

/* The f32 helpers: a double goes in as a float, and the floats are widened to doubles. */
static XLOPER12 *helper_f1(rm_f1 fn, double a) {
    float fl[COUNT_B3R7] = {0.0F};
    double out[COUNT_B3R7] = {0.0};
    return answer(widen(fn((float)a, &fl[0]), fl, out, COUNT_F1R1), out, COUNT_F1R1);
}

static XLOPER12 *helper_f2(rm_f2 fn, double a, double b) {
    float fl[COUNT_B3R7] = {0.0F};
    double out[COUNT_B3R7] = {0.0};
    return answer(widen(fn((float)a, (float)b, &fl[0]), fl, out, COUNT_F2R1), out, COUNT_F2R1);
}

static XLOPER12 *helper_f3(rm_f3 fn, double a, double b, double c) {
    float fl[COUNT_B3R7] = {0.0F};
    double out[COUNT_B3R7] = {0.0};
    return answer(widen(fn((float)a, (float)b, (float)c, &fl[0]), fl, out, COUNT_F3R1), out,
                  COUNT_F3R1);
}

static XLOPER12 *helper_f7(rm_f7 fn, double a, double b, double c) {
    float fl[COUNT_B3R7] = {0.0F};
    double out[COUNT_B3R7] = {0.0};
    int32_t const status = fn((float)a, (float)b, (float)c, &fl[0], &fl[1], &fl[2], &fl[3], &fl[4],
                              &fl[5], &fl[6]);
    return answer(widen(status, fl, out, COUNT_F3R7), out, COUNT_F3R7);
}

/* Integer C outputs use the same numeric cells and error mapping as real outputs. */
typedef int32_t (*rm_i1)(double, int32_t *);
typedef int32_t (*rm_i2)(double, double, int32_t *);

static XLOPER12 *helper_i1(rm_i1 fn, double a) {
    int32_t whole = 0;
    int32_t const status = fn(a, &whole);
    double const out = (double)whole;
    return answer(status, &out, COUNT_I1R1);
}

static XLOPER12 *helper_i2(rm_i2 fn, double a, double b) {
    int32_t whole = 0;
    int32_t const status = fn(a, b, &whole);
    double const out = (double)whole;
    return answer(status, &out, COUNT_I2R1);
}

#define DEFINE_I1R1(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a) { return helper_i1(rm_psychro_##name, a); }
#define DEFINE_I2R1(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b) { \
        return helper_i2(rm_psychro_##name, a, b); \
    }
#define DEFINE_B1R1(name)                                                                    \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a);                                        \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a) { return helper_b1(rm_psychro_##name, a); }
#define DEFINE_B2R1(name)                                                                           \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b);                                     \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b) {                                    \
        return helper_b2(rm_psychro_##name, a, b);                                                  \
    }
#define DEFINE_B3R1(name)                                                                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c);                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c) {                     \
        return helper_b3(rm_psychro_##name, a, b, c);                                          \
    }
#define DEFINE_B3R7(name)                                                                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c);                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c) {                     \
        return helper_b7(rm_psychro_##name, a, b, c);                                          \
    }
#define DEFINE_F1R1(name)                                                                    \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a);                                        \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a) { return helper_f1(rm_psychro_##name, a); }
#define DEFINE_F2R1(name)                                                                           \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b);                                     \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b) {                                    \
        return helper_f2(rm_psychro_##name, a, b);                                                  \
    }
#define DEFINE_F3R1(name)                                                                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c);                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c) {                     \
        return helper_f3(rm_psychro_##name, a, b, c);                                          \
    }
#define DEFINE_F3R7(name)                                                                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c);                      \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c) {                     \
        return helper_f7(rm_psychro_##name, a, b, c);                                          \
    }
typedef int32_t (*rm_b4r1)(double, double, double, double, double *);
static XLOPER12 *helper_b4r1(rm_b4r1 fn, double a, double b, double c, double d) {
    double out = 0.0;
    return answer(fn(a, b, c, d, &out), &out, COUNT_B4R1);
}

typedef int32_t (*rm_b5r1)(double, double, double, double, double, double *);
static XLOPER12 *helper_b5r1(rm_b5r1 fn, double a, double b, double c, double d, double e) {
    double out = 0.0;
    return answer(fn(a, b, c, d, e, &out), &out, COUNT_B5R1);
}

typedef int32_t (*rm_b6r1)(double, double, double, double, double, double, double *);
static XLOPER12 *helper_b6r1(rm_b6r1 fn, double a, double b, double c, double d, double e, double f) {
    double out = 0.0;
    return answer(fn(a, b, c, d, e, f, &out), &out, COUNT_B6R1);
}

typedef int32_t (*rm_b7r6)(double, double, double, double, double, double, double, rm_psychro_mix_result *);
static XLOPER12 *helper_b7r6(rm_b7r6 fn, double a, double b, double c, double d, double e, double f, double g) {
    rm_psychro_mix_result value = {0};
    int32_t const status = fn(a, b, c, d, e, f, g, &value);
    double const out[6] = {value.dry_air_flow, value.t_dry_bulb, value.hum_ratio, value.enthalpy, value.rel_hum, (double)value.fog};
    return answer(status, out, COUNT_B7R6);
}

typedef int32_t (*rm_b6r5)(double, double, double, double, double, double, rm_psychro_coil_loads *);
static XLOPER12 *helper_b6r5(rm_b6r5 fn, double a, double b, double c, double d, double e, double f) {
    rm_psychro_coil_loads value = {0};
    int32_t const status = fn(a, b, c, d, e, f, &value);
    double const out[5] = {value.condensate_flow, value.total, value.sensible, value.latent, value.sensible_heat_ratio};
    return answer(status, out, COUNT_B6R5);
}

typedef int32_t (*rm_b6r4)(double, double, double, double, double, double, rm_psychro_process_state *);
static XLOPER12 *helper_b6r4(rm_b6r4 fn, double a, double b, double c, double d, double e, double f) {
    rm_psychro_process_state value = {0};
    int32_t const status = fn(a, b, c, d, e, f, &value);
    double const out[4] = {value.t_dry_bulb, value.hum_ratio, value.enthalpy, value.rel_hum};
    return answer(status, out, COUNT_B6R4);
}

typedef int32_t (*rm_b4r4)(double, double, double, double, rm_psychro_process_state *);
static XLOPER12 *helper_b4r4(rm_b4r4 fn, double a, double b, double c, double d) {
    rm_psychro_process_state value = {0};
    int32_t const status = fn(a, b, c, d, &value);
    double const out[4] = {value.t_dry_bulb, value.hum_ratio, value.enthalpy, value.rel_hum};
    return answer(status, out, COUNT_B4R4);
}

typedef int32_t (*rm_b5r4)(double, double, double, double, double, rm_psychro_process_state *);
static XLOPER12 *helper_b5r4(rm_b5r4 fn, double a, double b, double c, double d, double e) {
    rm_psychro_process_state value = {0};
    int32_t const status = fn(a, b, c, d, e, &value);
    double const out[4] = {value.t_dry_bulb, value.hum_ratio, value.enthalpy, value.rel_hum};
    return answer(status, out, COUNT_B5R4);
}

#define DEFINE_B4R1(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { \
        return helper_b4r1(rm_psychro_##name, a, b, c, d); \
    }
#define DEFINE_B5R1(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e) { \
        return helper_b5r1(rm_psychro_##name, a, b, c, d, e); \
    }
#define DEFINE_B6R1(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f) { \
        return helper_b6r1(rm_psychro_##name, a, b, c, d, e, f); \
    }
#define DEFINE_B7R6(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f, double g); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f, double g) { \
        return helper_b7r6(rm_psychro_##name, a, b, c, d, e, f, g); \
    }
#define DEFINE_B6R5(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f) { \
        return helper_b6r5(rm_psychro_##name, a, b, c, d, e, f); \
    }
#define DEFINE_B6R4(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e, double f) { \
        return helper_b6r4(rm_psychro_##name, a, b, c, d, e, f); \
    }
#define DEFINE_B4R4(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d) { \
        return helper_b4r4(rm_psychro_##name, a, b, c, d); \
    }
#define DEFINE_B5R4(name) \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e); \
    XLL_EXPORT XLOPER12 *WINAPI xll_##name(double a, double b, double c, double d, double e) { \
        return helper_b5r4(rm_psychro_##name, a, b, c, d, e); \
    }

#define DEFINE_UDF(name, id, shape, args, help, ...) DEFINE_##shape(name)
XLL_UDF_LIST(DEFINE_UDF)

#include "uncertain.h"

/* The arguments of xlfRegister. TYPE_ is Q, one B per input, and $ (thread safe).
 * NULL: the module name (the first), the function type (the sixth), else no value. */
#define UDF_ROW(name, id, shape, args, help, ...)                    \
    {NULL, #name, TYPE_##shape, id, args, NULL, "ricemath psychro", NULL, \
     NULL, help, __VA_ARGS__},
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

static int register_udf(const XLOPER12 *module, const char *const texts[], int count) {
    static XCHAR buffers[REGISTER_MAX][TEXT_MAX + 1];
    XLOPER12 opers[REGISTER_MAX];
    XLOPER12 *pointers[REGISTER_MAX];
    XLOPER12 id = {.xltype = xltypeMissing};

    for (size_t i = 0; i < (size_t)count; ++i) {
        /* The second argument is the export, xll_<name>; the fourth is the Excel name, PSYCHRO.<id>. */
        const char *prefix = i == 1 ? "xll_" : "";
        if (i == 3) {
            prefix = "PSYCHRO.";
        }
        if (i == 0) {
            opers[i] = *module;
        } else if (i == 5) {
            opers[i] = (XLOPER12){.val = {.num = 1.0}, .xltype = xltypeNum};
        } else {
            opers[i] = texts[i] != NULL ? text(buffers[i], prefix, texts[i])
                                        : (XLOPER12){.xltype = xltypeMissing};
        }
        pointers[i] = &opers[i];
    }
    return excel12v(xlfRegister, count, pointers, &id) == xlretSuccess &&
           id.xltype != xltypeErr;
}

XLL_EXPORT int WINAPI xlAutoOpen(void) {
    /* The cast through void (*)(void) is the accepted way to type a FARPROC. */
    FARPROC found = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    excel12v = (xll_callback12)(void (*)(void))found;
    XLOPER12 module = {.xltype = xltypeMissing};
    if (excel12v == NULL || excel12v(xlGetName, 0, NULL, &module) != xlretSuccess) {
        return 0;
    }
    int registered = 1;
    for (size_t i = 0; i < ARRAY_LEN(udfs); ++i) {
        registered &= register_udf(&module, udfs[i], REGISTER_COUNT);
    }
    for (size_t i = 0; i < ARRAY_LEN(uncertain_udfs); ++i) {
        registered &= register_udf(&module, uncertain_udfs[i], UNCERTAIN_REGISTER_COUNT);
    }
    for (size_t i = 0; i < ARRAY_LEN(comfort_uncertain_udfs); ++i) {
        int const count = 10 + (int)strlen(comfort_uncertain_udfs[i][2]) - 2;
        registered &= register_udf(&module, comfort_uncertain_udfs[i], count);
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
