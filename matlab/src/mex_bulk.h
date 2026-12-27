/* Bulk calls with statistics for the MEX gateway (included by mex_core.c). The statistics are
 * calculated in the C library; this file moves numbers between MATLAB arrays and the C
 * structure. A summary keeps its private state as 144 bytes (uint8), so that a merge can
 * continue it. Commands: ('bulk', name, options, in1, ...) and ('bulk_merge', a, b, options). */
#ifndef RM_MEX_BULK_H
#define RM_MEX_BULK_H

typedef int32_t (*rm_bulk_fn)(size_t, const double *, const double *, const double *, double *,
                              int32_t *, uint64_t, RmBatchStats *);

#define RM_BULK2(sym)                                                                      \
    static int32_t rm_bulk_##sym(size_t n, const double *a, const double *b, const double *c, \
                                 double *o, int32_t *s, uint64_t r, RmBatchStats *st)      \
    {                                                                                      \
        (void)c;                                                                           \
        return rm_psychro_##sym##_si_batch_stats(n, a, b, o, s, r, st);                    \
    }
#define RM_BULK3(sym)                                                                      \
    static int32_t rm_bulk_##sym(size_t n, const double *a, const double *b, const double *c, \
                                 double *o, int32_t *s, uint64_t r, RmBatchStats *st)      \
    {                                                                                      \
        return rm_psychro_##sym##_si_batch_stats(n, a, b, c, o, s, r, st);                 \
    }
RM_BULK2(moist_air_enthalpy)
RM_BULK2(t_dry_bulb_from_enthalpy_and_hum_ratio)
RM_BULK2(dry_air_density)
RM_BULK2(hum_ratio_from_vap_pres)
RM_BULK3(moist_air_volume)
RM_BULK3(moist_air_density)

typedef struct {
    const char *name;
    int nin;
    rm_bulk_fn call;
} rm_bulk_entry;

static const rm_bulk_entry rm_bulk_table[] = {
    {"moist_air_enthalpy", 2, rm_bulk_moist_air_enthalpy},
    {"t_dry_bulb_from_enthalpy_and_hum_ratio", 2, rm_bulk_t_dry_bulb_from_enthalpy_and_hum_ratio},
    {"dry_air_density", 2, rm_bulk_dry_air_density},
    {"hum_ratio_from_vap_pres", 2, rm_bulk_hum_ratio_from_vap_pres},
    {"moist_air_volume", 3, rm_bulk_moist_air_volume},
    {"moist_air_density", 3, rm_bulk_moist_air_density},
};

/* Arrays that one statistics structure points into. */
typedef struct {
    uint64_t counts[256];
    RmSummary groups[64];
} rm_bulk_arrays;

static double rm_field_double(const mxArray *s, const char *name, double fallback)
{
    const mxArray *f = mxIsStruct(s) ? mxGetField(s, 0, name) : NULL;
    return (f != NULL && mxIsNumeric(f) && mxGetNumberOfElements(f) > 0U) ? mxGetPr(f)[0] : fallback;
}

static mxArray *rm_summary_out(const RmSummary *s)
{
    const char *names[] = {"count", "failed", "mean", "std_dev", "min", "min_row",
                           "max",   "max_row", "state"};
    mxArray *r = mxCreateStructMatrix(1, 1, 9, names);
    mwSize dims[2] = {1, (mwSize)sizeof *s};
    mxArray *raw = mxCreateNumericArray(2, dims, mxUINT8_CLASS, mxREAL);
    (void)memcpy(mxGetData(raw), s, sizeof *s);
    mxSetField(r, 0, "count", mxCreateDoubleScalar((double)s->count));
    mxSetField(r, 0, "failed", mxCreateDoubleScalar((double)s->failed));
    mxSetField(r, 0, "mean", mxCreateDoubleScalar(s->mean));
    mxSetField(r, 0, "std_dev", mxCreateDoubleScalar(s->std_dev));
    mxSetField(r, 0, "min", mxCreateDoubleScalar(s->min));
    mxSetField(r, 0, "min_row", mxCreateDoubleScalar((double)s->min_row));
    mxSetField(r, 0, "max", mxCreateDoubleScalar(s->max));
    mxSetField(r, 0, "max_row", mxCreateDoubleScalar((double)s->max_row));
    mxSetField(r, 0, "state", raw);
    return r;
}

