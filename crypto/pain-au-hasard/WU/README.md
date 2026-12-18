# Pain au hasard

> Le stagiaire de Crousti'Pain trouvait AES "trop lourd pour la caisse". Il a donc fait son propre chiffrement avec un générateur aléatoire maison.
>
> Il vous donne son code et le résultat, il dit que c'est impossible à casser sans la clé.

## Le chiffrement

`chall.py` utilise un LCG (générateur congruentiel linéaire) :

```
etat(n+1) = A * etat(n) + c  mod M
```

- `M = 4294967291` et `A = 1103515245` sont connus (dans le code)
- l'état initial et `c` sont tirés au hasard, c'est la "clé"

Le message est découpé en blocs de 4 octets, et chaque bloc est XORé avec la sortie suivante du générateur.

## La faille

Un LCG n'est pas fait pour la crypto : si on connaît deux sorties qui se suivent, on retrouve tout.

Et ici on connaît le début du message, puisque le flag commence par `IUTCTF{` :

- bloc 1 : `IUTC` en entier, donc `s1 = c1 XOR "IUTC"`
- bloc 2 : `TF{` plus un caractère inconnu, donc on a 3 octets sur 4 de `s2`

Il ne manque que le dernier octet de `s2`, soit 256 possibilités. Pour chacune :

```
c = s2 - A * s1  mod M
```

On regénère toute la suite à partir de `s1` et `c`, on déchiffre, et on garde le résultat qui est lisible et finit par `}`.

## Résolution

```python
s1 = blocs[0] ^ int.from_bytes(b"IUTC", "big")
haut = (blocs[1] >> 8) ^ int.from_bytes(b"TF{", "big")

for bas in range(256):
    s2 = (haut << 8) | bas
    c = (s2 - A * s1) % M
    # on déchiffre avec (s1, c) et on vérifie que c'est lisible
```

Script complet dans `solve.py` :

```
$ python3 solve.py output.txt
IUTCTF{l3_h4s4rd_c_3st_p4s_d3_l4_cu1s1n3_m41s0n}
```

## Flag

`IUTCTF{l3_h4s4rd_c_3st_p4s_d3_l4_cu1s1n3_m41s0n}`
