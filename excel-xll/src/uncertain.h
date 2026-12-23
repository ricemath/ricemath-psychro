/* Worksheet rows over the C propagation ABI; storage is local to the calling thread. */
#include <math.h>
#include <string.h>
#include "ricemath_psychro_uncertain.h"

static XLOPER12 text(XCHAR buffer[TEXT_MAX + 1], const char *prefix, const char *source);

static int std_cell(const XLOPER12 *cell, double *out) {
    if (cell == NULL || cell->xltype == xltypeMissing || cell->xltype == xltypeNil) {
        *out = 0;
        return 1;
    }
    if (cell->xltype == xltypeNum) {
        *out = cell->val.num;
    } else if (cell->xltype == xltypeInt) {
        *out = (double)cell->val.w;
    } else {
        return 0;
    }
    return isfinite(*out) && *out >= 0;
}

static XLOPER12 *uncertain_answer(int32_t status, const double *value, const double *sd,
                                const int32_t *notes, int count, const char *inputs) {
    static _Thread_local XLOPER12 cells[21];
    static _Thread_local XCHAR texts[7][TEXT_MAX + 1];
    if (status != 0) {
        return error_result(xlerrNum);
    }
    for (int i = 0; i < count; ++i) {
        XLOPER12 *row = &cells[(size_t)i * 3];
        int const unavailable = (notes[i] & 255) == 2;
        row[0] = unavailable ? (XLOPER12){.val = {.err = xlerrNA}, .xltype = xltypeErr}
                             : (XLOPER12){.val = {.num = value[i]}, .xltype = xltypeNum};
        row[1] = unavailable ? row[0]
                             : (XLOPER12){.val = {.num = sd[i]}, .xltype = xltypeNum};
        const char *message = notes[i] == 0 ? "" : rm_psychro_note_text(notes[i]);
        int position = notes[i] / 256;
        const char *input = inputs;
        while (position > 1 && input != NULL) {
            input = strchr(input, ',');
            if (input != NULL) { ++input; }
            --position;
        }
        if (notes[i] / 256 > 0 && input != NULL) {
            char name[64] = {0};
            size_t length = strcspn(input, ",");
            if (length >= sizeof name) { length = sizeof name - 1; }
            memcpy(name, input, length);
            row[2] = text(texts[i], unavailable ? "unavailable: " : "near_limit: ", name);
        } else {
            row[2] = text(texts[i], "", message);
        }
    }
    result = (XLOPER12){.val = {.array = {.lparray = cells, .rows = count, .columns = 3}},
                       .xltype = xltypeMulti};
    return &result;
}

#include "uncertain_generated.h"
