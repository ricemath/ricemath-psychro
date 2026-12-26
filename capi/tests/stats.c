/* C test of the batch calls with statistics. Reference: a second pass over the stored results.
 * Inputs are made by a counter (no stored fixture values); every 7th row is out of range and fails. */
#include "../generated/ricemath_psychro.h"
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>

#define N 1000
#define BINS 10
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)

static double t[N], w[N], out[N];
static int32_t st[N];

static void make(void) {
    for (int i = 0; i < N; i++) {
        t[i] = (i % 7 == 3) ? (double)NAN : (double)(i % 45);
        w[i] = 0.002 + 0.00001 * (double)(i % 100);
    }
}

typedef struct { uint64_t count, failed; double mean, sd, min, max; uint64_t min_row, max_row, below, above; } Ref;

static Ref reference(size_t from, size_t to, double limit, double lo, double hi, uint64_t *bins) {
    Ref r = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0};
    for (size_t i = from; i < to; i++) {
        if (st[i] != 0) { r.failed++; continue; }
        if (r.count == 0 || out[i] < r.min) { r.min = out[i]; r.min_row = i; }
        if (r.count == 0 || out[i] > r.max) { r.max = out[i]; r.max_row = i; }
        r.count++; r.mean += out[i];
        if (out[i] < limit) r.below++; else r.above++;
        if (bins != NULL && out[i] >= lo && out[i] < hi) bins[(size_t)((out[i] - lo) / (hi - lo) * BINS)]++;
    }
    r.mean /= (double)r.count;
    for (size_t i = from; i < to; i++) if (st[i] == 0) r.sd += (out[i] - r.mean) * (out[i] - r.mean);
    r.sd = sqrt(r.sd / (double)(r.count - 1));
    return r;
}

static int near(double a, double b) { return fabs(a - b) <= 1e-9 * (fabs(b) + 1.0); }

static int same(const RmBatchStats *s, const Ref *r) {
    return s->summary.count == r->count && s->summary.failed == r->failed && near(s->summary.mean, r->mean)
        && near(s->summary.std_dev, r->sd) && s->summary.min == r->min && s->summary.max == r->max
        && s->summary.min_row == r->min_row && s->summary.max_row == r->max_row;
}

static void setup(RmBatchStats *s, double limit, double lo, double hi, uint64_t *counts) {
    rm_psychro_stats_init(s, sizeof *s);
    s->flags = 1 | 2 | 4;
    s->n_limits = 1; s->limit[0] = limit;
    s->bins = BINS; s->low = lo; s->high = hi; s->counts = counts;
}

struct part { size_t from, to; RmBatchStats s; uint64_t counts[BINS]; };

static void *work(void *p) {
    struct part *q = p;
    rm_psychro_moist_air_enthalpy_si_batch_stats(q->to - q->from, t + q->from, w + q->from, NULL, NULL, q->from, &q->s);
    return NULL;
}

