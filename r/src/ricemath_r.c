/* The .Call gateway of the R package. One entry point calls any function of the C library
 * through the table of capi/generated/replay_table.h (name, unit system, precision). */
#include <R.h>
#include <R_ext/Rdynload.h>
#include <Rinternals.h>
#include <string.h>

#include "replay_table.h"

#define N_ENTRIES (sizeof rm_replay_table / sizeof rm_replay_table[0])

static const struct rm_replay_entry *find_entry(const char *name, const char *unit, const char *prec)
{
    size_t i;
    for (i = 0; i < N_ENTRIES; i++) {
        const struct rm_replay_entry *e = &rm_replay_table[i];
        if (!strcmp(e->name, name) && !strcmp(e->unit, unit) && !strcmp(e->precision, prec)) {
            return e;
        }
    }
    return NULL;
}

static const char *text_arg(SEXP s, const char *what)
{
    if (TYPEOF(s) != STRSXP || XLENGTH(s) != 1 || STRING_ELT(s, 0) == NA_STRING) {
        Rf_error("%s must be one string", what);
    }
    return CHAR(STRING_ELT(s, 0));
}

/* Returns the outputs as a double vector, or the error code as an integer scalar. */
SEXP rm_r_call(SEXP name, SEXP unit, SEXP prec, SEXP x)
{
    const struct rm_replay_entry *e =
        find_entry(text_arg(name, "name"), text_arg(unit, "unit"), text_arg(prec, "precision"));
    double in[8] = {0};
    double out[8] = {0};
    float in32[8] = {0};
    float out32[8] = {0};
    int32_t code;
    int k;
    SEXP res;
    if (!e) {
        Rf_error("no such function in the C library");
    }
    if (TYPEOF(x) != REALSXP || XLENGTH(x) != e->n_in) {
        Rf_error("expected %d numbers", e->n_in);
    }
    for (k = 0; k < e->n_in; k++) {
        in[k] = REAL(x)[k];
        in32[k] = (float)in[k];
    }
    code = e->f32 ? e->f32(in32, out32) : e->f64(in, out);
    if (code != 0) {
        return Rf_ScalarInteger(code);
    }
    res = PROTECT(Rf_allocVector(REALSXP, e->n_out));
    for (k = 0; k < e->n_out; k++) {
        REAL(res)[k] = e->f32 ? (double)out32[k] : out[k];
    }
    UNPROTECT(1);
    return res;
}

SEXP rm_r_error_kind_name(SEXP code)
{
    if (TYPEOF(code) != INTSXP || XLENGTH(code) != 1) {
        Rf_error("code must be one integer");
    }
    return Rf_mkString(rm_psychro_error_kind_name(INTEGER(code)[0]));
}

SEXP rm_r_version(void) { return Rf_mkString(rm_psychro_version()); }

static const R_CallMethodDef call_methods[] = {
    {"rm_r_call", (DL_FUNC)&rm_r_call, 4},
    {"rm_r_error_kind_name", (DL_FUNC)&rm_r_error_kind_name, 1},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {NULL, NULL, 0},
};

void R_init_ricemathpsychro(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
