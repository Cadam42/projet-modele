#include "somme.h"

uint32_t hc_somme(const uint8_t *data, size_t len) {
    uint32_t s = 0;
    for (size_t i = 0; i < len; ++i) {
        s += data[i];
    }
    return s;
}