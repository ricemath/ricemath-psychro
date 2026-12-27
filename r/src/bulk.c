/* The bulk gateway of the R package: six bulk functions with optional statistics. The
 * statistics are calculated in the C library; this file only moves numbers between R vectors
 * and the C structure. A summary is also kept as raw bytes, so that merge can continue it. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>

#include "ricemath_psychro.h"

typedef int32_t (*bulk_fn)(size_t, const double *, const double *, const double *, double *,
                           int32_t *, uint64_t, RmBatchStats *);

#define F2(sym) static int32_t call_##sym(size_t n, const double *a, const double *b, const double *c, \
    double *o, int32_t *s, uint64_t r, RmBatchStats *st) { (void)c; \
    return rm_psychro_##sym##_si_batch_stats(n, a, b, o, s, r, st); }
#define F3(sym) static int32_t call_##sym(size_t n, const double *a, const double *b, const double *c, \
    double *o, int32_t *s, uint64_t r, RmBatchStats *st) { \
    return rm_psychro_##sym##_si_batch_stats(n, a, b, c, o, s, r, st); }
F2(moist_air_enthalpy)
F2(t_dry_bulb_from_enthalpy_and_hum_ratio)
F2(dry_air_density)
F2(hum_ratio_from_vap_pres)
F3(moist_air_volume)
F3(moist_air_density)

static const struct { const char *name; int n_in; bulk_fn f; } entries[] = {
    {"moist_air_enthalpy", 2, call_moist_air_enthalpy},
    {"t_dry_bulb_from_enthalpy_and_hum_ratio", 2, call_t_dry_bulb_from_enthalpy_and_hum_ratio},
    {"dry_air_density", 2, call_dry_air_density},
    {"hum_ratio_from_vap_pres", 2, call_hum_ratio_from_vap_pres},
    {"moist_air_volume", 3, call_moist_air_volume},
    {"moist_air_density", 3, call_moist_air_density},
};

static SEXP named(SEXP list, const char *name)
{
    SEXP names = Rf_getAttrib(list, R_NamesSymbol);
    R_xlen_t i;
    for (i = 0; i < XLENGTH(list); i++) {
        if (!strcmp(CHAR(STRING_ELT(names, i)), name)) return VECTOR_ELT(list, i);
    }
    return R_NilValue;
}

static SEXP summary_to_r(const RmSummary *s)
{
    static const char *nm[] = {"count", "failed", "mean", "std_dev", "min", "min_row", "max",
                               "max_row", "state", ""};
    SEXP r = PROTECT(Rf_mkNamed(VECSXP, nm));
    SEXP raw = PROTECT(Rf_allocVector(RAWSXP, sizeof *s));
    memcpy(RAW(raw), s, sizeof *s);
    SET_VECTOR_ELT(r, 0, Rf_ScalarReal((double)s->count));
    SET_VECTOR_ELT(r, 1, Rf_ScalarReal((double)s->failed));
    SET_VECTOR_ELT(r, 2, Rf_ScalarReal(s->mean));
    SET_VECTOR_ELT(r, 3, Rf_ScalarReal(s->std_dev));
    SET_VECTOR_ELT(r, 4, Rf_ScalarReal(s->min));
    SET_VECTOR_ELT(r, 5, Rf_ScalarReal((double)s->min_row));
    SET_VECTOR_ELT(r, 6, Rf_ScalarReal(s->max));
    SET_VECTOR_ELT(r, 7, Rf_ScalarReal((double)s->max_row));
    SET_VECTOR_ELT(r, 8, raw);
    UNPROTECT(2);
    return r;
}

static void summary_from_r(SEXP r, RmSummary *s)
{
    SEXP raw = named(r, "state");
    if (TYPEOF(raw) != RAWSXP || XLENGTH(raw) != sizeof *s) Rf_error("invalid statistics object");
    memcpy(s, RAW(raw), sizeof *s);
}

static SEXP num_vec(const double *v, size_t n)
{
    SEXP r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    size_t k;
    for (k = 0; k < n; k++) REAL(r)[k] = v[k];
    UNPROTECT(1);
    return r;
}

static SEXP counts_vec(const uint64_t *v, size_t n)
{
    SEXP r = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)n));
    size_t k;
    for (k = 0; k < n; k++) REAL(r)[k] = (double)v[k];
    UNPROTECT(1);
    return r;
}

/* Statistics structure -> R list with named fields (only the parts that were asked for). */
static SEXP stats_to_r(const RmBatchStats *st, const uint64_t *counts, const RmSummary *groups)
{
    static const char *nm[] = {"flags", "summary", "limits", "histogram", "groups", ""};
    SEXP r = PROTECT(Rf_mkNamed(VECSXP, nm));
    SET_VECTOR_ELT(r, 0, Rf_ScalarInteger((int)st->flags));
    if (st->flags & 1) SET_VECTOR_ELT(r, 1, summary_to_r(&st->summary));
    if (st->flags & 2) {
        static const char *ln[] = {"limit", "below", "at_or_above", ""};
        SEXP l = PROTECT(Rf_mkNamed(VECSXP, ln));
        SET_VECTOR_ELT(l, 0, num_vec(st->limit, st->n_limits));
        SET_VECTOR_ELT(l, 1, counts_vec(st->below, st->n_limits));
        SET_VECTOR_ELT(l, 2, counts_vec(st->at_or_above, st->n_limits));
        SET_VECTOR_ELT(r, 2, l);
        UNPROTECT(1);
    }
    if (st->flags & 4) {
        static const char *hn[] = {"low", "high", "counts", "below", "above", ""};
        SEXP h = PROTECT(Rf_mkNamed(VECSXP, hn));
        SET_VECTOR_ELT(h, 0, Rf_ScalarReal(st->low));
        SET_VECTOR_ELT(h, 1, Rf_ScalarReal(st->high));
        SET_VECTOR_ELT(h, 2, counts_vec(counts, st->bins));
        SET_VECTOR_ELT(h, 3, Rf_ScalarReal((double)st->hist_below));
        SET_VECTOR_ELT(h, 4, Rf_ScalarReal((double)st->hist_above));
        SET_VECTOR_ELT(r, 3, h);
        UNPROTECT(1);
    }
    if (st->flags & 8) {
        SEXP g = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)st->n_groups));
        size_t k;
        for (k = 0; k < st->n_groups; k++) SET_VECTOR_ELT(g, (R_xlen_t)k, summary_to_r(&groups[k]));
        SET_VECTOR_ELT(r, 4, g);
        UNPROTECT(1);
    }
    UNPROTECT(1);
    return r;
}

