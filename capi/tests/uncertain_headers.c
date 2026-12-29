#include "shared_measured.h"
#include "../generated/ricemath_psychro_uncertain.h"
#include <stddef.h>
/* Compile in both C99 and C++11: frozen offsets and sizes on supported targets. */
typedef char rm_layout[(sizeof(rm_measured) == 16 &&
                       offsetof(rm_measured, std_dev) == 8 &&
                       sizeof(rm_measured_out) == 24 &&
                       offsetof(rm_measured_out, std_dev) == 8 &&
                       offsetof(rm_measured_out, note) == 16 &&
                       sizeof(rm_measured_f32) == 8 &&
                       offsetof(rm_measured_f32, std_dev) == 4 &&
                       sizeof(rm_measured_out_f32) == 12 &&
                       offsetof(rm_measured_out_f32, std_dev) == 4 &&
                       offsetof(rm_measured_out_f32, note) == 8) ? 1 : -1];
