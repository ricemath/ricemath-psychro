/* C test of the batch calls with statistics. Reference: a second pass over the stored results.
 * Inputs are made by a counter (no stored fixture values); every 7th row is out of range and fails. */
#include "../generated/ricemath_psychro.h"
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>

#define N 1000
#define BINS 10
#define PARTS 4
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); return 1; } } while (0)

static double t[N];
static double w[N];
static double out[N];
static int32_t st[N];
static const double limit = 50000.0;
static double lo = 0.0;
static double hi = 0.0;

typedef struct {
    uint64_t count;
    uint64_t failed;
    double mean;
    double sd;
    double min;
    double max;
    uint64_t min_row;
    uint64_t max_row;
    uint64_t below;
    uint64_t above;
} Ref;

static Ref ref;
static uint64_t bins_ref[BINS];

static void make(void) {
    for (int i = 0; i < N; i++) {
        t[i] = (i % 7 == 3) ? (double)NAN : (double)(i % 45);
        w[i] = 0.002 + 0.00001 * (double)(i % 100);
    }
}

static void reference_row(Ref *r, size_t i, uint64_t *bins) {
    if (r->count == 0 || out[i] < r->min) {
        r->min = out[i];
        r->min_row = i;
    }
    if (r->count == 0 || out[i] > r->max) {
        r->max = out[i];
        r->max_row = i;
    }
    r->count++;
    r->mean += out[i];
    if (out[i] < limit) {
        r->below++;
    } else {
        r->above++;
    }
    if (out[i] >= lo && out[i] < hi) {
        bins[(size_t)((out[i] - lo) / (hi - lo) * BINS)]++;
    }
}

static void reference(Ref *r, uint64_t *bins) {
    memset(r, 0, sizeof *r);
    for (size_t i = 0; i < N; i++) {
        if (st[i] != 0) {
            r->failed++;
        } else {
            reference_row(r, i, bins);
        }
    }
    r->mean /= (double)r->count;
    for (size_t i = 0; i < N; i++) {
        if (st[i] == 0) {
            r->sd += (out[i] - r->mean) * (out[i] - r->mean);
        }
    }
    r->sd = sqrt(r->sd / (double)(r->count - 1));
}

static int near(double a, double b) { return fabs(a - b) <= 1e-9 * (fabs(b) + 1.0); }

static int same(const RmBatchStats *s, const Ref *r) {
    return s->summary.count == r->count && s->summary.failed == r->failed && near(s->summary.mean, r->mean)
        && near(s->summary.std_dev, r->sd) && s->summary.min == r->min && s->summary.max == r->max
        && s->summary.min_row == r->min_row && s->summary.max_row == r->max_row;
}

/* Bit-exact equality of two double columns (a NaN equals the same NaN). */
static int same_bits(const double *a, const double *b) {
    for (size_t i = 0; i < N; i++) {
        uint64_t x = 0;
        uint64_t y = 0;
        memcpy(&x, &a[i], sizeof x);
        memcpy(&y, &b[i], sizeof y);
        if (x != y) {
            return 0;
        }
    }
    return 1;
}

static int same_status(const int32_t *a, const int32_t *b) {
    for (size_t i = 0; i < N; i++) {
        if (a[i] != b[i]) {
            return 0;
        }
    }
    return 1;
}

static int same_bytes(const unsigned char *a, const unsigned char *b, size_t n) {
    for (size_t i = 0; i < n; i++) {
        if (a[i] != b[i]) {
            return 0;
        }
    }
    return 1;
}

static void setup(RmBatchStats *s, uint64_t *counts) {
    rm_psychro_stats_init(s, sizeof *s);
    s->flags = 1 | 2 | 4;
    s->n_limits = 1;
    s->limit[0] = limit;
    s->bins = BINS;
    s->low = lo;
    s->high = hi;
    s->counts = counts;
}

struct part {
    size_t from;
    size_t to;
    RmBatchStats s;
    uint64_t counts[BINS];
};

static void *work(void *p) {
    struct part *q = p;
    rm_psychro_moist_air_enthalpy_si_batch_stats(q->to - q->from, t + q->from, w + q->from, NULL, NULL, q->from, &q->s);
    return NULL;
}

static int test_equal_second_pass(void) {
    static double out2[N];
    static int32_t st2[N];
    uint64_t counts[BINS] = {0};
    RmBatchStats s;
    setup(&s, counts);
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, out2, st2, 0, &s) == 0);
    CHECK(same_bits(out, out2) && same_status(st, st2));
    CHECK(same(&s, &ref));
    CHECK(s.below[0] == ref.below && s.at_or_above[0] == ref.above);
    CHECK(memcmp(counts, bins_ref, sizeof counts) == 0);
    return 0;
}

static int test_null_stats(void) {
    static double out3[N];
    static int32_t st3[N];
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, out3, st3, 0, NULL) == 0);
    CHECK(same_bits(out, out3) && same_status(st, st3));
    return 0;
}

