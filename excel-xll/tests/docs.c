/* The document check. Included by harness.c, which defines check, union udf_fn and call_udf.
 * It prints four example lines through the exported UDFs and compares them with the text block
 * after the marker in docs/excel-xll.md. It also checks that the document names every Excel id. */
#define DOC_PATH "docs/excel-xll.md"
#define DOC_MAX 1000000
#define DOC_LINE_MAX 200
#define DOC_EXAMPLES 4
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_BLOCK "```text\n"

static char doc_text[DOC_MAX + 1];

/* One example line: the UDF, its Excel id, up to three inputs; "#NUM!" for an error result. */
static void doc_line(HMODULE xll, const char *proc, const char *id, int nargs, const double *v,
                     char out[DOC_LINE_MAX]) {
    union udf_fn const found = {.generic = GetProcAddress(xll, proc)};
    const XLOPER12 *got = call_udf(found, nargs, v);
    char args[DOC_LINE_MAX / 2] = "";
    size_t used = 0;
    for (int i = 0; i < nargs && used < sizeof args - 24; ++i) {
        int const n = snprintf(args + used, sizeof args - used, i == 0 ? "%g" : ", %g", v[i]);
        used += n > 0 ? (size_t)n : 0;
    }
    if (got->xltype == xltypeNum) {
        snprintf(out, DOC_LINE_MAX, "PSYCHRO.%s(%s) = %.12g", id, args, got->val.num);
    } else if (got->xltype == xltypeErr && got->val.err == xlerrNum) {
        snprintf(out, DOC_LINE_MAX, "PSYCHRO.%s(%s) = #NUM!", id, args);
    } else {
        snprintf(out, DOC_LINE_MAX, "PSYCHRO.%s(%s) = unexpected result type", id, args);
    }
}

static size_t doc_load(void) {
    FILE *file = fopen(DOC_PATH, "rb");
    size_t length = 0;
    check(file != NULL, "document opened (path relative to the gate folder)", DOC_PATH);
    if (file != NULL) {
        length = fread(doc_text, 1, DOC_MAX, file);
        check(ferror(file) == 0 && length < DOC_MAX, "document read", DOC_PATH);
        fclose(file);
    }
    doc_text[length] = '\0';
    return length;
}

/* Compare the example lines with the lines of the text block after the marker. */
static void doc_compare(const char lines[DOC_EXAMPLES][DOC_LINE_MAX]) {
    const char *at = strstr(doc_text, DOC_MARKER);
    check(at != NULL, "marker found", DOC_PATH);
    if (at == NULL) {
        return;
    }
    at = strstr(at, DOC_BLOCK);
    check(at != NULL, "text block after the marker", DOC_PATH);
    if (at == NULL) {
        return;
    }
    at += sizeof DOC_BLOCK - 1;
    for (size_t i = 0; i < DOC_EXAMPLES; ++i) {
        size_t const length = strcspn(at, "\n");
        int const same = strlen(lines[i]) == length && strncmp(lines[i], at, length) == 0;
        check(same, "example line equals the document line", DOC_PATH);
        if (!same) {
            printf("  document: %.*s\n  harness:  %s\n", (int)length, at, lines[i]);
        }
        at += at[length] == '\n' ? length + 1 : length;
    }
}

/* The document names each registered Excel id, in backticks, after PSYCHRO. */
#define DOC_ID(name, id, shape, args, help, h1, h2, h3) "`PSYCHRO." id "`\0"
static void doc_ids(void) {
    static const char ids[] = XLL_UDF_LIST(DOC_ID);
    for (const char *id = ids; id < ids + sizeof ids - 1; id += strlen(id) + 1) {
        check(strstr(doc_text, id) != NULL, "id named in the document", id);
    }
}

static void check_document(HMODULE xll) {
    static const double sat[1] = {77.0};
    static const double rel[3] = {25.0, 0.5, 101325.0};
    static const double bad[1] = {-1e30};
    char lines[DOC_EXAMPLES][DOC_LINE_MAX];
    doc_line(xll, "xll_sat_vap_pres_ip", "SAT_VAP_PRES", 1, sat, lines[0]);
    doc_line(xll, "xll_hum_ratio_from_rel_hum_si", "SI_HUM_RATIO_FROM_REL_HUM", 3, rel, lines[1]);
    doc_line(xll, "xll_dry_air_enthalpy_ip_f32", "IP32_DRY_AIR_ENTHALPY", 1, sat, lines[2]);
    doc_line(xll, "xll_sat_vap_pres_ip", "SAT_VAP_PRES", 1, bad, lines[3]);
    for (size_t i = 0; i < DOC_EXAMPLES; ++i) {
        puts(lines[i]);
    }
    if (doc_load() != 0) {
        doc_compare(lines);
        doc_ids();
    }
}
