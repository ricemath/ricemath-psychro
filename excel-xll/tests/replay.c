/* Replay of the fixture results file through the registered UDFs. Included by harness.c, which
 * defines check, bits, union udf_fn and call_udf. A line is:
 *   F64 <function> <ip|si> <input bits> <code> <output bits or -> <kind> <input>
 * F32 lines are for the f32 UDFs (part 4). The line END <n> closes the file. */
#define REPLAY_LINE_MAX 4096
#define REPLAY_FIELDS 8
#define REPLAY_VALUES 8
#define REPLAY_SHOWN 10

struct replay_row {
    const char *key; /* the C function without rm_psychro_, such as dry_air_density_ip */
    int nargs;
    int count;
};
#define REPLAY_ROW(name, id, shape, args, help, h1, h2, h3) {#name, NARGS_##shape, COUNT_##shape},
static const struct replay_row replay_rows[] = {XLL_UDF_LIST(REPLAY_ROW)};

struct replay_totals {
    unsigned lines, replayed, differences, unregistered, other_kind;
    int ended;
};

/* Split `line` at spaces into `fields`; returns the field count. */
static size_t split_fields(char *line, char *fields[REPLAY_FIELDS]) {
    size_t count = 0;
    char *cursor = line;
    while (*cursor != '\0' && count < REPLAY_FIELDS) {
        fields[count++] = cursor;
        while (*cursor != '\0' && *cursor != ' ' && *cursor != '\n' && *cursor != '\r') {
            ++cursor;
        }
        if (*cursor != '\0') {
            *cursor++ = '\0';
        }
    }
    return count;
}

/* Hex values separated by commas; a lone - is none. Returns the number of values, or -1. */
static int parse_bits(const char *text, uint64_t out[REPLAY_VALUES]) {
    int count = 0;
    if (strcmp(text, "-") == 0) {
        return 0;
    }
    while (*text != '\0' && count < REPLAY_VALUES) {
        char *end = NULL;
        out[count++] = strtoull(text, &end, 16);
        if (end == text || (*end != ',' && *end != '\0')) {
            return -1;
        }
        text = *end == ',' ? end + 1 : end;
    }
    return *text == '\0' ? count : -1;
}

static double from_bits(uint64_t pattern) {
    double value = 0.0;
    memcpy(&value, &pattern, sizeof value);
    return value;
}

/* The mapped error of a nonzero status code: kinds 1 to 4 are #NUM!, else #VALUE!. */
static int32_t mapped_error(const char *code) {
    long const kind = strtol(code, NULL, 10);
    return kind >= 1 && kind <= 4 ? xlerrNum : xlerrValue;
}

/* The calc_ fixture rows echo the known input in the struct; the C export has no such output.
 * Returns the index of that value in the row, or -1 for other functions. */
static int echoed_slot(const char *key) {
    if (strncmp(key, "calc_from_rel_hum_", 18) == 0) {
        return 3;
    }
    if (strncmp(key, "calc_from_t_dew_point_", 22) == 0) {
        return 2;
    }
    if (strncmp(key, "calc_from_t_wet_bulb_", 21) == 0) {
        return 1;
    }
    return -1;
}

/* Remove value `slot` of `out`; returns the new count. */
static int drop_slot(uint64_t out[REPLAY_VALUES], int count, int slot) {
    for (int i = slot; i + 1 < count; ++i) {
        out[i] = out[i + 1];
    }
    return count - 1;
}

/* 1 when the UDF result `got` is what the line says. */
static int replay_matches(const XLOPER12 *got, const char *code, const uint64_t *out, int count,
                          int expected) {
    if (strcmp(code, "0") != 0) {
        return got->xltype == xltypeErr && got->val.err == mapped_error(code);
    }
    if (count != expected) {
        return 0;
    }
    if (count > 1) {
        if (got->xltype != xltypeMulti || got->val.array.rows != 1 ||
            got->val.array.columns != count) {
            return 0;
        }
        got = got->val.array.lparray;
    }
    for (int i = 0; i < count; ++i) {
        if (got[i].xltype != xltypeNum || bits(got[i].val.num) != out[i]) {
            return 0;
        }
    }
    return 1;
}

