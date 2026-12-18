#include <stdio.h>
#include <string.h>

#include "data.h"

#define TAILLE (sizeof(enc))
#define TAILLE_CLE (sizeof(cle))

static int verifier(const char *saisie)
{
    if (strlen(saisie) != TAILLE)
        return 0;

    for (size_t i = 0; i < TAILLE; i++) {
        if ((unsigned char)(saisie[i] ^ cle[i % TAILLE_CLE]) != enc[i])
            return 0;
    }
    return 1;
}

int main(void)
{
    char saisie[128];

    puts("Four Crousti'Pain v2.1");
    printf("Code de deverrouillage : ");
    fflush(stdout);

    if (!fgets(saisie, sizeof(saisie), stdin))
        return 1;
    saisie[strcspn(saisie, "\n")] = 0;

    if (verifier(saisie))
        puts("Four deverrouille, les croissants sont sauves.");
    else
        puts("Code faux. Le four reste verrouille.");

    return 0;
}