/* Arrays of one statistics structure; the structure points into them. */
struct arrays { uint64_t counts[256]; RmSummary groups[64]; };

static void set_up(RmBatchStats *st, struct arrays *a, SEXP opt, SEXP group_ids)
{
    SEXP lim = named(opt, "limits"), hist = named(opt, "histogram"), grp = named(opt, "n_groups");
    R_xlen_t k;
    if (rm_psychro_stats_init(st, sizeof *st) != 0) Rf_error("statistics structure refused");
    memset(a, 0, sizeof *a);
    if (TYPEOF(named(opt, "summary")) == LGLSXP && LOGICAL(named(opt, "summary"))[0]) st->flags |= 1;
    if (TYPEOF(lim) == REALSXP && XLENGTH(lim) > 0) {
        if (XLENGTH(lim) > 8) Rf_error("at most 8 limits");
        st->flags |= 2;
        st->n_limits = (uint32_t)XLENGTH(lim);
        for (k = 0; k < XLENGTH(lim); k++) st->limit[k] = REAL(lim)[k];
    }
    if (TYPEOF(hist) == REALSXP && XLENGTH(hist) == 3) {
        if (REAL(hist)[2] < 1 || REAL(hist)[2] > 256) Rf_error("histogram needs 1 to 256 bins");
        st->flags |= 4;
        st->low = REAL(hist)[0];
        st->high = REAL(hist)[1];
        st->bins = (size_t)REAL(hist)[2];
        st->counts = a->counts;
    }
    if (TYPEOF(grp) == INTSXP && INTEGER(grp)[0] > 0) {
        if (INTEGER(grp)[0] > 64) Rf_error("at most 64 groups");
        st->flags |= 8;
        st->n_groups = (size_t)INTEGER(grp)[0];
        st->groups = a->groups;
        for (k = 0; k < (R_xlen_t)st->n_groups; k++) a->groups[k] = st->summary;
        if (TYPEOF(group_ids) == INTSXP) {
            st->group_ids = (const uint32_t *)INTEGER(group_ids);
            st->n_group_ids = (size_t)XLENGTH(group_ids);
        }
    }
}

/* Arguments: name, list of input vectors, first_row, options list, group ids, keep_values.
 * Returns list(code, values, status, stats). code is the return code of the C library. */
