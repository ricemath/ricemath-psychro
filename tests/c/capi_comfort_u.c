/* Given a row of tests/fixtures/comfort/comfort.tsv (read in place; run from the repository
 * root), when the C export with an uncertainty runs, then the standard deviation agrees at the
 * tolerance of tests/comfort.rs (1e-8 relative). The other four functions have no reference
 * rows: their value is checked against the plain export and the deviation against zero. */
#include "../../capi/generated/ricemath_psychro_comfort_uncertain.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static int failures;
#define CHECK(cond, msg) do { if (!(cond)) { printf("FAIL: %s\n", msg); failures++; } } while (0)

typedef int32_t (*fnu)(rm_measured, rm_measured, double, rm_measured_out *);
typedef int32_t (*fnu32)(rm_measured_f32, rm_measured_f32, double, rm_measured_out_f32 *);

static int near_rel(double got, double want, double rel)
{
    double s = fabs(want) > 1e-3 ? fabs(want) : 1e-3;
    return fabs(got - want) <= rel * s;
}

static void replay(void)
{
    static const struct { const char *name; fnu f; fnu32 f32; } table[] = {
        {"heat_index_f_u", rm_psychro_heat_index_f_u, rm_psychro_heat_index_f_u_f32},
        {"wind_chill_f_u", rm_psychro_wind_chill_f_u, rm_psychro_wind_chill_f_u_f32},
        {"wind_chill_c_u", rm_psychro_wind_chill_c_u, rm_psychro_wind_chill_c_u_f32},
        {"humidex_u", rm_psychro_humidex_u, rm_psychro_humidex_u_f32},
    };
    char line[1024];
    long n[4] = {0}, n32[4] = {0};
    FILE *fp = fopen("tests/fixtures/comfort/comfort.tsv", "r");
    if (!fp) { printf("FAIL: comfort fixture missing\n"); failures++; return; }
    while (fgets(line, sizeof line, fp)) {
        char name[64];
        double a, b, sa, sb, fit, want;
        size_t k;
        if (line[0] == '#'
            || sscanf(line, "%63s %lf %lf %lf %lf %lf %lf", name, &a, &b, &sa, &sb, &fit, &want) != 7)
            continue;
        for (k = 0; k < 4; k++) {
            rm_measured_out o = {0};
            rm_measured_out_f32 o32 = {0};
            rm_measured ma = {a, sa}, mb = {b, sb};
            rm_measured_f32 fa = {(float)a, (float)sa}, fb = {(float)b, (float)sb};
            if (strcmp(name, table[k].name) != 0) continue;
            CHECK(table[k].f(ma, mb, fit, &o) == 0 && near_rel(o.std_dev, want, 1e-8), name);
            n[k]++;
            /* f32: inputs round, so only the order of size is held (1e-2 relative) */
            if (table[k].f32(fa, fb, fit, &o32) == 0)
                n32[k] += near_rel((double)o32.std_dev, want, 1e-2);
        }
    }
    fclose(fp);
    for (size_t k = 0; k < 4; k++) {
        CHECK(n[k] == 50, "50 reference rows per function");
        CHECK(n32[k] >= 25, "f32 agrees on most rows");
    }
}

static void plain_value(void)
{
    rm_measured_out o;
    double v;
    rm_measured t = {35.0, 0.5}, h = {0.6, 0.03}, d = {30.0, 0.5};
    CHECK(rm_psychro_heat_index_c_u(t, h, 0.7, &o) == 0, "heat_index_c_u ok");
    CHECK(rm_psychro_heat_index_c(35.0, 0.6, &v) == 0 && o.value == v, "heat_index_c_u value");
    CHECK(o.std_dev >= 0.7, "heat_index_c_u fit uncertainty");
    CHECK(rm_psychro_humidex_from_rh_u(d, h, 0.0, &o) == 0, "humidex_from_rh_u ok");
    CHECK(rm_psychro_humidex_from_rh(30.0, 0.6, &v) == 0 && o.value == v, "humidex_from_rh_u value");
    CHECK(o.std_dev > 0.0, "humidex_from_rh_u deviation");
}

