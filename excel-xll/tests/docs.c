/* The check of docs/excel-xll.md. Included by harness.c, which defines check, call_udf, seen and
 * union udf_fn. It prints the example lines through the exported UDFs and compares them with the
 * text block after the marker line of the document. It also checks that the document names every
 * registered Excel id. */
#define DOC_PATH "docs/excel-xll.md"
#define DOC_MARKER "<!-- expected output of the XLL harness example -->"
#define DOC_FENCE "```text\n"
#define DOC_MAX 400000
#define DOC_LINE_MAX 160
#define EXAMPLE_LINES 4

struct example {
    const char *procedure; /* the UDF export, such as xll_dry_air_enthalpy_ip */
    const char *label;     /* the Excel call shown in the document */
    int nargs;
    double v[3];
};
static const struct example examples[EXAMPLE_LINES] = {
    {"xll_dry_air_enthalpy_ip", "PSYCHRO.DRY_AIR_ENTHALPY(77)", 1, {77.0, 0.0, 0.0}},
    {"xll_dry_air_density_si", "PSYCHRO.SI_DRY_AIR_DENSITY(25, 101325)", 2, {25.0, 101325.0, 0.0}},
    {"xll_hum_ratio_from_rel_hum_ip_f32", "PSYCHRO.IP32_HUM_RATIO_FROM_REL_HUM(77, 0.5, 14.696)", 3,
     {77.0, 0.5, 14.696}},
    {"xll_dry_air_density_ip", "PSYCHRO.DRY_AIR_DENSITY(77, -1)", 2, {77.0, -1.0, 0.0}},
};

static char doc_text[DOC_MAX];

/* Print the example `index` as a line of text in `out`. */
static void example_line(HMODULE xll, size_t index, char out[DOC_LINE_MAX]) {
    union udf_fn const found = {.generic = GetProcAddress(xll, examples[index].procedure)};
    const XLOPER12 *const got = call_udf(found, examples[index].nargs, examples[index].v);
    if (got->xltype == xltypeNum) {
        (void)snprintf(out, DOC_LINE_MAX, "%s = %.12g", examples[index].label, got->val.num);
    } else if (got->xltype == xltypeErr && got->val.err == xlerrNum) {
        (void)snprintf(out, DOC_LINE_MAX, "%s = #NUM!", examples[index].label);
    } else {
        (void)snprintf(out, DOC_LINE_MAX, "%s = (unexpected result type)", examples[index].label);
    }
}

/* Compare the lines of the block at `block` with the example lines; print the first difference. */
static void compare_block(HMODULE xll, const char *block) {
    for (size_t i = 0; i < EXAMPLE_LINES; ++i) {
        char line[DOC_LINE_MAX];
        char shown[DOC_LINE_MAX];
        size_t const length = strcspn(block, "\n");
        size_t const kept = length < DOC_LINE_MAX ? length : DOC_LINE_MAX - 1;
        example_line(xll, i, line);
        memcpy(shown, block, kept);
        shown[kept] = '\0';
        if (strcmp(line, shown) != 0) {
            printf("DOC LINE %u differs:\n  document: %s\n  harness:  %s\n", (unsigned)(i + 1), shown,
                   line);
            check(0, "example line equals the document", DOC_PATH);
        } else {
            check(1, "example line equals the document", DOC_PATH);
        }
        block += block[length] == '\n' ? length + 1 : length;
    }
    check(strncmp(block, "```", 3) == 0, "the block ends after the example lines", DOC_PATH);
}

static void check_doc_ids(void) {
    for (size_t i = 0; i < seen_count; ++i) {
        check(strstr(doc_text, seen[i][2]) != NULL, "Excel id named in the document", seen[i][2]);
    }
}

static void check_document(HMODULE xll) {
    FILE *file = fopen(DOC_PATH, "r");
    check(file != NULL, "document opened", DOC_PATH);
    if (file == NULL) {
        return;
    }
    size_t const used = fread(doc_text, 1, DOC_MAX - 1, file);
    check(ferror(file) == 0 && feof(file) != 0, "document read to its end", DOC_PATH);
    (void)fclose(file);
    doc_text[used] = '\0';
    const char *const marker = strstr(doc_text, DOC_MARKER);
    check(marker != NULL, "marker line found", DOC_PATH);
    if (marker != NULL) {
        const char *const fence = strstr(marker, DOC_FENCE);
        check(fence != NULL, "text block after the marker", DOC_PATH);
        if (fence != NULL) {
            compare_block(xll, fence + (sizeof DOC_FENCE - 1));
        }
    }
    check_doc_ids();
    check(strstr(doc_text, "TODO") == NULL, "no TODO in the document", DOC_PATH);
}
