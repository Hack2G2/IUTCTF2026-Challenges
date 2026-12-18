# Synchro caisse → vitrine — WU (partie 3)

**Flag** : `IUTCTF{l4_c41ss3_p1l0t3_l3_c0ffr3_d3_l4_v1tr1n3}`

APK fournis : `caisse.apk` et `vitrine.apk`.

## Idée

La caisse sait fabriquer une playlist `playlist.vtr` pour la vitrine. Un des types de diapo, le type 7 (« COFFRE-FORT »), n'est proposé nulle part dans l'interface. Deux voies : statique (lire les clés) ou dynamique (faire fabriquer la playlist par la caisse).

## Format `playlist.vtr`

Dans `Vtr.kt` (caisse) et `Store.kt` (vitrine) :

```
"VTR1" | n (u8) | n × (type u8, longueur u16 BE, payload) | HMAC-SHA256(body)
```

- types 1, 2, 3 : promo, menu, horaires (texte clair) ;
- type 7 : payload = `assets/coffre.bin` de la caisse (12 octets d'IV + AES-GCM) ; la vitrine le déchiffre dans `Store.coffre()` avec `SHA-256(clé)`, `clé = S.x(Gen.CK, Gen.CK_MASK)`.

La clé HMAC (`Gen.MAC` xor `0x2A` = `vtr-sync-pigeon-2026`) est la même dans les deux appli : on ne peut pas fabriquer une playlist à la main sans elle.

## Voie statique

1. Dans jadx sur la vitrine : `Gen.CK = "5407515145521a410643450659521a5c52410659"`, `Gen.CK_MASK = 55`. XOR → `c0ffre-v1tr1ne-kev1n`.
2. Clé AES-GCM = `SHA-256("c0ffre-v1tr1ne-kev1n")`.
3. Extraire `assets/coffre.bin` de `caisse.apk`, IV = 12 premiers octets, déchiffrer.

```
python3 solve/solve_3.py caisse.apk vitrine.apk
IUTCTF{l4_c41ss3_p1l0t3_l3_c0ffr3_d3_l4_v1tr1n3}
```

## Voie dynamique (celle prévue par l'énoncé)

Le manifeste de la caisse déclare `ExportActivity` avec `exported="true"` (commentaire : « exportée pour l'automatisation par le fournisseur d'écran »), et son `onCreate` accepte l'extra `fr.croustipain.caisse.extra.TYPES` (liste d'entiers) sans autre vérification :

```
adb shell am start -n fr.croustipain.caisse/.ExportActivity \
    --eia fr.croustipain.caisse.extra.TYPES 7
```

La caisse écrit `/sdcard/Android/data/fr.croustipain.caisse/files/playlist.vtr` (116 octets, signé avec la bonne clé HMAC). On le copie dans le dossier de la vitrine :

```
adb pull /sdcard/Android/data/fr.croustipain.caisse/files/playlist.vtr
adb push playlist.vtr /sdcard/Android/data/fr.croustipain.vitrine/files/playlist.vtr
```

Puis, dans la vitrine (`adb shell am start -n fr.croustipain.vitrine/.MainActivity`) :

1. séquence de la partie 2 : `adb shell input keyevent 19 19 20 20 21 22 21 22 23 23` ;
2. dans l'écran de maintenance, « Actualiser la playlist » (message « 1 diapo(s) chargée(s) » : la signature est acceptée) ;
3. retour à l'écran principal (Back, deux fois si le clavier est ouvert) : une diapo verte COFFRE-FORT passe dans le défilement, au bout d'environ 12 s, et affiche le flag.

Testé sur l'émulateur `Television_1080p` (Android 16, image Android TV), les deux APK de release installés avec `adb install`. `adb push` vers `Android/data` fonctionne sans root.

## Résumé de la chaîne

`ExportActivity` exportée → playlist signée contenant le type 7 caché → la vitrine la déchiffre avec une clé stockée en dur (XOR) → flag.
