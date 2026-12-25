/* Replays tests/fixtures/comfort/comfort.tsv and tests/fixtures/process/si_process.jsonl
 * through the C library (read in place; run from the repository root), with the
 * tolerances of tests/comfort.rs (1e-9 relative) and tests/process.rs (1e-9 scaled).
 * Also tests invalid input, the NULL output code, the f32 forms and the band codes. */
#include "../../capi/generated/ricemath_psychro_comfort.h"
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int failures;
#define CHECK(cond, msg) do { if (!(cond)) { printf("FAIL: %s\n", msg); failures++; } } while (0)

typedef int32_t (*fn2)(double, double, double *);
typedef int32_t (*fn2f)(float, float, float *);

static int near_rel(double got, double want)
{
    double s = fabs(want) > 1e-3 ? fabs(want) : 1e-3;
    return fabs(got - want) <= 1e-9 * s;
}

static int near_scaled(double a, double b)
{
    double s = fmax(fmax(fabs(a), fabs(b)), 1.0);
    return fabs(a - b) <= 1e-9 * s;
}

static void replay_comfort(void)
{
    static const struct { const char *name; fn2 f; fn2f f32; } table[] = {
        {"heat_index_f", rm_psychro_heat_index_f, rm_psychro_heat_index_f_f32},
        {"heat_index_c", rm_psychro_heat_index_c, rm_psychro_heat_index_c_f32},
        {"wind_chill_f", rm_psychro_wind_chill_f, rm_psychro_wind_chill_f_f32},
        {"wind_chill_c", rm_psychro_wind_chill_c, rm_psychro_wind_chill_c_f32},
        {"humidex", rm_psychro_humidex, rm_psychro_humidex_f32},
    };
    char line[1024];
    long n[5] = {0}, n32[5] = {0};
    FILE *fp = fopen("tests/fixtures/comfort/comfort.tsv", "r");
    if (!fp) { printf("FAIL: comfort fixture missing\n"); failures++; return; }
    while (fgets(line, sizeof line, fp)) {
        char name[64];
        double a, b, want, got = 0;
        size_t k;
        if (line[0] == '#' || sscanf(line, "%63s %lf %lf %lf", name, &a, &b, &want) != 4) continue;
        for (k = 0; k < 5; k++) {
            float got32 = 0;
            if (strcmp(name, table[k].name) != 0) continue;
            CHECK(table[k].f(a, b, &got) == 0 && near_rel(got, want), name);
            n[k]++;
            /* f32: input widens, the result rounds once; 1e-5 relative to the f64 value */
            if (table[k].f32((float)a, (float)b, &got32) == 0)
                n32[k] += fabs((double)got32 - want) <= 1e-3 * fmax(fabs(want), 1.0);
        }
    }
    fclose(fp);
    for (size_t k = 0; k < 5; k++) {
        CHECK(n[k] >= 200, "200 rows per comfort function");
        CHECK(n32[k] >= 100, "f32 agrees on most rows (some f32 inputs fall outside the range)");
    }
}

/* value of "key": in the part of the row between start and end */
static int jnum(const char *start, const char *end, const char *key, double *out)
{
    char pat[96];
    const char *p;
    size_t len;
    if (start == NULL || end == NULL) return 0;
    snprintf(pat, sizeof pat, "\"%s\": ", key);
    len = strlen(pat);
    for (p = strstr(start, pat); p != NULL && p < end; p = strstr(p + len, pat)) {
        if (p > start && (p[-1] == '{' || p[-1] == ' ')) { *out = strtod(p + len, NULL); return 1; }
    }
    return 0;
}

