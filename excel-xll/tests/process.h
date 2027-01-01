/* Given each process fixture used by tests/c/capi_comfort.c, replay its SI
 * result through the exported XLL. IP reuses those rows as input cases and
 * compares every column with the IP C export, whose coefficients differ from SI.
 * Expected SI values are read in place, never copied or regenerated here. */
#include "ricemath_psychro_comfort.h"

#define PROCESS_BODY_B3R1(name) return rm_psychro_##name(v[0], v[1], v[2], &out[0]);
#define PROCESS_BODY_B4R1(name) return rm_psychro_##name(v[0], v[1], v[2], v[3], &out[0]);
#define PROCESS_BODY_B4R4(name) \
    rm_psychro_process_state value = {0}; \
    int32_t const status = rm_psychro_##name(v[0], v[1], v[2], v[3], &value); \
    out[0] = value.t_dry_bulb; \
    out[1] = value.hum_ratio; \
    out[2] = value.enthalpy; \
    out[3] = value.rel_hum; \
    return status;
#define PROCESS_BODY_B5R1(name) return rm_psychro_##name(v[0], v[1], v[2], v[3], v[4], &out[0]);
#define PROCESS_BODY_B5R4(name) \
    rm_psychro_process_state value = {0}; \
    int32_t const status = rm_psychro_##name(v[0], v[1], v[2], v[3], v[4], &value); \
    out[0] = value.t_dry_bulb; \
    out[1] = value.hum_ratio; \
    out[2] = value.enthalpy; \
    out[3] = value.rel_hum; \
    return status;
#define PROCESS_BODY_B6R1(name) return rm_psychro_##name(v[0], v[1], v[2], v[3], v[4], v[5], &out[0]);
#define PROCESS_BODY_B6R4(name) \
    rm_psychro_process_state value = {0}; \
    int32_t const status = rm_psychro_##name(v[0], v[1], v[2], v[3], v[4], v[5], &value); \
    out[0] = value.t_dry_bulb; \
    out[1] = value.hum_ratio; \
    out[2] = value.enthalpy; \
    out[3] = value.rel_hum; \
    return status;
#define PROCESS_BODY_B6R5(name) \
    rm_psychro_coil_loads value = {0}; \
    int32_t const status = rm_psychro_##name(v[0], v[1], v[2], v[3], v[4], v[5], &value); \
    out[0] = value.condensate_flow; \
    out[1] = value.total; \
    out[2] = value.sensible; \
    out[3] = value.latent; \
    out[4] = value.sensible_heat_ratio; \
    return status;
#define PROCESS_BODY_B7R6(name) \
    rm_psychro_mix_result value = {0}; \
    int32_t const status = rm_psychro_##name(v[0], v[1], v[2], v[3], v[4], v[5], v[6], &value); \
    out[0] = value.dry_air_flow; \
    out[1] = value.t_dry_bulb; \
    out[2] = value.hum_ratio; \
    out[3] = value.enthalpy; \
    out[4] = value.rel_hum; \
    out[5] = (double)value.fog; \
    return status;
#define PROCESS_ADAPTER(name, id, shape, args, help, ...) \
    static int32_t process_c_##name(const double *v, double *out) { PROCESS_BODY_##shape(name) }
XLL_PROCESS_UDF_LIST(PROCESS_ADAPTER)
#undef PROCESS_ADAPTER

