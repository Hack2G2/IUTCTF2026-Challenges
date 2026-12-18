# Stay Hydrated 3 — Levain acoustique

> Ce message vocal a l'air absurde. Il ne l'est pas.

Troisième étape. Point de départ : `messagerie.wav`, récupéré depuis la copie Wayback du bulletin n° 14 (étape 2).

## Résolution

### 1. Récupérer le fichier d'origine

Télécharger le WAV archivé avec le suffixe `id_`, qui renvoie les octets d'origine sans réécriture par la Wayback Machine :

```console
$ curl -sLo messagerie.wav 'https://web.archive.org/web/20261113144717id_/https://cctm.xotak.fr/media/messagerie.wav'
```

40 secondes : bruit de café, 11 coups de cloche, puis une série de bips de clavier téléphonique.

### 2. Le spectrogramme

Ouvrir le fichier dans Audacity (vue spectrogramme) ou Sonic Visualiser. Entre 33 et 39 s, un texte est dessiné dans la bande 15–19 kHz :

```
/drop/kevin.7z
```

Ce chemin n'est lié nulle part, mais il existe sur le site de fuite de l'étape 1 : <https://vitrine-b81x-f5433d.frama.io/drop/kevin.7z>.

### 3. Les bips DTMF

Les bips (29–32 s) sont des tonalités DTMF. Les décoder avec `multimon-ng` après conversion en raw, ou avec n'importe quel décodeur DTMF en ligne :

```console
$ ffmpeg -loglevel error -i messagerie.wav -f s16le -ac 1 -ar 22050 - \
    | multimon-ng -q -t raw -a DTMF - | sed 's/DTMF: //' | tr -d '\n'
70857290140230
```

### 4. Ouvrir l'archive

L'archive est en 7-Zip AES-256 avec en-têtes chiffrés : sans le mot de passe, même la liste des fichiers est illisible.

```console
$ curl -sLO https://vitrine-b81x-f5433d.frama.io/drop/kevin.7z
$ 7z x -p70857290140230 kevin.7z
$ cat note.txt flag3.txt
Vendredi 15h, au même endroit. Kevin vient. Ramène le cash.
IUTCTF{l3s_b1ps_3t41ent_l4_cl3}
```

L'archive contient aussi `rdv.jpg`, point de départ de l'étape 4.

## Fausse piste

Les 11 coups de cloche correspondent à la date de création écrite dans les métadonnées du WAV (`exiftool messagerie.wav` → `Date Created: 2026:11:13 11:00`). Ils ne mènent nulle part.

## Pourquoi le bruteforce ne marche pas

Le mot de passe est fait de 14 chiffres aléatoires, sans lien avec la bague (`24 08151`) ni avec le colombier. Un bruteforce GPU du hash 7z (`7z2john` + hashcat) sur $10^{14}$ candidats n'est pas faisable pendant l'événement.

## Flag

`IUTCTF{l3s_b1ps_3t41ent_l4_cl3}`
