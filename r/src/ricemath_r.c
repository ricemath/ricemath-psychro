/* The .Call gateway of the R package. One entry point calls any function of the C library
 * through the table of capi/generated/replay_table.h (name, unit system, precision). */
#include <R.h>
#include <R_ext/Rdynload.h>
#include <Rinternals.h>
#include <string.h>

#include "replay_table.h"
#include "uncertain_table.h"
#include "comfort_table.h"

SEXP rm_r_comfort_u(SEXP name, SEXP value, SEXP sd, SEXP fit);
SEXP rm_r_bulk(SEXP name, SEXP inputs, SEXP first_row, SEXP opt, SEXP group_ids, SEXP keep);
SEXP rm_r_bulk_merge(SEXP a, SEXP b, SEXP opt);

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

/* The comfort and air process gateway: returns the outputs, or the error code as an integer. */
SEXP rm_r_comfort(SEXP name, SEXP x)
{
    const char *nm = text_arg(name, "name");
    const struct rm_comfort_entry *e = NULL;
    double in[8] = {0};
    double out[8] = {0};
    size_t i;
    int k;
    int32_t code;
    SEXP res;
    for (i = 0; i < sizeof rm_comfort_table / sizeof rm_comfort_table[0]; i++) {
        if (!strcmp(rm_comfort_table[i].name, nm)) {
            e = &rm_comfort_table[i];
        }
    }
    if (!e) {
        Rf_error("no such function in the C library");
    }
    if (TYPEOF(x) != REALSXP || XLENGTH(x) != e->n_in) {
        Rf_error("expected %d numbers", e->n_in);
    }
    for (k = 0; k < e->n_in; k++) {
        in[k] = REAL(x)[k];
    }
    code = e->call(in, out);
    if (code != 0) {
        return Rf_ScalarInteger(code);
    }
    res = PROTECT(Rf_allocVector(REALSXP, e->n_out));
    for (k = 0; k < e->n_out; k++) {
        REAL(res)[k] = out[k];
    }
    UNPROTECT(1);
    return res;
}

/* Optional propagation gateway; the ordinary gateway above is unchanged. */
SEXP rm_r_propagate(SEXP name, SEXP unit, SEXP prec, SEXP x, SEXP sd, SEXP corr)
{
    const char *nm = text_arg(name, "name");
    const char *un = text_arg(unit, "unit");
    const char *pr = text_arg(prec, "precision");
    const struct rm_uncertain_entry *e = NULL;
    size_t i;
    int k;
    int32_t code, notes[7] = {0};
    double out[7] = {0}, dev[7] = {0}, grad[21] = {0};
    float x32[3], sd32[3], corr32[9], out32[7], dev32[7], grad32[21];
    SEXP res, values, deviations, note, gradient;
    for (i = 0; i < sizeof rm_uncertain_table / sizeof rm_uncertain_table[0]; i++) {
        const struct rm_uncertain_entry *entry = &rm_uncertain_table[i];
        if (!strcmp(entry->name, nm) && !strcmp(entry->unit, un) &&
            !strcmp(entry->precision, pr)) {
            e = entry;
            break;
        }
    }
    if (!e) Rf_error("no such function in the C library");
    if (TYPEOF(x) != REALSXP || TYPEOF(sd) != REALSXP || TYPEOF(corr) != REALSXP ||
        XLENGTH(x) != e->n || XLENGTH(sd) != e->n || XLENGTH(corr) != e->n * e->n) {
        Rf_error("invalid propagation array lengths");
    }
    if (e->p) {
        code = e->p(REAL(x), REAL(sd), REAL(corr), out, dev, notes, grad);
    } else {
        for (k = 0; k < e->n; k++) {
            x32[k] = (float)REAL(x)[k];
            sd32[k] = (float)REAL(sd)[k];
        }
        for (k = 0; k < e->n * e->n; k++) corr32[k] = (float)REAL(corr)[k];
        code = e->p32(x32, sd32, corr32, out32, dev32, notes, grad32);
        if (!code) {
            for (k = 0; k < e->m; k++) {
                out[k] = (double)out32[k];
                dev[k] = (double)dev32[k];
            }
            for (k = 0; k < e->m * e->n; k++) grad[k] = (double)grad32[k];
        }
    }
    if (code) return Rf_ScalarInteger(code);
    res = PROTECT(Rf_allocVector(VECSXP, 4));
    values = PROTECT(Rf_allocVector(REALSXP, e->m));
    deviations = PROTECT(Rf_allocVector(REALSXP, e->m));
    note = PROTECT(Rf_allocVector(INTSXP, e->m));
    gradient = PROTECT(Rf_allocVector(REALSXP, e->m * e->n));
    for (k = 0; k < e->m; k++) {
        REAL(values)[k] = out[k];
        REAL(deviations)[k] = dev[k];
        INTEGER(note)[k] = notes[k];
    }
    for (k = 0; k < e->m * e->n; k++) REAL(gradient)[k] = grad[k];
    SET_VECTOR_ELT(res, 0, values);
    SET_VECTOR_ELT(res, 1, deviations);
    SET_VECTOR_ELT(res, 2, note);
    SET_VECTOR_ELT(res, 3, gradient);
    UNPROTECT(5);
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
    {"rm_r_comfort", (DL_FUNC)&rm_r_comfort, 2},
    {"rm_r_comfort_u", (DL_FUNC)&rm_r_comfort_u, 4},
    {"rm_r_propagate", (DL_FUNC)&rm_r_propagate, 6},
    {"rm_r_bulk", (DL_FUNC)&rm_r_bulk, 6},
    {"rm_r_bulk_merge", (DL_FUNC)&rm_r_bulk_merge, 3},
    {"rm_r_error_kind_name", (DL_FUNC)&rm_r_error_kind_name, 1},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {NULL, NULL, 0},
};

void R_init_ricemathpsychro(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