struct process_row {
    const char *name;
    const char *arguments;
    const char *outputs;
    int nargs, count;
    int32_t (*c_call)(const double *, double *);
};
static const struct process_row process_rows[] = {
    {"mix_streams_si", "m1,t1,w1,m2,t2,w2,pressure", "dry_air_flow,t_dry_bulb,hum_ratio,enthalpy,rel_hum,fog", NARGS_B7R6, COUNT_B7R6, process_c_mix_streams_si},
    {"mix_fraction_for_temperature_si", "t1,w1,t2,w2,t_target,pressure", "fraction", NARGS_B6R1, COUNT_B6R1, process_c_mix_fraction_for_temperature_si},
    {"mix_fraction_for_humidity_si", "w1,w2,w_target", "fraction", NARGS_B3R1, COUNT_B3R1, process_c_mix_fraction_for_humidity_si},
    {"sensible_heat_si", "m,t_in,t_out,w,pressure", "q", NARGS_B5R1, COUNT_B5R1, process_c_sensible_heat_si},
    {"coil_loads_si", "m,t_in,w_in,t_out,w_out,t_condensate", "condensate_flow,total,sensible,latent,sensible_heat_ratio", NARGS_B6R5, COUNT_B6R5, process_c_coil_loads_si},
    {"humidify_steam_si", "m,t_in,w_in,steam_flow,steam_enthalpy,pressure", "t_dry_bulb,hum_ratio,enthalpy,rel_hum", NARGS_B6R4, COUNT_B6R4, process_c_humidify_steam_si},
    {"humidify_adiabatic_si", "t_in,w_in,effectiveness,pressure", "t_dry_bulb,hum_ratio,enthalpy,rel_hum", NARGS_B4R4, COUNT_B4R4, process_c_humidify_adiabatic_si},
    {"coil_bypass_si", "t_in,w_in,t_apparatus_dew_point,bypass_factor,pressure", "t_dry_bulb,hum_ratio,enthalpy,rel_hum", NARGS_B5R4, COUNT_B5R4, process_c_coil_bypass_si},
    {"bypass_factor_of_si", "h_in,h_out,h_adp", "factor", NARGS_B3R1, COUNT_B3R1, process_c_bypass_factor_of_si},
    {"dry_air_mass_flow_si", "volume_flow,t,w,pressure", "mass_flow", NARGS_B4R1, COUNT_B4R1, process_c_dry_air_mass_flow_si},
    {"mix_streams_ip", "m1,t1,w1,m2,t2,w2,pressure", "dry_air_flow,t_dry_bulb,hum_ratio,enthalpy,rel_hum,fog", NARGS_B7R6, COUNT_B7R6, process_c_mix_streams_ip},
    {"mix_fraction_for_temperature_ip", "t1,w1,t2,w2,t_target,pressure", "fraction", NARGS_B6R1, COUNT_B6R1, process_c_mix_fraction_for_temperature_ip},
    {"mix_fraction_for_humidity_ip", "w1,w2,w_target", "fraction", NARGS_B3R1, COUNT_B3R1, process_c_mix_fraction_for_humidity_ip},
    {"sensible_heat_ip", "m,t_in,t_out,w,pressure", "q", NARGS_B5R1, COUNT_B5R1, process_c_sensible_heat_ip},
    {"coil_loads_ip", "m,t_in,w_in,t_out,w_out,t_condensate", "condensate_flow,total,sensible,latent,sensible_heat_ratio", NARGS_B6R5, COUNT_B6R5, process_c_coil_loads_ip},
    {"humidify_steam_ip", "m,t_in,w_in,steam_flow,steam_enthalpy,pressure", "t_dry_bulb,hum_ratio,enthalpy,rel_hum", NARGS_B6R4, COUNT_B6R4, process_c_humidify_steam_ip},
    {"humidify_adiabatic_ip", "t_in,w_in,effectiveness,pressure", "t_dry_bulb,hum_ratio,enthalpy,rel_hum", NARGS_B4R4, COUNT_B4R4, process_c_humidify_adiabatic_ip},
    {"coil_bypass_ip", "t_in,w_in,t_apparatus_dew_point,bypass_factor,pressure", "t_dry_bulb,hum_ratio,enthalpy,rel_hum", NARGS_B5R4, COUNT_B5R4, process_c_coil_bypass_ip},
    {"bypass_factor_of_ip", "h_in,h_out,h_adp", "factor", NARGS_B3R1, COUNT_B3R1, process_c_bypass_factor_of_ip},
    {"dry_air_mass_flow_ip", "volume_flow,t,w,pressure", "mass_flow", NARGS_B4R1, COUNT_B4R1, process_c_dry_air_mass_flow_ip},
};

/* Parse a comma-separated list of numeric keys in one fixture object. */
static int process_values(const char *object, const char *keys, double *values) {
    int count = 0;
    while (*keys != '\0') {
        char pattern[96];
        size_t const length = strcspn(keys, ",");
        (void)snprintf(pattern, sizeof pattern, "\"%.*s\": ", (int)length, keys);
        const char *at = strstr(object, pattern);
        const char *end = strchr(object, '}');
        if (at == NULL || end == NULL || at >= end) { return -1; }
        at += strlen(pattern);
        if (length == 3 && strncmp(keys, "fog", 3) == 0) {
            values[count] = strncmp(at, "true", 4) == 0 ? 1 : 0;
        } else {
            char *after = NULL;
            values[count] = strtod(at, &after);
            if (at == after) { return -1; }
        }
        ++count;
        keys += length + (keys[length] == ',' ? 1 : 0);
    }
    return count;
}

