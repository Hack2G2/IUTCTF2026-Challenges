# Badgeuse

> Kevin a codé lui-même la badgeuse de la salle serveur. Il est sûr que personne ne trouvera le code, il l'a "bien caché dans le programme".
>
> Prouvez-lui le contraire.

## Premier tour

```
$ file badgeuse
badgeuse: ELF 64-bit LSB pie executable, x86-64, ... not stripped
$ ./badgeuse
Code d'acces : test
Acces refuse. L'incident sera signale a Kevin.
```

Le réflexe `strings badgeuse | grep IUTCTF` ne donne rien, le flag n'est pas stocké en clair.

## Ghidra

Le binaire n'est pas strippé, on trouve directement `main` et `verifier`. Une fois les variables renommées, `verifier` ressemble à ça :

```c
int verifier(char *saisie)
{
  if (strlen(saisie) != 0x28) return 0;
  for (ulong i = 0; i < 0x28; i++) {
    if ((int)saisie[i] + (int)i != code[i]) return 0;
  }
  return 1;
}
```

Donc :

- le code fait 40 caractères (0x28)
- chaque caractère est comparé à `code[i] - i`

`code` est un tableau de 40 entiers dans `.rodata`. Dans Ghidra on peut le récupérer en le sélectionnant puis `Copy Special > Python List` (en le typant d'abord en `int[40]`).

## Résolution

Il suffit d'enlever l'index à chaque valeur :

```python
code = [73, 86, 86, 70, 88, 75, 129, ...]
print("".join(chr(v - i) for i, v in enumerate(code)))
```

Script complet dans `solve.py`.

```
$ ./badgeuse
Code d'acces : IUTCTF{gh1dr4_c_3st_qu4nd_m3m3_pr4t1qu3}
Acces autorise. Tu peux valider avec ce code.
```

## Flag

`IUTCTF{gh1dr4_c_3st_qu4nd_m3m3_pr4t1qu3}`
