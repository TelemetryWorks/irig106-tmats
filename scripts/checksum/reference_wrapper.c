/* CI-only adapter, not a preparer or checksum implementation. Include the
 * unmodified pinned TU to reach its real preparation allocation context. */
#include <locale.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include "i106_decode_tmats.c"

static uint32_t number(void) {
    unsigned char b[4];
    if (fread(b, 1, 4, stdin) != 4) exit(40);
    return (uint32_t)b[0] | (uint32_t)b[1]<<8 | (uint32_t)b[2]<<16 | (uint32_t)b[3]<<24;
}
static char *bytes(uint32_t n) {
    if (n > 100000) exit(41);
    char *p = calloc((size_t)n + 1, 1);
    if (!p || fread(p, 1, n, stdin) != n) exit(42);
    return p;
}
static void hex(const char *p) {
    while (*p) printf("%02x", (unsigned char)*p++);
}
int main(int argc, char **argv) {
    if (argc != 4 || !setlocale(LC_ALL, "C")) return 43;
    int version = (int)strtol(argv[2], NULL, 10), flags = (int)strtol(argv[3], NULL, 10);
    SuTmatsInfo info = {0};
    m_psuTmatsInfo = &info;
    uint32_t count = number();
    if (argv[1][0] == 'r') {
        char *raw = bytes(count);
        TmatsBufferToLines(raw, count, &info);
    } else {
        if (count > 1000) return 44;
        info.pasuTmatsLines = calloc((size_t)count + 1, sizeof(SuTmatsLine));
        if (!info.pasuTmatsLines) return 45;
        info.ulTmatsLines = count;
        for (uint32_t i = 0; i < count; ++i) {
            info.pasuTmatsLines[i].szCodeName = bytes(number());
            info.pasuTmatsLines[i].szDataItem = bytes(number());
        }
    }
    if (getchar() != EOF) return 46;
    uint16_t opcode = 0; uint32_t signature = 0;
    EnI106Status status = enI106_Tmats_Signature(info.pasuTmatsLines, info.ulTmatsLines, version, flags, &opcode, &signature);
    if (status != I106_OK) {
        if (status != I106_INVALID_PARAMETER || version <= 1) return 47;
        printf("Refused\tUnavailable\t%d\n", status);
        return 0;
    }
    printf("Calculated\t%u\t%u\t%lu\t%d\n", opcode, signature, info.ulTmatsLines, status);
    for (unsigned long i = 0; i < info.ulTmatsLines; ++i) {
        uint16_t op = 0; uint32_t sig = 0;
        if (enI106_Tmats_Signature(info.pasuTmatsLines+i, 1, version, flags, &op, &sig) != I106_OK) return 48;
        hex(info.pasuTmatsLines[i].szCodeName); putchar('\t');
        hex(info.pasuTmatsLines[i].szDataItem); printf("\t%u\n", sig);
    }
    /* Original reference allocations intentionally die with this bounded
     * process. No library allocator/ownership guarantee is inferred. */
    return 0;
}