/* Replay one F64 line; `fn` is the UDF of row `row`. Returns 1 when it differs. */
static int replay_line(union udf_fn fn, const struct replay_row *row, char *fields[REPLAY_FIELDS]) {
    uint64_t in[REPLAY_VALUES] = {0};
    uint64_t out[REPLAY_VALUES] = {0};
    int const in_count = parse_bits(fields[3], in);
    int out_count = parse_bits(fields[5], out);
    int const slot = echoed_slot(row->key);
    if (slot >= 0 && out_count == row->count + 1 && strcmp(fields[4], "0") == 0) {
        out_count = drop_slot(out, out_count, slot);
    }
    if (in_count != row->nargs || out_count < 0) {
        return 1;
    }
    double v[3] = {0.0, 0.0, 0.0};
    for (int i = 0; i < in_count; ++i) {
        v[i] = from_bits(in[i]);
    }
    return !replay_matches(call_udf(fn, row->nargs, v), fields[4], out, out_count, row->count);
}

static int find_row(const char *name, const char *variant) {
    char key[NAME_MAX_LEN];
    if (snprintf(key, sizeof key, "%s_%s", name, variant) >= (int)sizeof key) {
        return -1;
    }
    for (size_t i = 0; i < ARRAY_LEN(replay_rows); ++i) {
        if (strcmp(replay_rows[i].key, key) == 0) {
            return (int)i;
        }
    }
    return -1;
}

/* Count one line into the totals; replay it when its UDF is registered. */
static void replay_one(HMODULE xll, char *line, struct replay_totals *totals,
                       union udf_fn found[ARRAY_LEN(replay_rows)]) {
    char *fields[REPLAY_FIELDS] = {NULL};
    ++totals->lines;
    totals->ended = strncmp(line, "END ", 4) == 0;
    if (split_fields(line, fields) < REPLAY_FIELDS || strcmp(fields[0], "F64") != 0) {
        ++totals->other_kind;
        return;
    }
    int const index = find_row(fields[1], fields[2]);
    if (index < 0) {
        ++totals->unregistered;
        return;
    }
    size_t const at = (size_t)index;
    if (found[at].generic == NULL) {
        char procedure[NAME_MAX_LEN];
        (void)snprintf(procedure, sizeof procedure, "xll_%s", replay_rows[at].key);
        found[at].generic = GetProcAddress(xll, procedure);
    }
    ++checks;
    ++totals->replayed;
    if (found[at].generic == NULL || replay_line(found[at], &replay_rows[at], fields)) {
        ++failures;
        ++totals->differences;
        if (totals->differences <= REPLAY_SHOWN) {
            printf("FAIL: replay line %u: %s differs from the results file\n", totals->lines,
                   replay_rows[at].key);
        }
    }
}

/* Replay the results file. A missing file is a failure. */
static void replay_results(HMODULE xll, const char *path) {
    FILE *file = fopen(path, "r");
    static char line[REPLAY_LINE_MAX];
    static union udf_fn found[ARRAY_LEN(replay_rows)];
    struct replay_totals totals = {0, 0, 0, 0, 0, 0};
    check(file != NULL, "cannot open the results file", path);
    if (file == NULL) {
        return;
    }
    while (fgets(line, sizeof line, file) != NULL) {
        replay_one(xll, line, &totals, found);
    }
    (void)fclose(file);
    check(totals.lines > 1 && totals.ended, "results file ends with END", path);
    printf("Replay: %u lines, %u replayed, %u differences, %u of functions not registered yet, "
           "%u other (F32, END)\n",
           totals.lines, totals.replayed, totals.differences, totals.unregistered,
           totals.other_kind);
}
