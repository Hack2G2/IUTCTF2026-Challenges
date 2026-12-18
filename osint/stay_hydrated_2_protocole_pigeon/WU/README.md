# Stay Hydrated 2 - Le protocole Pigeon

> Kevin a l'air important. Trouvez à qui il appartient, et ce que le club de son propriétaire préférerait oublier.

Deuxième étape. Point de départ : la photo de Kevin sur la page « L'équipe » du site de fuite (<https://vitrine-b81x-f5433d.frama.io/equipe.html>).

## Résolution

### 1. Lire la bague

Ouvrir `img/kevin.jpg` en pleine résolution et zoomer sur la patte de Kevin. La bague se lit `CCTM 24 08151`.

### 2. Trouver le club

Une recherche « CCTM colombophile » (ou « CCTM pigeon ») trouve le site du Club Colombophile des Trois Moulins : <https://cctm.xotak.fr>.

### 3. Identifier le propriétaire

La page « Registre des bagues » renvoie vers `docs/registre-2024.pdf`. Deux autres bagues commencent par `24 0815`, il faut donc lire tous les chiffres :

```
Bague      Sexe  Couleur  Propriétaire  Colombier
24 08150   M     Rouge    J. Fabre      n° 2
24 08151   F     Bleue    G. Pichon     n° 7
24 08158   F     Grise    L. Garnier    n° 6
```

Kevin appartient à **G. Pichon**, colombier n° 7. (Les métadonnées du PDF donnent l'auteur « Kevin approuve ce PDF ».)

### 4. Le bulletin disparu

La page « Actualités » liste les bulletins 12 à 15, mais le lien vers le bulletin n° 14 renvoie une 404 : <https://cctm.xotak.fr/bulletins/bulletin-14.html>.

### 5. La Wayback Machine

Passer l'URL dans la Wayback Machine. Le calendrier montre la capture du 20 novembre 2026 :

```
https://web.archive.org/web/20261120230500/https://cctm.xotak.fr/bulletins/bulletin-14.html
```

La copie archivée contient :

> Notre adhérent Gérard P. a reçu un message vocal étrange. Quelqu'un comprend les bips ? [Écouter le message (messagerie.wav)]

Le lien vers `messagerie.wav` est lui aussi archivé et lance l'étape 3. Le flag est dans le pied de page de la page archivée :

```
CCTM · Bulletin n° 14 · IUTCTF{k3v1n_l3_d4f_d0xx3}
```

## Flag

`IUTCTF{k3v1n_l3_d4f_d0xx3}`