static void process(void)
{
    rm_psychro_mix_result_u mix;
    rm_psychro_mix_result plain;
    rm_psychro_coil_loads_u coil;
    rm_psychro_coil_loads cplain;
    rm_measured m1 = {1.0, 0.01}, t1 = {5.0, 0.2}, w1 = {0.004, 0.0002};
    rm_measured m2 = {2.0, 0.01}, t2 = {25.0, 0.2}, w2 = {0.010, 0.0002};
    rm_measured m = {1.0, 0.01}, ti = {30.0, 0.2}, wi = {0.014, 0.0002};
    rm_measured to = {12.0, 0.2}, wo = {0.0085, 0.0002}, tc = {12.0, 0.5};
    CHECK(rm_psychro_mix_streams_si_u(m1, t1, w1, m2, t2, w2, 101325.0, &mix) == 0, "mix ok");
    CHECK(rm_psychro_mix_streams_si(1.0, 5.0, 0.004, 2.0, 25.0, 0.010, 101325.0, &plain) == 0,
          "mix plain ok");
    CHECK(mix.t_dry_bulb.value == plain.t_dry_bulb && mix.fog == plain.fog, "mix value");
    CHECK(mix.t_dry_bulb.std_dev > 0.0 && mix.hum_ratio.std_dev > 0.0, "mix deviation");
    CHECK(near_rel(mix.dry_air_flow.std_dev, hypot(0.01, 0.01), 1e-6), "mix flow deviation");
    CHECK(rm_psychro_coil_loads_si_u(m, ti, wi, to, wo, tc, &coil) == 0, "coil ok");
    CHECK(rm_psychro_coil_loads_si(1.0, 30.0, 0.014, 12.0, 0.0085, 12.0, &cplain) == 0, "coil plain");
    CHECK(coil.total.value == cplain.total, "coil value");
    CHECK(coil.total.std_dev > 0.0 && coil.condensate_flow.std_dev > 0.0, "coil deviation");
}

static void invalid(void)
{
    rm_measured_out o = {-1.0, -1.0, -1};
    rm_psychro_coil_loads_u coil;
    rm_measured ok = {0.6, 0.01}, bad_sd = {35.0, -1.0}, t = {35.0, 0.5};
    rm_measured zero = {0.0, 0.0}, a = {30.0, 0.2}, b = {0.014, 0.0002};
    rm_measured c = {12.0, 0.2}, d = {0.0085, 0.0002}, e = {12.0, 0.5};
    int32_t code;
    CHECK(rm_psychro_heat_index_c_u(t, ok, 0.0, NULL) == 5, "NULL out is code 5");
    code = rm_psychro_heat_index_c_u(bad_sd, ok, 0.0, &o);
    CHECK(code == 6 + 256, "negative deviation of input 1 is 6 + 256");
    CHECK(o.value == -1.0 && o.note == -1, "nothing written on error");
    code = rm_psychro_heat_index_c_u(t, ok, -1.0, &o);
    CHECK(code != 0, "negative fit uncertainty is an error");
    code = rm_psychro_humidex_u(t, ok, 0.0, &o);
    CHECK(code == 0 || (code & 255) != 0, "humidex returns a defined code");
    code = rm_psychro_coil_loads_si_u(zero, a, b, c, d, e, &coil);
    CHECK(code != 0 && (code & 255) == 1, "zero flow is out_of_range");
    code = rm_psychro_coil_loads_si_u(zero, a, b, c, d, e, NULL);
    CHECK(code == 5, "NULL coil out is code 5");
}

int main(void)
{
    replay();
    plain_value();
    process();
    invalid();
    if (failures) { printf("%d failures\n", failures); return 1; }
    printf("capi comfort uncertainty: ok\n");
    return 0;
}
