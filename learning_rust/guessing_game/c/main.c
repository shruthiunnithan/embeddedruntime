#include <stdio.h>

int main(void) {
    printf("Guess the Number - Input Here:\n");

    char guess[99];

    if (fgets(guess, sizeof(guess), stdin) == NULL) {
        fprintf(stderr, "Failed to read line\n");
        return 1;
    }

    printf("You guessed: %s", guess);
    return 0;
}