SEXP rm_r_bulk(SEXP name, SEXP inputs, SEXP first_row, SEXP opt, SEXP group_ids, SEXP keep)
{
    static const char *nm[] = {"code", "values", "status", "stats", ""};
    const char *fname;
    size_t e, n, k;
    const double *in[3] = {NULL, NULL, NULL};
    RmBatchStats st;
    struct arrays arr;
    SEXP values = R_NilValue, status = R_NilValue, res, stats = R_NilValue;
    int32_t code;
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) Rf_error("name must be one string");
    fname = CHAR(STRING_ELT(name, 0));
    for (e = 0; e < sizeof entries / sizeof entries[0]; e++) {
        if (!strcmp(entries[e].name, fname)) break;
    }
    if (e == sizeof entries / sizeof entries[0]) Rf_error("no bulk call for this function");
    if (TYPEOF(inputs) != VECSXP || XLENGTH(inputs) != entries[e].n_in) {
        Rf_error("expected %d input vectors", entries[e].n_in);
    }
    n = (size_t)XLENGTH(VECTOR_ELT(inputs, 0));
    for (k = 0; k < (size_t)entries[e].n_in; k++) {
        SEXP v = VECTOR_ELT(inputs, (R_xlen_t)k);
        if (TYPEOF(v) != REALSXP || (size_t)XLENGTH(v) != n) Rf_error("inputs must be numeric vectors of one length");
        in[k] = REAL(v);
    }
    set_up(&st, &arr, opt, group_ids);
    PROTECT_INDEX pi;
    PROTECT_WITH_INDEX(values, &pi);
    if (LOGICAL(keep)[0]) {
        REPROTECT(values = Rf_allocVector(REALSXP, (R_xlen_t)n), pi);
        status = PROTECT(Rf_allocVector(INTSXP, (R_xlen_t)n));
    } else {
        status = PROTECT(R_NilValue);
    }
    code = entries[e].f(n, in[0], in[1], in[2], LOGICAL(keep)[0] ? REAL(values) : NULL,
                        LOGICAL(keep)[0] ? INTEGER(status) : NULL,
                        (uint64_t)REAL(first_row)[0], st.flags ? &st : NULL);
    if (code == 0 && st.flags) stats = PROTECT(stats_to_r(&st, arr.counts, arr.groups));
    else stats = PROTECT(R_NilValue);
    res = PROTECT(Rf_mkNamed(VECSXP, nm));
    SET_VECTOR_ELT(res, 0, Rf_ScalarInteger(code));
    SET_VECTOR_ELT(res, 1, values);
    SET_VECTOR_ELT(res, 2, status);
    SET_VECTOR_ELT(res, 3, stats);
    UNPROTECT(4);
    return res;
}

/* Merge of two statistics lists made with the same options; returns the merged list or the code. */
SEXP rm_r_bulk_merge(SEXP a, SEXP b, SEXP opt)
{
    RmBatchStats sa, sb;
    struct arrays aa, ab;
    SEXP parts[2] = {a, b};
    RmBatchStats *sts[2] = {&sa, &sb};
    struct arrays *ars[2] = {&aa, &ab};
    int i, code;
    for (i = 0; i < 2; i++) {
        SEXP s = named(parts[i], "summary"), l = named(parts[i], "limits");
        SEXP h = named(parts[i], "histogram"), g = named(parts[i], "groups");
        R_xlen_t k;
        set_up(sts[i], ars[i], opt, R_NilValue);
        if (s != R_NilValue) summary_from_r(s, &sts[i]->summary);
        if (l != R_NilValue) {
            for (k = 0; k < (R_xlen_t)sts[i]->n_limits; k++) {
                sts[i]->below[k] = (uint64_t)REAL(named(l, "below"))[k];
                sts[i]->at_or_above[k] = (uint64_t)REAL(named(l, "at_or_above"))[k];
            }
        }
        if (h != R_NilValue) {
            if ((size_t)XLENGTH(named(h, "counts")) != sts[i]->bins) Rf_error("statistics differ in bins");
            for (k = 0; k < (R_xlen_t)sts[i]->bins; k++) ars[i]->counts[k] = (uint64_t)REAL(named(h, "counts"))[k];
            sts[i]->hist_below = (uint64_t)REAL(named(h, "below"))[0];
            sts[i]->hist_above = (uint64_t)REAL(named(h, "above"))[0];
        }
        if (g != R_NilValue) {
            if ((size_t)XLENGTH(g) != sts[i]->n_groups) Rf_error("statistics differ in groups");
            for (k = 0; k < (R_xlen_t)sts[i]->n_groups; k++) summary_from_r(VECTOR_ELT(g, k), &ars[i]->groups[k]);
        }
    }
    code = rm_psychro_stats_merge(&sa, &sb);
    if (code != 0) return Rf_ScalarInteger(code);
    return stats_to_r(&sa, aa.counts, aa.groups);
}
