#include "uncertain_table.h"
#include "shared_measured.h"
#include "replay_table.h"
#include <assert.h>
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static void check(int condition)
{
    if (!condition) { abort(); }
}

static void plain64(const struct rm_uncertain_entry *entry,
                    const double *input, const double *output)
{
    double result[7] = {0};
    const size_t count = sizeof(rm_replay_table) / sizeof(rm_replay_table[0]);
        for (size_t i = 0; i < count; ++i) {
            const struct rm_replay_entry *p = &rm_replay_table[i];
            if (strcmp(p->name, entry->name) == 0 && strcmp(p->unit, entry->unit) == 0 && p->f64 != NULL) {
                check(p->f64(input, result) == 0);
                check(memcmp(result, output, (size_t)entry->m * sizeof(double)) == 0);
            }
        }
}

static void plain32(const struct rm_uncertain_entry *entry,
                    const float *input, const float *output)
{
    float result[7] = {0};
    const size_t count = sizeof(rm_replay_table) / sizeof(rm_replay_table[0]);
        for (size_t i = 0; i < count; ++i) {
            const struct rm_replay_entry *p = &rm_replay_table[i];
            if (strcmp(p->name, entry->name) == 0 && strcmp(p->unit, entry->unit) == 0 && p->f32 != NULL) {
                check(p->f32(input, result) == 0);
                check(memcmp(result, output, (size_t)entry->m * sizeof(float)) == 0);
            }
        }
}

static void replay_row(const struct rm_uncertain_entry *entry, const char *field,
                       const double *value, const double *reference)
{
    double sd[3] = {0};
    double v[7] = {0};
    float vf[3] = {0};
    float sf[3] = {0};
    float ov[7] = {0};
    int32_t notes[7] = {0};
    rm_measured in[3] = {{0}};
    rm_measured_f32 in32[3] = {{0}};
    rm_measured_out out[7] = {{0}};
    rm_measured_out_f32 out32[7] = {{0}};
    int k = 0;
    double expected = 0;
    for (int i = 0; i < entry->n; ++i) {
        sd[i] = value[i] == 0 ? 1e-4 : 1e-4 * fabs(value[i]);
        in[i].value = value[i]; in[i].std_dev = sd[i];
        vf[i] = (float)value[i]; sf[i] = (float)sd[i];
        in32[i].value = vf[i]; in32[i].std_dev = sf[i];
        expected += (reference[i] * sd[i]) * (reference[i] * sd[i]);
    }
    expected = sqrt(expected);
    while (k < entry->m && strcmp(field, entry->outputs[k]) != 0) { ++k; }
    check(k < entry->m);
    if (entry->p != NULL) {
        double s[7] = {0};
        double g[21] = {0};
        check(entry->p(value, sd, NULL, v, s, notes, g) == 0);
        check(entry->u(in, out) == 0);
        plain64(entry, value, v);
        check(fabs(s[k] - expected) <= 1e-9 * fmax(expected, 1e-300));
        for (int i = 0; i < entry->n; ++i) {
            const double share = fabs(reference[i] * sd[i]) / fmax(expected, 1e-300);
            const double err = share >= 1e-6 ? fabs((g[k * entry->n + i] - reference[i]) / reference[i]) :
                fabs(g[k * entry->n + i] - reference[i]) * sd[i] / fmax(expected, 1e-300);
            check(err <= 1e-9);
        }
        for (int i = 0; i < entry->m; ++i) {
            check(memcmp((const void *)&out[i].value, (const void *)&v[i], sizeof(double)) == 0);
            check(out[i].std_dev == s[i] && out[i].note == notes[i]);
        }
    } else {
        float os[7] = {0};
        float og[21] = {0};
        check(entry->p32(vf, sf, NULL, ov, os, notes, og) == 0);
        check(entry->u32(in32, out32) == 0);
        plain32(entry, vf, ov);
        check(fabs((double)os[k] - expected) <= 1e-4 * fmax(expected, 1e-300));
        for (int i = 0; i < entry->n; ++i) {
            const double share = fabs(reference[i] * sd[i]) / fmax(expected, 1e-300);
            const double err = share >= 1e-6 ?
                fabs(((double)og[k * entry->n + i] - reference[i]) / reference[i]) :
                fabs((double)og[k * entry->n + i] - reference[i]) * sd[i] / fmax(expected, 1e-300);
            check(err <= 1e-4);
        }
        for (int i = 0; i < entry->m; ++i) {
            check(memcmp((const void *)&out32[i].value, (const void *)&ov[i], sizeof(float)) == 0);
            check(out32[i].std_dev == os[i] && out32[i].note == notes[i]);
        }
    }
}

