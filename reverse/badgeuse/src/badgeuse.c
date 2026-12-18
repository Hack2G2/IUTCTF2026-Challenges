#include <stdio.h>
#include <string.h>

#include "table.h"

#define TAILLE (sizeof(code) / sizeof(code[0]))

int verifier(const char *saisie)
{
    if (strlen(saisie) != TAILLE)
        return 0;

    for (size_t i = 0; i < TAILLE; i++) {
        if (saisie[i] + (int)i != code[i])
            return 0;
    }
    return 1;
}

int main(void)
{
    char saisie[128];

    puts("+------------------------------+");
    puts("|   Badgeuse salle serveur     |");
    puts("+------------------------------+");
    printf("Code d'acces : ");
    fflush(stdout);

    if (!fgets(saisie, sizeof(saisie), stdin))
        return 1;
    saisie[strcspn(saisie, "\n")] = 0;

    if (verifier(saisie))
        puts("Acces autorise. Tu peux valider avec ce code.");
    else
        puts("Acces refuse. L'incident sera signale a Kevin.");

    return 0;
}
