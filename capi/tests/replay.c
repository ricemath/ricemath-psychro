/* Replays the table of capi/examples/fixture_table.rs through the C library:
 *   replay <table.txt>
 * One line for each fixture row; <in> are the inputs in the order of the C signature:
 *   V id name unit prec <in> tol n {k want a s}   output k meets the error rule
 *   E id name unit prec <in> code                 the call returns this error code
 *   I id name unit f64 <in> tol via <args> R|{k want a s}   round trip through `via`;
 *     argument @k is output k of the first call; R: product of the outputs is 1 +- tol
 *   U id name si f64 <in> tol <ip in> dims        SI outputs in IP units agree with IP
 * Error rule of tools/wasm-replay/replay.js: e = |got - want| / (a |want| + s), or
 * |got - want| when the divisor is 0; a row passes when e <= tol (a NaN fails).
 * Exits 1 when a row fails, a row names a function that replay_table.h does not
 * have, or a function of replay_table.h got no row. */
#include "replay_table.h"
#include <errno.h>
#include <limits.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct rm_replay_entry Entry;
#define N_ENTRIES (sizeof rm_replay_table / sizeof rm_replay_table[0])
static long passed[N_ENTRIES], failed[N_ENTRIES];
static int bad; /* a token of the line is not a number */

static const char *next(void)
{
    const char *t = strtok(NULL, " \n");
    return t ? t : "";
}

/* Parse integer tokens without silently accepting malformed or overflowing values. */
static int integer(const char *t)
{
    char *end;
    errno = 0;
    long value = strtol(t, &end, 10);
    if (end == t || *end || errno == ERANGE || value < INT_MIN || value > INT_MAX) {
        bad = 1;
        return 0;
    }
    return (int)value;
}

static double parse(const char *t, int f32)
{
    char *end;
    double v = f32 ? (double)strtof(t, &end) : strtod(t, &end);
    if (end == t || *end) {
        bad = 1;
    }
    return v;
}

static double number(int f32) { return parse(next(), f32); }

static int integer(const char *text)
{
    char *end;
    errno = 0;
    long value = strtol(text, &end, 10);
    if (end == text || *end || errno == ERANGE || value < INT_MIN || value > INT_MAX) {
        bad = 1;
        return 0;
    }
    return (int)value;
}

static const Entry *find(const char *name, const char *unit, const char *prec)
{
    size_t i;
    for (i = 0; i < N_ENTRIES; i++) {
        const Entry *e = &rm_replay_table[i];
        if (!strcmp(e->name, name) && !strcmp(e->unit, unit) && !strcmp(e->precision, prec)) {
            return e;
        }
    }
    return NULL;
}

static int32_t call(const Entry *e, const double *in, double *out)
{
    float in32[8] = {0};
    float out32[8] = {0};
    int32_t code;
    int32_t k;
    if (!e->f32) {
        return e->f64(in, out);
    }
    for (k = 0; k < e->n_in; k++) {
        in32[k] = (float)in[k];
    }
    code = e->f32(in32, out32);
    for (k = 0; k < e->n_out; k++) {
        out[k] = out32[k];
    }
    return code;
}

static int32_t run(const Entry *e, double *out)
{
    double in[8] = {0};
    int k;
    for (k = 0; k < e->n_in; k++) {
        in[k] = number(e->f32 != NULL);
    }
    return call(e, in, out);
}

/* Reads `k want a s` and checks output k of `out`. */
static int output_ok(const Entry *e, const double *out, const char *k_text, double tol)
{
    int k = integer(k_text);
    double want = number(e->f32 != NULL);
    double a = number(0);
    double s = number(0);
    if (k < 0 || k >= e->n_out) {
        return 0;
    }
    double d = fabs(out[k] - want);
    double den = a * fabs(want) + s;
    return (den > 0 ? d / den : d) <= tol;
}

static double si_to_ip(char dim, double v)
{
    const double pound = 0.45359237;
    const double foot = 0.3048;
    const double inch = 0.0254;
    const double g0 = 9.80665;
    switch (dim) {
    case 'T': return v * 9.0 / 5.0 + 32.0;
    case 'P': return v / (pound * g0 / (inch * inch));
    case 'V': return v * pound / (foot * foot * foot);
    case 'D': return v * (foot * foot * foot) / pound;
    default: return v;
    }
}

