/* Thread test of the C library: one thread computes the results of N calls of three
 * functions (closed: moist_air_enthalpy; composite with an iteration: t_wet_bulb_from_rel_hum;
 * bundle: calc_from_t_wet_bulb), then THREADS threads make the same N calls of each function
 * at the same time, each from a different start, and compare every result bit for bit.
 * Exits 1 at the first difference, 2 when a thread cannot be started. */
#include "ricemath_psychro.h"
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define N 100000
#define THREADS 4
#define BUNDLE_OUT 7

struct result { /* code[3] is unused. */
    int32_t code[4];
    double enthalpy;
    double t_wet_bulb;
    double bundle[BUNDLE_OUT];
};

struct job {
    long index;
    int failed;
};

static struct result *expected;

/* Compare object bytes: signed zeros and NaN payloads must also agree. */
static int same_bytes(const void *a, const void *b, size_t size)
{
    return memcmp(a, b, size) == 0;
}

/* Inputs differ for each call i: dry bulb 0 to 45 degC and three other values in their ranges. */
static double frac(long i, double step)
{
    double x = (double)i * step;
    return x - (double)(long)x;
}

static void compute(long i, struct result *r)
{
    double t = 45.0 * (double)i / N;
    double p = 70000.0 + 35000.0 * frac(i, 0.3819660112501051);
    double *b = r->bundle;
    memset(r, 0, sizeof *r);
    r->code[0] = rm_psychro_moist_air_enthalpy_si(t, 0.03 * frac(i, 0.6180339887498949), &r->enthalpy);
    r->code[1] = rm_psychro_t_wet_bulb_from_rel_hum_si(t, 0.02 + 0.98 * frac(i, 0.7548776662466927), p,
                                                       &r->t_wet_bulb);
    r->code[2] = rm_psychro_calc_from_t_wet_bulb_si(t, t - 12.0 * frac(i, 0.5698402909980532) * t / 45.0, p,
                                                    &b[0], &b[1], &b[2], &b[3], &b[4], &b[5], &b[6]);
}

/* Compare floating-point bits, including signed zero and NaN payloads, without struct padding. */
static int same_bits(const double *a, const double *b, size_t count)
{
    for (size_t i = 0; i < count; i++) {
        unsigned char a_bits[sizeof(double)];
        unsigned char b_bits[sizeof(double)];
        memcpy(a_bits, &a[i], sizeof a_bits);
        memcpy(b_bits, &b[i], sizeof b_bits);
        if (memcmp(a_bits, b_bits, sizeof a_bits) != 0) {
            return 0;
        }
    }
    return 1;
}

static void *worker(void *arg)
{
<<<<<<< HEAD
    struct job *job = arg;
    long start = job->index * (N / THREADS);
=======
    size_t thread = *(size_t *)arg;
    long start = (long)thread * (N / THREADS);
>>>>>>> origin/dev-001
    long k;
    struct result r;
    for (k = 0; k < N; k++) {
        long i = (start + k) % N;
        compute(i, &r);
<<<<<<< HEAD
        if (!same_bytes(&r, &expected[i], sizeof r)) {
            fprintf(stderr, "FAIL: thread %ld, call %ld differs from the single-thread result\n",
                    job->index, i);
            job->failed = 1;
            return NULL;
=======
        if (memcmp(r.code, expected[i].code, sizeof r.code) != 0 ||
            !same_bits(&r.enthalpy, &expected[i].enthalpy, 1) ||
            !same_bits(&r.t_wet_bulb, &expected[i].t_wet_bulb, 1) ||
            !same_bits(r.bundle, expected[i].bundle, BUNDLE_OUT)) {
            fprintf(stderr, "FAIL: thread %ld, call %ld differs from the single-thread result\n",
                    (long)thread, i);
            exit(1);
>>>>>>> origin/dev-001
        }
    }
    return NULL;
}

int main(void)
{
    pthread_t threads[THREADS];
<<<<<<< HEAD
    struct job jobs[THREADS] = {0};
=======
    size_t thread_ids[THREADS];
>>>>>>> origin/dev-001
    long i;
    long ok = 0;
    size_t t;
    expected = calloc(N, sizeof *expected);
    if (!expected) {
        return 2;
    }
    for (i = 0; i < N; i++) {
        compute(i, &expected[i]);
        ok += !expected[i].code[0] + !expected[i].code[1] + !expected[i].code[2];
    }
    for (t = 0; t < THREADS; t++) {
<<<<<<< HEAD
        jobs[t].index = (long)t;
        if (pthread_create(&threads[t], NULL, worker, &jobs[t]) != 0) {
=======
        thread_ids[t] = t;
        if (pthread_create(&threads[t], NULL, worker, &thread_ids[t]) != 0) {
>>>>>>> origin/dev-001
            return 2;
        }
    }
    for (t = 0; t < THREADS; t++) {
        if (pthread_join(threads[t], NULL) != 0) {
            return 2;
        }
    }
    for (t = 0; t < THREADS; t++) {
        if (jobs[t].failed) {
            free(expected);
            return 1;
        }
    }
    printf("threads: %d threads x 3 functions x %d calls = %ld calls, all bit-equal to one thread "
           "(%ld of the %d single-thread calls succeeded)\n",
           THREADS, N, (long)THREADS * 3 * N, ok, 3 * N);
    free(expected);
    return 0;
}