static void rm_summary_in(const mxArray *r, RmSummary *s)
{
    const mxArray *raw = mxIsStruct(r) ? mxGetField(r, 0, "state") : NULL;
    if (raw == NULL || !mxIsUint8(raw) || mxGetNumberOfElements(raw) != sizeof *s) {
        mexErrMsgIdAndTxt(RM_ID_ARG, "invalid statistics object");
    }
    (void)memcpy(s, mxGetData(raw), sizeof *s);
}

static mxArray *rm_counts_out(const uint64_t *v, size_t n)
{
    mxArray *a = mxCreateDoubleMatrix(1, (mwSize)n, mxREAL);
    for (size_t k = 0; k < n; k++) {
        mxGetPr(a)[k] = (double)v[k];
    }
    return a;
}

static mxArray *rm_stats_out(const RmBatchStats *st, const rm_bulk_arrays *ar)
{
    const char *names[] = {"summary", "limits", "histogram", "groups"};
    mxArray *r = mxCreateStructMatrix(1, 1, 4, names);
    if ((st->flags & 1U) != 0U) {
        mxSetField(r, 0, "summary", rm_summary_out(&st->summary));
    }
    if ((st->flags & 2U) != 0U) {
        const char *ln[] = {"limit", "below", "at_or_above"};
        mxArray *l = mxCreateStructMatrix(1, 1, 3, ln);
        mxArray *lim = mxCreateDoubleMatrix(1, st->n_limits, mxREAL);
        for (uint32_t k = 0; k < st->n_limits; k++) {
            mxGetPr(lim)[k] = st->limit[k];
        }
        mxSetField(l, 0, "limit", lim);
        mxSetField(l, 0, "below", rm_counts_out(st->below, st->n_limits));
        mxSetField(l, 0, "at_or_above", rm_counts_out(st->at_or_above, st->n_limits));
        mxSetField(r, 0, "limits", l);
    }
    if ((st->flags & 4U) != 0U) {
        const char *hn[] = {"low", "high", "counts", "below", "above"};
        mxArray *h = mxCreateStructMatrix(1, 1, 5, hn);
        mxSetField(h, 0, "low", mxCreateDoubleScalar(st->low));
        mxSetField(h, 0, "high", mxCreateDoubleScalar(st->high));
        mxSetField(h, 0, "counts", rm_counts_out(ar->counts, st->bins));
        mxSetField(h, 0, "below", mxCreateDoubleScalar((double)st->hist_below));
        mxSetField(h, 0, "above", mxCreateDoubleScalar((double)st->hist_above));
        mxSetField(r, 0, "histogram", h);
    }
    if ((st->flags & 8U) != 0U) {
        mxArray *g = mxCreateCellMatrix(1, (mwSize)st->n_groups);
        for (size_t k = 0; k < st->n_groups; k++) {
            mxSetCell(g, (mwIndex)k, rm_summary_out(&ar->groups[k]));
        }
        mxSetField(r, 0, "groups", g);
    }
    return r;
}