<<<<<<< HEAD
/* Compare every requested output of a value row. */
static int check_values(const Entry *e, const double *out, double tol)
{
    for (int n = integer(next()); n > 0; n--) {
        if (!output_ok(e, out, next(), tol)) {
            return 0;
        }
    }
    return 1;
=======
static int check_inverse(const Entry *e, const double *out, double tol)
{
    const Entry *via = find(next(), e->unit, e->precision);
    double in[8] = {0};
    double other[8] = {0};
    const char *t;
    int k;
    if (!via) {
        return 0;
    }
    for (k = 0; k < via->n_in; k++) {
        t = next();
        in[k] = t[0] == '@' ? out[integer(t + 1) & 7] : parse(t, 0);
    }
    if (call(via, in, other) != 0) {
        return 0;
    }
    t = next();
    if (!strcmp(t, "R")) {
        return fabs(out[0] * other[0] - 1.0) <= tol;
    }
    return output_ok(via, other, t, tol);
}

static int check_units(const Entry *e, const double *out, double tol)
{
    const Entry *via = find(e->name, "ip", e->precision);
    double other[8] = {0};
    const char *dims;
    int k;
    if (!via || run(via, other) != 0) {
        return 0;
    }
    dims = next();
    if ((int)strlen(dims) != e->n_out) {
        return 0;
    }
    for (k = 0; k < e->n_out; k++) {
        double c = si_to_ip(dims[k], out[k]);
        double d = fabs(c - other[k]);
        double err = d;
        if (dims[k] == 'T') {
            err = d * 5.0 / 9.0;
        } else if (c != 0.0) {
            err /= fabs(c);
        }
        if (!(err <= tol)) {
            return 0;
        }
    }
    return 1;
}

static int check(char kind, const Entry *e)
{
    double out[8] = {0};
    int32_t code = run(e, out);
    double tol;
    if (kind == 'E') {
        return code == (int32_t)number(0);
    }
    tol = number(0);
    if (code != 0) {
        return 0;
    }
    if (kind == 'V') {
        for (int n = integer(next()); n > 0; n--) {
            if (!output_ok(e, out, next(), tol)) {
                return 0;
            }
        }
        return 1;
    }
    if (kind == 'I') {
        return check_inverse(e, out, tol);
    }
    return check_units(e, out, tol);
>>>>>>> origin/dev-001
}

/* Apply the inverse and check its round-trip result. */
static int check_inverse(const Entry *e, const double *out, double tol)
{
    double in[8] = {0};
    double other[8] = {0};
    const Entry *via = find(next(), e->unit, e->precision);
    if (!via) {
        return 0;
    }
    for (int k = 0; k < via->n_in; k++) {
        const char *t = next();
        in[k] = t[0] == '@' ? out[integer(t + 1) & 7] : parse(t, 0);
    }
    if (call(via, in, other) != 0) {
        return 0;
    }
    const char *t = next();
    if (!strcmp(t, "R")) {
        return fabs(out[0] * other[0] - 1.0) <= tol;
    }
    return output_ok(via, other, t, tol);
}

/* U: dims has one letter for each output (T P V D, S for no unit). */
static int check_units(const Entry *e, const double *out, double tol)
{
    double other[8] = {0};
    const Entry *via = find(e->name, "ip", e->precision);
    if (!via || run(via, other) != 0) {
        return 0;
    }
    const char *t = next();
    if ((int)strlen(t) != e->n_out) {
        return 0;
    }
    for (int k = 0; k < e->n_out; k++) {
        double c = si_to_ip(t[k], out[k]);
        double d = fabs(c - other[k]);
        double err = c != 0.0 ? d / fabs(c) : d;
        if (t[k] == 'T') {
            err = d * 5.0 / 9.0;
        }
        if (!(err <= tol)) {
            return 0;
        }
    }
    return 1;
}

static int check(char kind, const Entry *e)
{
    double out[8] = {0};
    int32_t code = run(e, out);
    if (kind == 'E') {
        return code == (int32_t)number(0);
    }
    double tol = number(0);
    if (code != 0) {
        return 0;
    }
    switch (kind) {
    case 'V': return check_values(e, out, tol);
    case 'I': return check_inverse(e, out, tol);
    default: return check_units(e, out, tol);
    }
}

int main(int argc, char **argv)
{
    static char line[8192];
    long rows[2] = {0, 0};
    long fails = 0;
    long status = 0;
    size_t i;
    FILE *f = argc == 2 ? fopen(argv[1], "r") : NULL;
    if (!f) {
        fprintf(stderr, "usage: replay <table.txt>\n");
        return 2;
    }
    while (fgets(line, sizeof line, f)) {
        const char *kind = strtok(line, " \n");
        const char *id;
        const char *name;
        const char *unit;
        const char *prec;
        const Entry *e;
        if (!kind) {
            continue;
        }
<<<<<<< HEAD
        id = next();
        name = next();
        unit = next();
        prec = next();
=======
        id = next(), name = next(), unit = next(), prec = next();
>>>>>>> origin/dev-001
        bad = 0;
        e = find(name, unit, prec);
        if (!e) {
            printf("FAIL %s: no function %s %s %s in replay_table.h\n", id, name, unit, prec);
            status = 1;
        } else if (strlen(kind) == 1 && strchr("VEIU", kind[0]) && check(kind[0], e) && !bad &&
                   !*next()) {
            passed[e - rm_replay_table]++;
        } else {
            printf("FAIL %s (%s %s %s)\n", id, name, unit, prec);
            failed[e - rm_replay_table]++;
        }
    }
    fclose(f);
    for (i = 0; i < N_ENTRIES; i++) {
        const Entry *e = &rm_replay_table[i];
        printf("rm_psychro_%s_%s%s: %ld passed, %ld failed%s\n", e->name, e->unit,
               e->f32 ? "_f32" : "", passed[i], failed[i],
               (passed[i] + failed[i]) ? "" : " (FAIL: no row)");
        if (failed[i] || passed[i] + failed[i] == 0) {
            status = 1;
        }
        rows[e->f32 != NULL] += passed[i] + failed[i];
        fails += failed[i];
    }
    printf("total: %ld f64 rows, %ld f32 rows, %ld failed, %d functions\n", rows[0], rows[1],
           fails, (int)N_ENTRIES);
    return (int)status;
}
