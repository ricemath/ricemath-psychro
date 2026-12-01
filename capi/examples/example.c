/* Example of docs/c-api.md: moist air at 25 degC, 50 % relative humidity and
 * 101325 Pa (SI, f64 and f32), the same state in IP units, then one error. */
#include "ricemath_psychro.h"
#include <stdio.h>

int main(void)
{
    double w;
    double t_wb;
    double t_dp;
    double p_w;
    double h;
    double v;
    double mu;
    double t_wb_ip;
    float w32;
    int32_t code;

    code = rm_psychro_calc_from_rel_hum_si(25.0, 0.5, 101325.0,
                                           &w, &t_wb, &t_dp, &p_w, &h, &v, &mu);
    if (code != 0) {
        return 1;
    }
    printf("humidity ratio %.6f kg/kg, wet bulb %.3f degC, dew point %.3f degC\n", w, t_wb, t_dp);
    printf("enthalpy %.1f J/kg, volume %.4f m3/kg\n", h, v);

    if (rm_psychro_hum_ratio_from_rel_hum_si_f32(25.0f, 0.5f, 101325.0f, &w32) != 0) {
<<<<<<< HEAD
        return 1;
=======

        return 1;

>>>>>>> origin/dev-001
    }
    printf("f32 humidity ratio %.6f kg/kg\n", (double)w32);

    if (rm_psychro_t_wet_bulb_from_rel_hum_ip(77.0, 0.5, 14.696, &t_wb_ip) != 0) {
<<<<<<< HEAD
        return 1;
=======

        return 1;

>>>>>>> origin/dev-001
    }
    printf("IP wet bulb %.3f degF\n", t_wb_ip);

    code = rm_psychro_vap_pres_from_rel_hum_si(25.0, 1.5, &p_w);
    printf("rel_hum 1.5: code %d, kind %s, input %d\n", (int)code,
           rm_psychro_error_kind_name(code), (code / 256 - 1));
    return 0;
}
