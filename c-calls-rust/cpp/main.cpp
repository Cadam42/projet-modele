#include <cstdint>
#include <iostream>
#include <optional>
#include "api_c.h"

// Wraps the C interface: the rest of the C++ code sees neither pointer nor error code.
std::optional<std::int32_t> add(std::int32_t a, std::int32_t b) {
    std::int32_t sum = 0;
    if (rust_add(a, b, &sum) != Status_Ok)
        return std::nullopt;
    return sum;
}

void try_addition(std::int32_t a, std::int32_t b) {
    std::cout << a << " + " << b << " = ";
    if (const auto sum = add(a, b))
        std::cout << *sum << '\n';
    else
        std::cout << "error\n";
}

int main() {
    try_addition(5, 2);
    try_addition(5, INT32_MAX);
    std::cout << "Message from rust_hello: " << rust_hello() << '\n';
}