static void process_fixture_value(HMODULE xll, const struct process_row *row,
                                  const double *v, const double *expected) {
    const XLOPER12 *got = comfort_call(xll, row->name, v, row->nargs);
    if (row->count > 1) {
        int const is_row = got->xltype == xltypeMulti && got->val.array.rows == 1 &&
                           got->val.array.columns == row->count;
        check(is_row, "process fixture is one row", row->name);
        if (!is_row) { return; }
        got = got->val.array.lparray;
    }
    for (int i = 0; i < row->count; ++i) {
        /* Same scaled tolerance as tests/c/capi_comfort.c. */
        double const scale = fmax(fmax(fabs(got[i].val.num), fabs(expected[i])), 1.0);
        check(got[i].xltype == xltypeNum && fabs(got[i].val.num - expected[i]) <= 1e-9 * scale,
              "process oracle fixture column", row->name);
    }
}

/* Adapt fixture inputs for IP testing. This is input selection, not a claim
 * that SI and IP property coefficients are exact unit conversions. Mass and
 * volume flow numbers stay unchanged. Large enthalpy inputs are scaled to
 * exercise the IP domain; the independent IP C call supplies expected results. */
static void process_ip_inputs(const char *keys, double *v) {
    for (size_t i = 0; *keys != '\0'; ++i) {
        size_t const length = strcspn(keys, ",");
        if (keys[0] == 't') { v[i] = v[i] * 1.8 + 32.0; }
        if (strncmp(keys, "pressure", length) == 0) { v[i] = v[i] / 101325.0 * 14.6960; }
        if (keys[0] == 'h' || strncmp(keys, "steam_enthalpy", length) == 0) { v[i] *= 0.001; }
        keys += length + (keys[length] == ',' ? 1 : 0);
    }
}

/* Check C parity, then perturb each input to verify existing Excel error mapping. */
static void process_c_parity(HMODULE xll, const struct process_row *row, double *v) {
    double expected[7] = {0};
    int32_t const status = row->c_call(v, expected);
    check(status == 0, "C accepts process fixture inputs", row->name);
    check_result(comfort_call(xll, row->name, v, row->nargs), status,
                 expected, (size_t)row->count, row->name);
    for (int i = 0; i < row->nargs; ++i) {
        double const saved = v[i];
        v[i] = NAN;
        int32_t const invalid = row->c_call(v, expected);
        check(invalid != 0, "C rejects nonfinite process input", row->name);
        check_result(comfort_call(xll, row->name, v, row->nargs), invalid,
                     expected, (size_t)row->count, row->name);
        v[i] = saved;
    }
}

static void process_fixture_line(HMODULE xll, const char *line, unsigned *counts) {
    const char *inputs = strstr(line, "\"inputs\"");
    const char *expected = strstr(line, "\"expected\"");
    if (inputs == NULL || expected == NULL) { return; }
    int matched = 0;
    for (size_t i = 0; i < ARRAY_LEN(process_rows); ++i) {
        const struct process_row *row = &process_rows[i];
        size_t const length = strlen(row->name) - 3;
        char pattern[96];
        (void)snprintf(pattern, sizeof pattern, "\"function\": \"%.*s\"", (int)length, row->name);
        if (strstr(line, pattern) == NULL) { continue; }
        matched = 1;
        double v[7] = {0};
        double want[7] = {0};
        int const parsed = process_values(inputs, row->arguments, v) == row->nargs &&
                           process_values(expected, row->outputs, want) == row->count;
        check(parsed, "process fixture fields parsed", row->name);
        if (!parsed) { continue; }
        ++counts[i];
        if (unit_si(row->name)) {
            process_fixture_value(xll, row, v, want);
        } else {
            process_ip_inputs(row->arguments, v);
        }
        process_c_parity(xll, row, v);
    }
    check(matched, "known process fixture function", "process");
}

#define PROCESS_REGISTER(name, id, shape, args, help, ...) \
    check_registered("xll_" #name, "PSYCHRO." id, TYPE_##shape);
static size_t check_process(HMODULE xll) {
    XLL_PROCESS_UDF_LIST(PROCESS_REGISTER)
    unsigned counts[ARRAY_LEN(process_rows)] = {0};
    FILE *file = fopen("tests/fixtures/process/si_process.jsonl", "r");
    check(file != NULL, "process fixture opened", "process");
    if (file == NULL) { return ARRAY_LEN(process_rows); }
    char line[4096];
    while (fgets(line, sizeof line, file) != NULL) { process_fixture_line(xll, line, counts); }
    check(ferror(file) == 0, "process fixture read", "process");
    (void)fclose(file);
    unsigned total = 0;
    for (size_t i = 0; i < ARRAY_LEN(process_rows); ++i) {
        check(counts[i] > 0, "fixture rows for each process function", process_rows[i].name);
        total += counts[i];
    }
    check(total == 136, "all 68 fixture rows in both unit systems", "process");
    printf("Process replay: %u functions, %u fixture cases checked\n",
           (unsigned)ARRAY_LEN(process_rows), total);
    return ARRAY_LEN(process_rows);
}
#undef PROCESS_REGISTER
