/* Given the guide, registered names and exported example results must agree. */
#ifndef XLL_TEST_SOURCE
/* Standalone build for lint: harness.c defines XLL_TEST_SOURCE and supplies these helpers itself. */
#include <stddef.h>
#include "xll_abi.h"
#include <windows.h>
#include <stdio.h>
#include <string.h>
static unsigned seen[54];
static const char *const names[] = {
#define UDF(fn, id, shape, help) "QINFO." #id,
#include "udf_list.h"
#undef UDF
};
static XLOPER12 cells(const double *values, size_t n, XLOPER12 *storage) {
    for (size_t i = 0; i < n; ++i) { storage[i].xltype = xltypeNum; storage[i].val.num = values[i]; }
    XLOPER12 array = {0}; array.xltype = xltypeMulti;
    array.val.array.lparray = storage; array.val.array.rows = 1; array.val.array.columns = (int)n; return array;
}
static XLOPER12 *invoke(HMODULE dll, const char *name, const double *b, XLOPER12 *q) { (void)dll; (void)name; (void)b; (void)q; return NULL; }
#endif
static int docs_line(FILE *file, char *line, size_t capacity) {
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0'; return 1;
}
static int docs_expect(FILE *file, const char *expected, unsigned number) {
    char actual[1024] = "<end of file>";
    int present = docs_line(file, actual, sizeof(actual));
    if (present != 0 && strcmp(actual, expected) == 0) { return 1; }
    (void)printf("XLL docs example line %u: expected [%s], document [%s]\n", number, expected, actual); return 0;
}
static int docs_result(char *line, size_t capacity, const char *label, const XLOPER12 *value) {
    if (value == NULL) { return 0; }
    int written = 0;
    if (value->xltype == xltypeNum) {
        written = snprintf(line, capacity, "%s = %.12g", label, value->val.num);
    } else if (value->xltype == xltypeErr && value->val.err == xlerrNum) {
        written = snprintf(line, capacity, "%s = #NUM!", label);
    } else if (value->xltype == xltypeMulti && value->val.array.rows == 1 && value->val.array.columns == 3) {
        const XLOPER12 *parts = value->val.array.lparray;
        if (parts == NULL || parts[0].xltype != xltypeNum || parts[1].xltype != xltypeNum || parts[2].xltype != xltypeNum) { return 0; }
        written = snprintf(line, capacity, "%s = [%.12g, %.12g, %.12g]", label, parts[0].val.num, parts[1].val.num, parts[2].val.num);
    } else { return 0; }
    return written > 0 && (size_t)written < capacity;
}
static int docs_examples(HMODULE dll, char lines[4][256]) {
    const double rho[] = {0.75, 0, 0.125, -0.25, 0.125, 0.25, 0.25, 0};
    const double weights[] = {0.25, 0.75};
    const double invalid[] = {-0.25, 0.75};
    XLOPER12 storage[8]; XLOPER12 q = cells(rho, 8, storage); const double b[] = {2};
    if (!docs_result(lines[0], 256, "QINFO.BLOCH_VECTOR(rho)", invoke(dll, "bloch_vector", b, &q))) { return 0; }
    if (!docs_result(lines[1], 256, "QINFO.PURITY(2, rho)", invoke(dll, "purity", b, &q))) { return 0; }
    q = cells(weights, 2, storage);
    if (!docs_result(lines[2], 256, "QINFO.SHANNON_ENTROPY(weights)", invoke(dll, "shannon_entropy", b, &q))) { return 0; }
    q = cells(invalid, 2, storage);
    return docs_result(lines[3], 256, "QINFO.SHANNON_ENTROPY(invalid)", invoke(dll, "shannon_entropy", b, &q));
}
static int docs_scan(FILE *file) {
    unsigned documented[sizeof(names)/sizeof(*names)] = {0};
    char line[2048]; int found = 0;
    while (docs_line(file, line, sizeof(line)) != 0) {
        for (size_t i = 0; i < sizeof(names)/sizeof(*names); ++i) {
            char entry[128]; (void)snprintf(entry, sizeof(entry), "| [%s](", names[i]);
            if (strncmp(line, entry, strlen(entry)) == 0) { ++documented[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            found = 1;
        }
    }
    for (size_t i = 0; i < sizeof(names)/sizeof(*names); ++i) {
        if (documented[i] != 1 || seen[i] != 1) {
            (void)printf("XLL docs: %s needs one registered function table row (found %u)\n", names[i], documented[i]); return 0;
        }
    }
    if (found == 0) { (void)puts("XLL docs: missing example marker"); return 0; }
    if (fseek(file, 0, SEEK_SET) != 0) { return 0; }
    while (docs_line(file, line, sizeof(line)) != 0) {
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) { return 1; }
    }
    return 0;
}
/* Given missing or changed guide output, fail with the first differing line. */
static int docs_check(HMODULE dll) {
    char lines[4][256];
    if (!docs_examples(dll, lines)) { (void)puts("XLL docs: unexpected UDF result"); return 0; }
    for (size_t i = 0; i < 4; ++i) { (void)puts(lines[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { (void)puts("XLL docs: missing docs/excel-xll.md"); return 0; }
    int valid = docs_scan(file);
    if (valid != 0) { valid = docs_expect(file, "```text", 0); }
    for (size_t i = 0; i < 4 && valid != 0; ++i) { valid = docs_expect(file, lines[i], (unsigned)i + 1); }
    if (valid != 0) { valid = docs_expect(file, "```", 5); }
    int read_error = ferror(file); int closed = fclose(file);
    return valid != 0 && read_error == 0 && closed == 0;
}
