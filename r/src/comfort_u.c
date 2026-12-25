/* The .Call gateway of the comfort and air process functions with a standard deviation.
 * Written by hand over capi/generated/ricemath_psychro_comfort_uncertain.h.
 * It returns the outputs (value, std_dev, note for each; a fog flag at the end for a mix),
 * or the error code of the C library as an integer. */
#include <R.h>
#include <Rinternals.h>
#include <string.h>

#include "ricemath_psychro_comfort_uncertain.h"

static void put(double *dst, const rm_measured_out *o)
{
    dst[0] = o->value;
    dst[1] = o->std_dev;
    dst[2] = (double)o->note;
}

SEXP rm_r_comfort_u(SEXP name, SEXP value, SEXP sd, SEXP fit)
{
    const char *nm;
    double res[16] = {0};
    int n_out = 0;
    int32_t code = -1;
    int k;
    SEXP ans;
    rm_measured in[6];
    rm_measured_out o;
    if (TYPEOF(name) != STRSXP || XLENGTH(name) != 1) {
        Rf_error("name must be one string");
    }
    nm = CHAR(STRING_ELT(name, 0));
    if (TYPEOF(value) != REALSXP || TYPEOF(sd) != REALSXP || XLENGTH(value) != XLENGTH(sd) ||
        XLENGTH(value) > 6 || TYPEOF(fit) != REALSXP || XLENGTH(fit) != 1) {
        Rf_error("value and sd must be numbers of the same length (at most 6), fit one number");
    }
    for (k = 0; k < XLENGTH(value); k++) {
        in[k].value = REAL(value)[k];
        in[k].std_dev = REAL(sd)[k];
    }
    if (!strcmp(nm, "mix_streams") && XLENGTH(value) == 7) {
        Rf_error("mix_streams takes six measured inputs; the pressure is the fit argument");
    }
#define COMFORT(fname)                                                                          \
    if (!strcmp(nm, #fname) && XLENGTH(value) == 2) {                                           \
        code = rm_psychro_##fname##_u(in[0], in[1], REAL(fit)[0], &o);                          \
        put(res, &o);                                                                           \
        n_out = 3;                                                                              \
    }
    COMFORT(heat_index_f)
    COMFORT(heat_index_c)
    COMFORT(wind_chill_f)
    COMFORT(wind_chill_c)
    COMFORT(humidex)
    COMFORT(humidex_from_rh)
    if (!strcmp(nm, "mix_streams") && XLENGTH(value) == 6) {
        rm_psychro_mix_result_u m;
        code = rm_psychro_mix_streams_si_u(in[0], in[1], in[2], in[3], in[4], in[5], REAL(fit)[0], &m);
        put(res, &m.dry_air_flow);
        put(res + 3, &m.t_dry_bulb);
        put(res + 6, &m.hum_ratio);
        put(res + 9, &m.enthalpy);
        put(res + 12, &m.rel_hum);
        res[15] = (double)m.fog;
        n_out = 16;
    } else if (!strcmp(nm, "coil_loads") && XLENGTH(value) == 6) {
        rm_psychro_coil_loads_u c;
        code = rm_psychro_coil_loads_si_u(in[0], in[1], in[2], in[3], in[4], in[5], &c);
        put(res, &c.condensate_flow);
        put(res + 3, &c.total);
        put(res + 6, &c.sensible);
        put(res + 9, &c.latent);
        put(res + 12, &c.sensible_heat_ratio);
        n_out = 15;
    }
    if (n_out == 0) {
        Rf_error("no such function with this number of inputs");
    }
    if (code != 0) {
        return Rf_ScalarInteger(code);
    }
    ans = PROTECT(Rf_allocVector(REALSXP, n_out));
    for (k = 0; k < n_out; k++) {
        REAL(ans)[k] = res[k];
    }
    UNPROTECT(1);
    return ans;
}