/* Options struct: summary (0/1), limits (row), histogram ([low high bins]), n_groups. */
static void rm_stats_set_up(RmBatchStats *st, rm_bulk_arrays *ar, const mxArray *opt)
{
    const mxArray *lim = mxGetField(opt, 0, "limits");
    const mxArray *hist = mxGetField(opt, 0, "histogram");
    const double groups = rm_field_double(opt, "n_groups", 0.0);
    if (rm_psychro_stats_init(st, sizeof *st) != 0) {
        mexErrMsgIdAndTxt(RM_ID_ARG, "statistics structure refused");
    }
    (void)memset(ar, 0, sizeof *ar);
    if (rm_field_double(opt, "summary", 0.0) != 0.0) {
        st->flags |= 1U;
    }
    if (lim != NULL && mxIsDouble(lim) && mxGetNumberOfElements(lim) > 0U) {
        if (mxGetNumberOfElements(lim) > 8U) {
            mexErrMsgIdAndTxt(RM_ID_ARG, "at most 8 limits");
        }
        st->flags |= 2U;
        st->n_limits = (uint32_t)mxGetNumberOfElements(lim);
        for (uint32_t k = 0; k < st->n_limits; k++) {
            st->limit[k] = mxGetPr(lim)[k];
        }
    }
    if (hist != NULL && mxIsDouble(hist) && mxGetNumberOfElements(hist) == 3U) {
        const double bins = mxGetPr(hist)[2];
        if (bins < 1.0 || bins > 256.0) {
            mexErrMsgIdAndTxt(RM_ID_ARG, "histogram needs 1 to 256 bins");
        }
        st->flags |= 4U;
        st->low = mxGetPr(hist)[0];
        st->high = mxGetPr(hist)[1];
        st->bins = (size_t)bins;
        st->counts = ar->counts;
    }
    if (groups > 0.0) {
        if (groups > 64.0) {
            mexErrMsgIdAndTxt(RM_ID_ARG, "at most 64 groups");
        }
        st->flags |= 8U;
        st->n_groups = (size_t)groups;
        st->groups = ar->groups;
        for (size_t k = 0; k < st->n_groups; k++) {
            ar->groups[k] = st->summary;
        }
    }
}

static void rm_bulk_check(const mxArray *a, const char *name)
{
    if (!mxIsDouble(a) || mxIsComplex(a)) {
        mexErrMsgIdAndTxt(RM_ID_ARG, "%s: inputs must be real double vectors", name);
    }
}

/* ('bulk', name, options, in1, ...): returns struct code, values, status, stats. */
static void rm_run_bulk(mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    const char *names[] = {"code", "values", "status", "stats"};
    char fname[128];
    const rm_bulk_entry *entry = NULL;
    const size_t entries = sizeof rm_bulk_table / sizeof rm_bulk_table[0];
    const double *in[3] = {NULL, NULL, NULL};
    RmBatchStats st;
    rm_bulk_arrays ar;
    uint32_t *ids = NULL;
    double *values = NULL;
    int32_t *status = NULL;
    mxArray *res = mxCreateStructMatrix(1, 1, 4, names);
    if (nrhs < 4 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], fname, sizeof fname) != 0 ||
        !mxIsStruct(prhs[2])) {
        mexErrMsgIdAndTxt(RM_ID_USAGE, "usage: ricemath_psychro_mex('bulk', name, options, input, ...)");
    }
    for (size_t k = 0; k < entries && entry == NULL; k++) {
        if (strcmp(rm_bulk_table[k].name, fname) == 0) {
            entry = &rm_bulk_table[k];
        }
    }
    if (entry == NULL) {
        mexErrMsgIdAndTxt(RM_ID_USAGE, "no bulk call for %s", fname);
        return;
    }
    if (nrhs - 3 != entry->nin) {
        mexErrMsgIdAndTxt(RM_ID_ARG, "%s: expected %d inputs", fname, entry->nin);
    }
    const size_t count = mxGetNumberOfElements(prhs[3]);
    for (int j = 0; j < entry->nin; j++) {
        rm_bulk_check(prhs[j + 3], fname);
        if (mxGetNumberOfElements(prhs[j + 3]) != count) {
            mexErrMsgIdAndTxt(RM_ID_ARG, "%s: input %d has a different size", fname, j + 1);
        }
        in[j] = mxGetPr(prhs[j + 3]);
    }
    rm_stats_set_up(&st, &ar, prhs[2]);
    const mxArray *gid = mxGetField(prhs[2], 0, "ids");
    if (gid != NULL && (st.flags & 8U) != 0U && mxGetNumberOfElements(gid) > 0U) {
        const size_t m = mxGetNumberOfElements(gid);
        ids = (uint32_t *)mxCalloc(m, sizeof *ids);
        for (size_t k = 0; k < m; k++) {
            ids[k] = (uint32_t)mxGetPr(gid)[k];
        }
        st.group_ids = ids;
        st.n_group_ids = m;
    }
    if (rm_field_double(prhs[2], "values", 1.0) != 0.0) {
        mxArray *v = mxCreateDoubleMatrix(1, (mwSize)count, mxREAL);
        mxArray *s = mxCreateNumericMatrix(1, (mwSize)count, mxINT32_CLASS, mxREAL);
        values = mxGetPr(v);
        status = (int32_t *)mxGetData(s);
        mxSetField(res, 0, "values", v);
        mxSetField(res, 0, "status", s);
    }
    const double first = rm_field_double(prhs[2], "first_row", 0.0);
    const int32_t code = entry->call(count, in[0], in[1], in[2], values, status,
                                               (uint64_t)first, st.flags != 0U ? &st : NULL);
    if (code != 0) {
        const char *kind = rm_psychro_error_kind_name(code);
        char id[96];
        (void)snprintf(id, sizeof id, "ricemath:psychro:%s", kind != NULL ? kind : "unknown");
        mxFree(ids);
        mexErrMsgIdAndTxt(id, "%s: %s (status %d)", fname, kind != NULL ? kind : "unknown",
                          (int)code);
    }
    mxSetField(res, 0, "code", mxCreateDoubleScalar((double)code));
    if (code == 0 && st.flags != 0U) {
        mxSetField(res, 0, "stats", rm_stats_out(&st, &ar));
    }
    mxFree(ids);
    plhs[0] = res;
}

