# Four verrouillé

> Kevin a mis un code sur le four de Crousti'Pain "pour éviter que les stagiaires fassent n'importe quoi". Évidemment il a oublié le code, et la fournée de 6h arrive.
>
> Il ne reste que le binaire du four. Retrouvez le code avant que les croissants refroidissent.

## Premier tour

```
$ file four
four: ELF 64-bit LSB pie executable, x86-64, ... stripped
$ ./four
Four Crousti'Pain v2.1
Code de deverrouillage : test
Code faux. Le four reste verrouille.
```

`strings` ne donne rien d'intéressant à part les messages. Et le binaire est strippé, donc pas de nom de fonction.

## Trouver main

Dans Ghidra, on part de `entry` : c'est lui qui appelle `__libc_start_main`, et le premier argument passé est l'adresse de `main`. On peut aussi chercher la chaîne "Code de deverrouillage" et remonter par les références.

Une fois dans `main`, on voit le `fgets`, le `strcspn` pour enlever le retour à la ligne, puis un appel à une fonction qui décide si le code est bon ou pas.

## La vérification

Après avoir renommé un peu, la fonction ressemble à ça :

```c
int verifier(char *saisie)
{
  if (strlen(saisie) != 0x2d) return 0;
  for (ulong i = 0; i < 0x2d; i++) {
    if ((saisie[i] ^ DAT_cle[i % 6]) != DAT_enc[i]) return 0;
  }
  return 1;
}
```

Selon l'optimisation, le `i % 6` peut apparaître sous la forme d'une multiplication par une constante bizarre suivie de décalages. C'est juste le compilateur qui remplace la division, ça revient au même.

Donc :

- le code fait 45 caractères (0x2d)
- chaque caractère est XORé avec une clé de 6 octets qui se répète
- le résultat est comparé à un tableau `enc` de 45 octets

Les deux tableaux sont dans `.rodata`. On les récupère avec `Copy Special > Python List`.

## Résolution

Le XOR s'annule tout seul : `saisie = enc ^ cle`.

```python
print("".join(chr(b ^ cle[i % 6]) for i, b in enumerate(enc)))
```

Script complet dans `solve.py`.

```
$ ./four
Four Crousti'Pain v2.1
Code de deverrouillage : IUTCTF{x0r_3t_str1p_c_3st_p4s_d3_l4_s3cur1t3}
Four deverrouille, les croissants sont sauves.
```

## Flag

`IUTCTF{x0r_3t_str1p_c_3st_p4s_d3_l4_s3cur1t3}`
