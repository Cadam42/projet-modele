#include <stdio.h>
#include "api_c.h"   

void try_addition(int a, int b) { 
    int32_t result;
    int32_t err = rust_add(a, b, &result);
    printf("-------\n");
    printf("try to add %d and %d\n", a, b);
    if (err != 0)
        printf("Error in addition\n");
    else 
        printf("Result of rust_add: %d\n", result);    
    printf("-------\n");
}

int main (void) {
    try_addition(5, 2);
    try_addition(5, 2147483647);
    const char* message = rust_hello();
    printf("Message from rust_hello: %s\n", message);
}