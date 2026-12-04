/* Given fixture results, registered UDFs must return identical bits or mapped errors. */
#include <stdlib.h>
static unsigned replay_seen[54];
static size_t parse_values(char *text, double *values, size_t capacity, int hexadecimal) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t count = 0; char *context = NULL;
    for (char *token = strtok_s(text, ",", &context); token != NULL; token = strtok_s(NULL, ",", &context)) {
        if (count == capacity) { return capacity + 1; }
        char *end = NULL;
        if (hexadecimal != 0) { uint64_t raw = strtoull(token, &end, 16); memcpy(&values[count], &raw, sizeof(raw)); }
        else { values[count] = strtod(token, &end); }
        if (end == token || *end != '\0') { return capacity + 1; } ++count;
    } return count;
}
static int replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r"); if (file == NULL) { (void)printf("missing results file: %s\n", path); return 0; }
    char line[300000]; unsigned rows = 0, skipped = 0, differences = 0, total = 0, end_count = 0; int ended = 0;
    while (fgets(line, sizeof(line), file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { check(ended == 0); ended = 1; end_count = (unsigned)strtoul(line + 4, NULL, 10); continue; }
        char *fields[9]; char *context = NULL; size_t count = 0;
        for (char *field = strtok_s(line, "\t\r\n", &context); field != NULL && count < 9; field = strtok_s(NULL, "\t\r\n", &context)) { fields[count++] = field; }
        if (count != 9 || strcmp(fields[0], "R") != 0 || ended != 0) { ++differences; continue; } ++total;
        if (strcmp(fields[1], "f64") != 0) { continue; }
        char proc[128]; (void)snprintf(proc, sizeof(proc), "xll_%s", fields[2]); FARPROC address = GetProcAddress(dll, proc);
        if (address == NULL) { ++skipped; continue; }
        double ints[64], args[8192], expected[8257];
        size_t ni = parse_values(fields[4], ints, 64, 0), na = parse_values(fields[5], args, 8192, 1), ne = parse_values(fields[7], expected, 8257, 1);
        if (ni > 64 || na > 8192 || ne > 8257) { ++differences; continue; }
        XLOPER12 *actual = replay_call(address, fields[2], ints, ni, args, na);
        int32_t code = (int32_t)strtol(fields[6], NULL, 10); int equal = replay_equal(actual, code, expected, ne);
        if (equal == 0 && differences++ < 10) { (void)printf("difference %s %s\n", fields[2], fields[3]); } ++rows;
    }
    check(ferror(file) == 0); check(fclose(file) == 0);
    (void)printf("XLL replay: %u f64 rows, %u unregistered, %u differences\n", rows, skipped, differences);
    return ended != 0 && total == end_count && rows == 505 && skipped == 0 && differences == 0;
}