static int test_wrong_size(void) {
    RmBatchStats bad;
    unsigned char keep[sizeof(RmBatchStats)];
    RmBatchStats other;
    uint64_t counts[BINS] = {0};
    memset(&bad, 0xAB, sizeof bad);
    bad.size = sizeof bad + 8;
    memcpy(keep, &bad, sizeof bad);
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, NULL, NULL, 0, &bad) == 10);
    CHECK(same_bytes(keep, (const unsigned char *)&bad, sizeof bad));
    CHECK(rm_psychro_stats_init(&bad, sizeof bad + 8) == 10);
    CHECK(same_bytes(keep, (const unsigned char *)&bad, sizeof bad));
    setup(&other, counts);
    CHECK(rm_psychro_stats_merge(&bad, &other) == 10);
    return 0;
}

static int test_chunks(void) {
    uint64_t cc[BINS] = {0};
    RmBatchStats c;
    setup(&c, cc);
    for (size_t from = 0; from < N; from += 333) {
        size_t n = (N - from < 333) ? N - from : 333;
        CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(n, t + from, w + from, NULL, NULL, from, &c) == 0);
    }
    CHECK(same(&c, &ref));
    CHECK(memcmp(cc, bins_ref, sizeof cc) == 0);
    return 0;
}

static int test_threads(void) {
    pthread_t th[PARTS];
    struct part parts[PARTS];
    for (int k = 0; k < PARTS; k++) {
        parts[k].from = (size_t)k * (N / PARTS);
        parts[k].to = (size_t)(k + 1) * (N / PARTS);
        memset(parts[k].counts, 0, sizeof parts[k].counts);
        setup(&parts[k].s, parts[k].counts);
        CHECK(pthread_create(&th[k], NULL, work, &parts[k]) == 0);
    }
    for (int k = 0; k < PARTS; k++) {
        pthread_join(th[k], NULL);
    }
    for (int k = 1; k < PARTS; k++) {
        CHECK(rm_psychro_stats_merge(&parts[0].s, &parts[k].s) == 0);
    }
    CHECK(same(&parts[0].s, &ref));
    CHECK(memcmp(parts[0].counts, bins_ref, sizeof bins_ref) == 0);
    return 0;
}

static int group_ok(uint32_t k, const RmSummary *g) {
    uint64_t n = 0;
    uint64_t f = 0;
    double mn = 0;
    double mx = 0;
    for (size_t i = k; i < N; i += 3) {
        if (st[i] != 0) {
            f++;
        } else {
            mn = (n == 0 || out[i] < mn) ? out[i] : mn;
            mx = (n == 0 || out[i] > mx) ? out[i] : mx;
            n++;
        }
    }
    return g->count == n && g->failed == f && g->min == mn && g->max == mx;
}

static int test_groups(void) {
    static uint32_t ids[N];
    RmSummary g[3];
    RmBatchStats gs;
    RmBatchStats e;
    for (size_t i = 0; i < N; i++) {
        ids[i] = (uint32_t)(i % 3);
    }
    rm_psychro_stats_init(&gs, sizeof gs);
    rm_psychro_stats_init(&e, sizeof e);
    for (int k = 0; k < 3; k++) {
        g[k] = e.summary;
    }
    gs.flags = 8;
    gs.n_groups = 3;
    gs.group_ids = ids;
    gs.n_group_ids = N;
    gs.groups = g;
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, NULL, NULL, 0, &gs) == 0);
    for (uint32_t k = 0; k < 3; k++) {
        CHECK(group_ok(k, &g[k]));
    }
    ids[5] = 3; /* group out of range: refused, nothing written */
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(N, t, w, NULL, NULL, 0, &gs) == 11);
    return 0;
}

static int test_zero_and_failed(void) {
    static double badt[8];
    RmBatchStats z;
    rm_psychro_stats_init(&z, sizeof z);
    z.flags = 1;
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(0, NULL, NULL, NULL, NULL, 0, &z) == 0);
    CHECK(z.summary.count == 0 && z.summary.failed == 0);
    for (int i = 0; i < 8; i++) {
        badt[i] = (double)NAN;
    }
    CHECK(rm_psychro_moist_air_enthalpy_si_batch_stats(8, badt, w, NULL, NULL, 0, &z) == 0);
    CHECK(z.summary.count == 0 && z.summary.failed == 8 && isnan(z.summary.mean));
    return 0;
}

int main(void) {
    make();
    CHECK(rm_psychro_moist_air_enthalpy_si_batch(N, t, w, out, st) == 0);
    for (size_t i = 0; i < N; i++) {
        if (st[i] == 0 && out[i] > hi) {
            hi = out[i];
        }
    }
    hi += 1.0;
    reference(&ref, bins_ref);
    CHECK(ref.failed > 0);
    if (test_equal_second_pass() != 0 || test_null_stats() != 0 || test_wrong_size() != 0 || test_chunks() != 0) {
        return 1;
    }
    if (test_threads() != 0 || test_groups() != 0 || test_zero_and_failed() != 0) {
        return 1;
    }
    puts("ok");
    return 0;
}