int main(void) {
    make();
    /* Plain call, then the reference over the stored results. */
    CHECK(rm_psychro_moist_air_enthalpy_si_batch(N, t, w, out, st) == 0);
    double lo = 0.0, hi = 0.0;
    for (int i = 0; i < N; i++) if (st[i] == 0) { if (hi == 0.0 || out[i] > hi) hi = out[i]; }
    hi += 1.0; lo = 0.0;
    double limit = 50000.0;
    uint64_t bins_ref[BINS] = {0};
    Ref ref = reference(0, N, limit, lo, hi, bins_ref);
    CHECK(ref.failed > 0);

    /* Statistics equal a second pass; the stored values equal the plain call bit for bit. */
    static double out2[N]; static int32_t st2[N];
    uint64_t counts[BINS] = {0};
    RmBatchStats s; setup(&s, limit, lo, hi, counts);
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, out2, st2, 0, &s) == 0);
    CHECK(memcmp(out, out2, sizeof out) == 0 && memcmp(st, st2, sizeof st) == 0);
    CHECK(same(&s, &ref));
    CHECK(s.below[0] == ref.below && s.at_or_above[0] == ref.above);
    CHECK(memcmp(counts, bins_ref, sizeof counts) == 0);

    /* NULL stats: the plain result bits. */
    static double out3[N]; static int32_t st3[N];
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, out3, st3, 0, NULL) == 0);
    CHECK(memcmp(out, out3, sizeof out) == 0 && memcmp(st, st3, sizeof st) == 0);

    /* Wrong size: error status, no write. */
    RmBatchStats bad; memset(&bad, 0xAB, sizeof bad); bad.size = sizeof bad + 8;
    RmBatchStats keep = bad;
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, NULL, NULL, 0, &bad) == 10);
    CHECK(memcmp(&bad, &keep, sizeof bad) == 0);
    CHECK(rm_psychro_stats_init(&bad, sizeof bad + 8) == 10 && memcmp(&bad, &keep, sizeof bad) == 0);
    CHECK(rm_psychro_stats_merge(&bad, &s) == 10);

    /* Chunks with their first row number continue the statistics (no stored column). */
    uint64_t cc[BINS] = {0};
    RmBatchStats c; setup(&c, limit, lo, hi, cc);
    for (size_t from = 0; from < N; from += 333) {
        size_t n = (N - from < 333) ? N - from : 333;
        CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(n, t + from, w + from, NULL, NULL, from, &c) == 0);
    }
    CHECK(same(&c, &ref));
    CHECK(memcmp(cc, bins_ref, sizeof cc) == 0);

    /* Four threads, then merge. */
    pthread_t th[4]; struct part parts[4];
    for (int k = 0; k < 4; k++) {
        parts[k].from = (size_t)k * (N / 4); parts[k].to = (size_t)(k + 1) * (N / 4);
        memset(parts[k].counts, 0, sizeof parts[k].counts);
        setup(&parts[k].s, limit, lo, hi, parts[k].counts);
        CHECK(pthread_create(&th[k], NULL, work, &parts[k]) == 0);
    }
    for (int k = 0; k < 4; k++) pthread_join(th[k], NULL);
    for (int k = 1; k < 4; k++) CHECK(rm_psychro_stats_merge(&parts[0].s, &parts[k].s) == 0);
    CHECK(same(&parts[0].s, &ref));
    CHECK(memcmp(parts[0].counts, bins_ref, sizeof bins_ref) == 0);
    CHECK(rm_psychro_stats_merge(&parts[0].s, &c) == 0 && parts[0].s.summary.count == 2 * ref.count);

    /* Groups: the group number of each row is row % 3. */
    static uint32_t ids[N]; RmSummary g[3]; RmBatchStats gs;
    for (int i = 0; i < N; i++) ids[i] = (uint32_t)(i % 3);
    rm_psychro_stats_init(&gs, sizeof gs);
    for (int k = 0; k < 3; k++) { RmBatchStats e; rm_psychro_stats_init(&e, sizeof e); g[k] = e.summary; }
    gs.flags = 8; gs.n_groups = 3; gs.group_ids = ids; gs.n_group_ids = N; gs.groups = g;
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, NULL, NULL, 0, &gs) == 0);
    for (int k = 0; k < 3; k++) {
        uint64_t n = 0, f = 0; double mn = 0, mx = 0;
        for (int i = k; i < N; i += 3) {
            if (st[i] != 0) { f++; continue; }
            if (n == 0 || out[i] < mn) mn = out[i];
            if (n == 0 || out[i] > mx) mx = out[i];
            n++;
        }
        CHECK(g[k].count == n && g[k].failed == f && g[k].min == mn && g[k].max == mx);
    }
    ids[5] = 3; /* group out of range: refused, nothing written */
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, NULL, NULL, 0, &gs) == 11);

    /* Zero rows and all rows failed. */
    RmBatchStats z; rm_psychro_stats_init(&z, sizeof z); z.flags = 1;
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(0, NULL, NULL, NULL, NULL, 0, &z) == 0);
    CHECK(z.summary.count == 0 && z.summary.failed == 0);
    static double badt[8]; for (int i = 0; i < 8; i++) badt[i] = (double)NAN;
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(8, badt, w, NULL, NULL, 0, &z) == 0);
    CHECK(z.summary.count == 0 && z.summary.failed == 8 && isnan(z.summary.mean));
    puts("ok");
    return 0;
}