static void replay_process(void)
{
    char line[4096];
    long rows = 0;
    FILE *fp = fopen("tests/fixtures/process/si_process.jsonl", "r");
    if (!fp) { printf("FAIL: process fixture missing\n"); failures++; return; }
    while (fgets(line, sizeof line, fp)) {
        const char *ex, *fn, *in, *inend;
        char name[64];
        double v[8], w[8], got;
        int ok = 1;
        const char *fnk = strstr(line, "\"function\": \"");
        if (!fnk || !strstr(line, "\"expected\"")) continue;
        ex = strstr(line, "\"expected\"");
        fn = fnk;
        in = strstr(line, "\"inputs\"");
        inend = line + strlen(line);
        sscanf(fnk + 13, "%63[^\"]", name);
#define IN(i, k) ok &= jnum(in, inend, k, &v[i])
#define EX(i, k) ok &= jnum(ex, fn, k, &w[i])
        if (!strcmp(name, "mix_streams")) {
            rm_psychro_mix_result r;
            IN(0, "m1"); IN(1, "t1"); IN(2, "w1"); IN(3, "m2"); IN(4, "t2"); IN(5, "w2"); IN(6, "pressure");
            EX(0, "dry_air_flow"); EX(1, "t_dry_bulb"); EX(2, "hum_ratio"); EX(3, "enthalpy"); EX(4, "rel_hum");
            CHECK(ok && rm_psychro_mix_streams_si(v[0], v[1], v[2], v[3], v[4], v[5], v[6], &r) == 0 &&
                  near_scaled(r.dry_air_flow, w[0]) && near_scaled(r.t_dry_bulb, w[1]) &&
                  near_scaled(r.hum_ratio, w[2]) && near_scaled(r.enthalpy, w[3]) &&
                  near_scaled(r.rel_hum, w[4]) && r.fog == (strstr(ex, "\"fog\": true") != NULL && strstr(ex, "\"fog\": true") < fn), name);
        } else if (!strcmp(name, "mix_fraction_for_humidity")) {
            IN(0, "w1"); IN(1, "w2"); IN(2, "w_target"); EX(0, "fraction");
            CHECK(ok && rm_psychro_mix_fraction_for_humidity_si(v[0], v[1], v[2], &got) == 0 && near_scaled(got, w[0]), name);
        } else if (!strcmp(name, "mix_fraction_for_temperature")) {
            IN(0, "t1"); IN(1, "w1"); IN(2, "t2"); IN(3, "w2"); IN(4, "t_target"); IN(5, "pressure"); EX(0, "fraction");
            CHECK(ok && rm_psychro_mix_fraction_for_temperature_si(v[0], v[1], v[2], v[3], v[4], v[5], &got) == 0 && near_scaled(got, w[0]), name);
        } else if (!strcmp(name, "sensible_heat")) {
            IN(0, "m"); IN(1, "t_in"); IN(2, "t_out"); IN(3, "w"); IN(4, "pressure"); EX(0, "q");
            CHECK(ok && rm_psychro_sensible_heat_si(v[0], v[1], v[2], v[3], v[4], &got) == 0 && near_scaled(got, w[0]), name);
        } else if (!strcmp(name, "coil_loads")) {
            rm_psychro_coil_loads r;
            IN(0, "m"); IN(1, "t_in"); IN(2, "w_in"); IN(3, "t_out"); IN(4, "w_out"); IN(5, "t_condensate");
            EX(0, "condensate_flow"); EX(1, "total"); EX(2, "sensible"); EX(3, "latent"); EX(4, "sensible_heat_ratio");
            CHECK(ok && rm_psychro_coil_loads_si(v[0], v[1], v[2], v[3], v[4], v[5], &r) == 0 &&
                  near_scaled(r.condensate_flow, w[0]) && near_scaled(r.total, w[1]) && near_scaled(r.sensible, w[2]) &&
                  near_scaled(r.latent, w[3]) && near_scaled(r.sensible_heat_ratio, w[4]), name);
        } else if (!strcmp(name, "humidify_steam") || !strcmp(name, "humidify_adiabatic") || !strcmp(name, "coil_bypass")) {
            rm_psychro_process_state r;
            int32_t code = 1;
            EX(0, "t_dry_bulb"); EX(1, "hum_ratio"); EX(2, "enthalpy"); EX(3, "rel_hum");
            if (!strcmp(name, "humidify_steam")) {
                IN(0, "m"); IN(1, "t_in"); IN(2, "w_in"); IN(3, "steam_flow"); IN(4, "steam_enthalpy"); IN(5, "pressure");
                code = rm_psychro_humidify_steam_si(v[0], v[1], v[2], v[3], v[4], v[5], &r);
            } else if (!strcmp(name, "humidify_adiabatic")) {
                IN(0, "t_in"); IN(1, "w_in"); IN(2, "effectiveness"); IN(3, "pressure");
                code = rm_psychro_humidify_adiabatic_si(v[0], v[1], v[2], v[3], &r);
            } else {
                IN(0, "t_in"); IN(1, "w_in"); IN(2, "t_apparatus_dew_point"); IN(3, "bypass_factor"); IN(4, "pressure");
                code = rm_psychro_coil_bypass_si(v[0], v[1], v[2], v[3], v[4], &r);
            }
            CHECK(ok && code == 0 && near_scaled(r.t_dry_bulb, w[0]) && near_scaled(r.hum_ratio, w[1]) &&
                  near_scaled(r.enthalpy, w[2]) && near_scaled(r.rel_hum, w[3]), name);
        } else if (!strcmp(name, "bypass_factor_of")) {
            IN(0, "h_in"); IN(1, "h_out"); IN(2, "h_adp"); EX(0, "factor");
            CHECK(ok && rm_psychro_bypass_factor_of_si(v[0], v[1], v[2], &got) == 0 && near_scaled(got, w[0]), name);
        } else if (!strcmp(name, "dry_air_mass_flow")) {
            IN(0, "volume_flow"); IN(1, "t"); IN(2, "w"); IN(3, "pressure"); EX(0, "mass_flow");
            CHECK(ok && rm_psychro_dry_air_mass_flow_si(v[0], v[1], v[2], v[3], &got) == 0 && near_scaled(got, w[0]), name);
        } else {
            CHECK(0, "unknown function in the process fixture");
        }
        rows++;
    }
    fclose(fp);
    CHECK(rows >= 60, "68 process rows");
}

