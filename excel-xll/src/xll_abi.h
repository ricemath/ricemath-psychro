/* Own declarations of the parts of the Excel C API that this XLL uses.
 * Interface facts from the public Microsoft Excel C API reference (see PROVENANCE.md);
 * no Microsoft SDK file, text or sample code. 64-bit Windows only. */
#ifndef RICEMATH_PSYCHRO_XLL_ABI_H
#define RICEMATH_PSYCHRO_XLL_ABI_H

#ifndef _WIN64
#error "this XLL builds for 64-bit Windows only"
#endif

#include <stddef.h>
#include <stdint.h>

/* A UTF-16 code unit. A string is counted: element 0 holds the length. */
typedef wchar_t XCHAR;

typedef struct xloper12 XLOPER12;

struct xloper12 {
    union {
        double num;   /* xltypeNum */
        XCHAR *str;   /* xltypeStr */
        int32_t err;  /* xltypeErr */
        int32_t w;    /* xltypeInt */
        struct {
            XLOPER12 *lparray; /* row by row */
            int32_t rows;
            int32_t columns;
        } array;      /* xltypeMulti */
        uint64_t pad[3]; /* the size of the largest member of the documented union */
    } val;
    uint32_t xltype;
};

/* The largest documented union member (the flow-control record) is a pointer-sized value,
 * two 32-bit values and one byte: 17 bytes, rounded to 24 for 8-byte alignment. The type word
 * follows at 24; with tail padding to 8 bytes the whole is 32. */
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 is 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype follows the 24-byte union");

/* Type codes and the bit that marks memory the XLL must free itself. */
#define xltypeNum 0x0001U
#define xltypeStr 0x0002U
#define xltypeErr 0x0010U
#define xltypeMulti 0x0040U
#define xltypeMissing 0x0080U
#define xltypeInt 0x0800U
#define xlbitDLLFree 0x4000U

/* Error values. */
#define xlerrValue 15
#define xlerrNum 36

/* Return code of a callback. */
#define xlretSuccess 0

/* Function numbers. The C-API-only functions carry the xlSpecial bit. */
#define xlSpecial 0x4000
#define xlFree (0 | xlSpecial)
#define xlCoerce (2 | xlSpecial)
#define xlGetName (9 | xlSpecial)
#define xlfRegister 149

/* The entry point that the host process exports for Excel12v. */
typedef int (*xll_callback12)(int xlfn, int count, XLOPER12 **opers, XLOPER12 *result);

#endif