static void parse_values(const char *cursor, double *value)
{
    for (int i = 0; i < 3 && cursor != NULL; ++i) {
        value[i] = strtod(cursor, NULL); cursor = strchr(cursor, ',');
        if (cursor != NULL) { ++cursor; }
    }
}

static void replay(void)
{
    FILE *file = fopen("tests/data/uncertain_reference.tsv", "r");
    char line[2048];
    size_t rows = 0;
    if (file == NULL) { abort(); }
    while (fgets(line, sizeof(line), file) != NULL) {
        char *unit;
        char *name;
        char *field;
        char *values;
        char *gradients;
        double value[3] = {0};
        double reference[3] = {0};
        if (line[0] == '#') { continue; }
        unit = line;
        name = strchr(unit, '\t'); check(name != NULL); *name++ = '\0';
        field = strchr(name, '\t'); check(field != NULL); *field++ = '\0';
        values = strchr(field, '\t'); check(values != NULL); *values++ = '\0';
        gradients = strchr(values, '\t'); check(gradients != NULL); *gradients++ = '\0';
        parse_values(values, value);
        parse_values(gradients, reference);
        for (size_t i = 0; i < sizeof(rm_uncertain_table) / sizeof(rm_uncertain_table[0]); ++i) {
            const struct rm_uncertain_entry *entry = &rm_uncertain_table[i];
            if (strcmp(unit, entry->unit) == 0 && strcmp(name, entry->name) == 0) {
                replay_row(entry, field, value, reference); ++rows;
            }
        }
    }
    check(fclose(file) == 0);
    check(rows > 600);
}

static void pointer_contracts32(void)
{
    const float value[2] = {25, 0.5F};
    const float sd[2] = {0.2F, 0.02F};
    float ov = 123;
    float os = 456;
    int32_t note = 789;
    const rm_measured_f32 t = {25, 0.2F};
    const rm_measured_f32 bad = {0.5F, -1};
    rm_measured_out_f32 out = {123, 456, 789};
    for (int i = 0; i < 5; ++i) {
        check(rm_psychro_vap_pres_from_rel_hum_si_f32_propagate(
            i == 0 ? NULL : value, i == 1 ? NULL : sd, NULL,
            i == 2 ? NULL : &ov, i == 3 ? NULL : &os, i == 4 ? NULL : &note, NULL) == 5);
        check(ov == 123 && os == 456 && note == 789);
    }
    check(rm_psychro_vap_pres_from_rel_hum_si_f32_u(t, bad, &out) == 518);
    check(out.value == 123 && out.std_dev == 456 && out.note == 789);
    check(rm_psychro_vap_pres_from_rel_hum_si_f32_propagate(value, sd, NULL, &ov, &os, &note, NULL) == 0);
}

static void pointer_contracts(void)
{
    double value[3] = {25, 0.5, 101325};
    double sd[3] = {0.2, 0.02, 0};
    double ov[7] = {123};
    double os[7] = {456};
    double grad[21] = {789};
    int32_t note[7] = {321};
    const double invalid[4] = {1, 2, 2, 1};
    for (int i = 0; i < 5; ++i) {
        check(rm_psychro_vap_pres_from_rel_hum_si_propagate(
            i == 0 ? NULL : value, i == 1 ? NULL : sd, NULL,
            i == 2 ? NULL : ov, i == 3 ? NULL : os, i == 4 ? NULL : note, grad) == 5);
        check(ov[0] == 123 && os[0] == 456 && note[0] == 321 && grad[0] == 789);
    }
    check(rm_psychro_vap_pres_from_rel_hum_si_propagate(value, sd, invalid, ov, os, note, grad) == 7);
    check(ov[0] == 123 && os[0] == 456 && note[0] == 321 && grad[0] == 789);
    sd[1] = NAN;
    check(rm_psychro_vap_pres_from_rel_hum_si_propagate(value, sd, NULL, ov, os, note, grad) == 518);
    check(ov[0] == 123 && os[0] == 456 && note[0] == 321 && grad[0] == 789);
    value[0] = 2; value[1] = 0.05; sd[0] = 0.1; sd[1] = 0.1;
    check(rm_psychro_hum_ratio_from_t_wet_bulb_si_propagate(value, sd, NULL, ov, os, note, grad) == 8);
    check(ov[0] == 123 && os[0] == 456 && note[0] == 321 && grad[0] == 789);
    {
        const rm_measured corner = {1e-7, 2e-8};
        rm_measured_out out;
        check(rm_psychro_specific_hum_from_hum_ratio_si_u(corner, &out) == 0);
        check((out.note & 255) == 1 && out.std_dev > 0);
    }
}

