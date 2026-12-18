# Stay Hydrated 4 - Reflet dans le reflet

> Vendredi, 15h, au même endroit. Quelle station de métro ?
>
> Format : `IUTCTF{nom_de_station}`, en minuscules, avec des tirets bas à la place des espaces et des tirets, sans accents.
>
> Ne contactez pas le lieu et ne vous y rendez pas.

Dernière étape. Point de départ : `rdv.jpg`, extrait de `kevin.7z` à l'étape 3, avec `note.txt` : « Vendredi 15h, au même endroit. Kevin vient. Ramène le cash. »

## Résolution

### 1. Regarder dans les lunettes

La photo montre des lunettes de soleil et un expresso sur une table de terrasse. Les métadonnées EXIF sont vides : la seule information est ce que reflètent les verres.

Recadrer les verres et augmenter le contraste. Le reflet montre une entrée de métro :

- le logo de la STM (flèche blanche vers le bas dans un cercle, sur fond bleu) : c'est le **métro de Montréal** ;
- au-dessus des portes, des pastilles de couleur : **orange**, **verte** et **jaune**. Ce sont les lignes desservies par la station.

### 2. Croiser avec le plan du réseau

Sur le plan du métro de Montréal :

| Ligne | Couleur | Correspondances |
| --- | --- | --- |
| 1 | Verte | Lionel-Groulx (orange), Berri-UQAM (orange, jaune) |
| 2 | Orange | Lionel-Groulx (verte), Snowdon (bleue), Jean-Talon (bleue), Berri-UQAM (verte, jaune) |
| 4 | Jaune | Berri-UQAM uniquement |

La ligne jaune n'a qu'une correspondance, Berri-UQAM, où passent aussi l'orange et la verte. C'est la seule station desservie par les trois lignes. La pastille verte apparaît deux fois dans le reflet, ce qui ne change pas la réponse.

### 3. Formater le flag

`Berri-UQAM` → minuscules, tiret remplacé par un tiret bas.

## Flag

`IUTCTF{berri_uqam}`
