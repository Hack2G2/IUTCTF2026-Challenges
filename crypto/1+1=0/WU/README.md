# 1 + 1 = 0

## Description

> Votre ami a récemment découvert le pouvoir du chiffrement. Cependant, vous lui précisez que tous les chiffrements ne se valent pas. Fort de votre avis, il vous met au défi de récupérer l'image (PNG) qu'il a chiffrée avec son nouveau chiffrement préféré...

## Writeup

On comprend assez rapidement, grâce au titre du challenge, que le fichier fourni est une image PNG chiffrée avec un XOR. On ne retrouve d'ailleurs pas la signature classique d'un PNG au début du fichier :
```bash
$ xxd image_chiffre.png | head
00000000: dd15 fab5 bf80 cd2b 5445 b4ff fbc2 9373  .......+TE.....s
...
```

### Comprendre l'attaque

D'après https://en.wikipedia.org/wiki/PNG#File_format, un fichier PNG commence toujours par ces 8 octets : `89 50 4E 47 0D 0A 1A 0A`.
On sait aussi que `a ^ b ^ b = a  (1)`.

On suppose que le fichier a été chiffré avec une clé XOR qui se répète. On aurait donc le chiffré `c = m ^ k`, avec `m` le fichier original et `k` la clé.

Si l'on possède `k`, on déchiffre facilement : `c ^ k = m ^ k ^ k = m` (propriété (1)). Il nous faut donc `k`.

#### Attaque par texte clair connu

En supposant que l'on est bien sur une image au format PNG, les 8 premiers octets du fichier original sont `m1 = 89 50 4E 47 0D 0A 1A 0A`. Soit `c1 = dd 15 fa b5 bf 80 cd 2b` les 8 premiers octets du fichier chiffré. On a alors : `m1 ^ c1 = m1 ^ m1 ^ k = k`.

### Exploitation

On obtient `key = b"TE\xb4\xf2\xb2\x8a\xd7!"`.

Pour vérifier que la clé fait bien 8 octets, on peut comparer avec le chunk IHDR (`00 00 00 0D 49 48 44 52`), qui doit être placé juste après la signature : le XOR avec la même clé donne `54 45 b4 ff fb c2 93 73`, soit exactement les octets 8 à 15 du dump.

Il ne reste plus qu'à déchiffrer le fichier avec cette clé :
```python
key = bytes.fromhex("5445b4f2b28ad721")

with open("res.bin.png", "rb") as f:
    data = f.read()

res = bytes(b ^ key[i % len(key)] for i, b in enumerate(data))

with open("image_clair.png", "wb") as f:
    f.write(res)
```

On ouvre l'image et le flag s'affiche sous nos yeux : `IUTCTF{X0R_15_Th3_G04T(non)}`