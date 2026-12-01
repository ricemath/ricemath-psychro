#include "ricemath_psychro.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

int main(void)
{
    double value = -1.0;
    float value32 = -1.0f;
    int32_t code;
    if (rm_psychro_t_kelvin_from_t_celsius_si(0.0, &value) != 0 ||
        value != 273.15) {
<<<<<<< HEAD
            return 1;
        }
    if (rm_psychro_t_rankine_from_t_fahrenheit_ip_f32(0.0f, &value32) != 0 ||
        value32 != 459.67f) {
            return 2;
        }
=======
        return 1;
    }
    if (rm_psychro_t_rankine_from_t_fahrenheit_ip_f32(0.0f, &value32) != 0 ||
        value32 != 459.67f) {
        return 2;
    }
>>>>>>> origin/dev-001
    printf("f64: %.17g; f32: %.9g\n", value, (double)value32);
    value = -1.0;
    code = rm_psychro_vap_pres_from_rel_hum_si(25.0, 2.0, &value);
    if (code != 1 + 256 * 2 || value != -1.0 ||
        rm_psychro_error_kind(code) != 1 ||
        strcmp(rm_psychro_error_kind_name(code), "out_of_range") != 0) {
<<<<<<< HEAD
            return 3;
        }
    if (rm_psychro_sat_vap_pres_si(25.0, NULL) != 5 ||
        strcmp(rm_psychro_error_kind_name(5), "null_pointer") != 0) {
            return 4;
        }
=======
        return 3;
    }
    if (rm_psychro_sat_vap_pres_si(25.0, NULL) != 5 ||
        strcmp(rm_psychro_error_kind_name(5), "null_pointer") != 0) {
        return 4;
    }
>>>>>>> origin/dev-001
    code = rm_psychro_vap_pres_from_rel_hum_si(NAN, 0.5, &value);
    if (code != 4 + 256 || value != -1.0) {
        return 5;
    }
    if (strcmp(rm_psychro_error_kind_name(0), "ok") != 0 ||
        rm_psychro_version()[0] == '\0') {
<<<<<<< HEAD
            return 6;
        }
=======
        return 6;
    }
>>>>>>> origin/dev-001
    return 0;
}