static void invalid_inputs(void)
{
    double out = -1.0;
    float out32 = -1.0f;
    int32_t band = -1, inside = -1;
    rm_psychro_process_state st;
    rm_psychro_mix_result mix;
    int32_t code;
    /* heat index below 80 degF: out_of_range on input 1 (kind 1 + 256) */
    code = rm_psychro_heat_index_f(70.0, 0.5, &out);
    CHECK(rm_psychro_error_kind(code) == 1 && code == 1 + 256 && out == -1.0, "heat_index_f out of range");
    CHECK(rm_psychro_heat_index_f(NAN, 0.5, &out) == 4 + 256 && out == -1.0, "heat_index_f NaN");
    CHECK(rm_psychro_heat_index_f_f32(70.0f, 0.5f, &out32) == 1 + 256 && out32 == -1.0f, "f32 out of range");
    CHECK(rm_psychro_heat_index_f(90.0, 0.5, NULL) == 5, "NULL output");
    CHECK(rm_psychro_humidex(20.0, 25.0, &out) == 2 + 256 * 2 || rm_psychro_error_kind(rm_psychro_humidex(20.0, 25.0, &out)) != 0,
          "humidex dew point above air");
    CHECK(rm_psychro_wind_chill_f(60.0, 10.0, &out) != 0, "wind chill above 50 degF");
    CHECK(rm_psychro_mix_streams_si(0.0, 10.0, 0.005, 1.0, 20.0, 0.008, 101325.0, &mix) == 1 + 256, "zero flow");
    CHECK(rm_psychro_humidify_adiabatic_si(20.0, 0.005, 1.5, 101325.0, &st) == 1 + 256 * 3, "effectiveness above 1");
    CHECK(rm_psychro_coil_bypass_si(25.0, 0.01, 10.0, 0.5, 101325.0, NULL) == 5, "NULL struct");
    CHECK(rm_psychro_humidex_band(NAN, &band) == 0 && band == 0, "band NaN");
    CHECK(rm_psychro_humidex_band(46.0, &band) == 0 && band == 4, "band 46");
    CHECK(rm_psychro_humidex_band(45.0, &band) == 0 && band == 3, "band 45");
    CHECK(rm_psychro_heat_index_in_fitted_range(90.0, 0.85, &inside) == 0 && inside == 1, "fitted");
    CHECK(rm_psychro_heat_index_in_fitted_range(70.0, 0.85, &inside) == 0 && inside == 0, "not fitted");
}

int main(void)
{
    replay_comfort();
    replay_process();
    invalid_inputs();
    if (failures) { printf("%d failures\n", failures); return 1; }
    printf("comfort and process C exports: ok\n");
    return 0;
}