static void contracts(void)
{
    rm_measured_out out = {123, 456, 789};
    rm_measured_out before = out;
    rm_measured_out fields[7];
    const rm_measured t = {25, 0.2};
    const rm_measured rh = {0.99, 0.02};
    const rm_measured p = {101325, 0};
    const rm_measured bad[] = {{0.5, -1}, {0.5, INFINITY}, {0.5, NAN}, {1.5, 0}};
    const double v[2] = {25, 0.5};
    const double sd[2] = {0.2, 0.02};
    const double corr[4] = {1, 0.5, 0.5, 1};
    double ov = 123;
    double os = 456;
    double grad[2]; int32_t note = 789;
    for (size_t i = 0; i < sizeof(bad) / sizeof(bad[0]); ++i) {
        const int32_t status = rm_psychro_vap_pres_from_rel_hum_si_u(t, bad[i], &out);
        check(status == (i == 3 ? 513 : 518));
        check(memcmp((const void *)&out, (const void *)&before, sizeof(out)) == 0);
    }
    check(strcmp(rm_psychro_error_kind_name(518), "bad_std_dev") == 0);
    check(rm_psychro_vap_pres_from_rel_hum_si_u(t, rh, NULL) == 5);
    check(rm_psychro_vap_pres_from_rel_hum_si_u(t, rh, &out) == 0 && out.note == 513);
    check(strstr(rm_psychro_note_text(out.note), "input 2") != NULL);
    {
        const rm_measured a = {2, 0.1};
        const rm_measured b = {0.05, 0.1};
        check(rm_psychro_hum_ratio_from_t_wet_bulb_si_u(a, b, p, &before) == 8);
        check(before.value == 123 && before.std_dev == 456 && before.note == 789);
    }
    {
        const rm_measured a = {2, 0.05};
        const rm_measured b = {0.69, 0.01};
        check(rm_psychro_calc_from_rel_hum_si_u(a, b, p, &fields[0], &fields[1], &fields[2], &fields[3], &fields[4], &fields[5], &fields[6]) == 0);
        check(fields[1].note == 2 && isnan(fields[1].value) && isnan(fields[1].std_dev));
        check(isfinite(fields[0].value) && fields[0].note != 2);
    }
    check(rm_psychro_vap_pres_from_rel_hum_si_propagate(v, sd, corr, &ov, &os, &note, grad) == 0);
    check(os > 0 && grad[0] > 0 && grad[1] > 0);
    check(fabs(os * os - (grad[0] * grad[0] * sd[0] * sd[0] +
          grad[1] * grad[1] * sd[1] * sd[1] + grad[0] * grad[1] * sd[0] * sd[1])) < 1e-8);
    {
        const double exact[2] = {0, 0};
        check(rm_psychro_vap_pres_from_rel_hum_si_propagate(v, exact, NULL, &ov, &os, &note, grad) == 0);
        check(os == 0 && grad[0] == 0 && grad[1] == 0);
    }
}

static void *thread_run(void *arg)
{
    (void)arg;
    for (int i = 0; i < 10; ++i) { contracts(); }
    return NULL;
}

int main(void)
{
    pthread_t threads[4];
    replay(); contracts(); pointer_contracts(); pointer_contracts32();
    for (int i = 0; i < 4; ++i) { check(pthread_create(&threads[i], NULL, thread_run, NULL) == 0); }
    for (int i = 0; i < 4; ++i) { check(pthread_join(threads[i], NULL) == 0); }
    puts("uncertain C ABI: reference replay, errors, warnings and four threads passed");
    return 0;
}