/* ('bulk_merge', a, b, options): merge of two statistics structs, or the code of the C library. */
static void rm_run_bulk_merge(mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    RmBatchStats sts[2];
    rm_bulk_arrays ars[2];
    if (nrhs != 4 || !mxIsStruct(prhs[3])) {
        mexErrMsgIdAndTxt(RM_ID_USAGE, "usage: ricemath_psychro_mex('bulk_merge', a, b, options)");
    }
    for (int i = 0; i < 2; i++) {
        const mxArray *p = prhs[i + 1];
        const mxArray *s = mxGetField(p, 0, "summary");
        const mxArray *l = mxGetField(p, 0, "limits");
        const mxArray *h = mxGetField(p, 0, "histogram");
        const mxArray *g = mxGetField(p, 0, "groups");
        rm_stats_set_up(&sts[i], &ars[i], prhs[3]);
        if (s != NULL) {
            rm_summary_in(s, &sts[i].summary);
        }
        if (l != NULL) {
            const mxArray *b = mxGetField(l, 0, "below");
            const mxArray *a = mxGetField(l, 0, "at_or_above");
            for (uint32_t k = 0; k < sts[i].n_limits && b != NULL && a != NULL; k++) {
                sts[i].below[k] = (uint64_t)mxGetPr(b)[k];
                sts[i].at_or_above[k] = (uint64_t)mxGetPr(a)[k];
            }
        }
        if (h != NULL) {
            const mxArray *c = mxGetField(h, 0, "counts");
            if (c == NULL || mxGetNumberOfElements(c) != sts[i].bins) {
                mexErrMsgIdAndTxt(RM_ID_ARG, "statistics differ in bins");
            }
            for (size_t k = 0; k < sts[i].bins; k++) {
                ars[i].counts[k] = (uint64_t)mxGetPr(c)[k];
            }
            sts[i].hist_below = (uint64_t)rm_field_double(h, "below", 0.0);
            sts[i].hist_above = (uint64_t)rm_field_double(h, "above", 0.0);
        }
        if (g != NULL) {
            if (mxGetNumberOfElements(g) != sts[i].n_groups) {
                mexErrMsgIdAndTxt(RM_ID_ARG, "statistics differ in groups");
            }
            for (size_t k = 0; k < sts[i].n_groups; k++) {
                rm_summary_in(mxGetCell(g, (mwIndex)k), &ars[i].groups[k]);
            }
        }
    }
    const int32_t code = rm_psychro_stats_merge(&sts[0], &sts[1]);
    if (code != 0) {
        plhs[0] = mxCreateDoubleScalar((double)code);
    } else {
        plhs[0] = rm_stats_out(&sts[0], &ars[0]);
    }
}

#endif
