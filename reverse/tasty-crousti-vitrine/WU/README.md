# Tasty Crousti'Caisse — WU (partie 2)

**Flag** : `IUTCTF{h4ut_h4ut_b4s_b4s_l3_d3x_c4ch3}`

APK fourni : `vitrine.apk` (Vitrine Crousti'Pain v1.3.0, appli Android TV / Leanback).

## Reconnaissance

L'appli fait défiler des diapos. Aucun bouton visible. Dans jadx :

- `MainActivity.onKeyDown` garde les 10 dernières touches et compare à `Gen.SEQ[i] xor (i*7+3)`. Si ça colle, elle lance `MaintActivity` (non exportée, on ne peut pas la lancer directement).
- `MaintActivity` : un champ « Code technicien ». `valider()` calcule une clé à partir de la même séquence, déchiffre `assets/module.bin` et charge le résultat avec `InMemoryDexClassLoader`, puis appelle `fr.croustipain.mod.Maint.check(code)`.

## Étape 1 : la séquence de touches (le Konami de la vitrine)

`Gen.SEQ = [16, 25, 5, 12, 10, 48, 56, 34, 44, 85]`, démasqué par `v ^ (i*7+3)` :

```
[19, 19, 20, 20, 21, 22, 21, 22, 23, 23]
```

Ce sont des `KEYCODE_DPAD_*` : haut, haut, bas, bas, gauche, droite, gauche, droite, centre, centre. Sur émulateur Android TV ou en ADB :

```
adb shell input keyevent 19 19 20 20 21 22 21 22 23 23
```

L'écran de maintenance s'ouvre. Mais le code technicien est inconnu : il faut lire le module.

## Étape 2 : le module DEX chiffré

`valider()` :

```kotlin
val seq = Gen.SEQ.indices.joinToString("-") { (Gen.SEQ[it] xor (it*7+3)).toString() }   // "19-19-20-20-21-22-21-22-23-23"
val k = SHA-256(seq).copyOf(16)
AES/CBC/PKCS5Padding, IV = module.bin[0:16]
```

La clé AES est donc dérivée de la séquence de touches. Déchiffrer `module.bin` hors de l'appli donne un `classes.dex` valide (en-tête `dex\n038`). On le passe à jadx : classe `fr.croustipain.mod.Maint`.

## Étape 3 : inverser `check()`

```java
private static final int[] EXP = {...};   // 9 valeurs
private static final byte[] ENC = {...};
check(code):
    longueur == 9
    pour chaque i : rotl8(code[i], i%7+1) ^ ((i*13+0x21)&0xFF) == EXP[i]
    retourne XOR(ENC, code répété)
```

Pas besoin de brute force : chaque caractère est inversé indépendamment, `code[i] = rotr8(EXP[i] ^ ((i*13+0x21)&0xFF), i%7+1)`.
Résultat : code technicien `Fourn33-7`.

Le flag est `ENC` XOR le code répété. On peut soit le calculer, soit saisir le code dans l'appli (« Coffre technicien : … »).

```
JADX=/chemin/jadx python3 solve/solve_2.py vitrine.apk
touches (KEYCODE_*): [19, 19, 20, 20, 21, 22, 21, 22, 23, 23]
code technicien: Fourn33-7
IUTCTF{h4ut_h4ut_b4s_b4s_l3_d3x_c4ch3}
```

Remarque : le flag n'existe en clair nulle part dans l'APK, ni dans le DEX principal ni dans le module chiffré ; c'est `Maint.check()` qui le reconstruit.
