# Pixel Overflow

> Votre ami insiste pour que vous installiez Linux. Voyant votre réticence, il vous envoie une image assez explicite. Cependant, il semble manquer un bout de cette image...

## Write-up

On se retrouve face à une image dont la partie basse est visiblement tronquée.

### Format d'un PNG

La description du format d'un fichier PNG se trouve ici : https://en.wikipedia.org/wiki/PNG#File_format

Un PNG commence par :
- 8 octets de signature (magic bytes) : `89 50 4E 47 0D 0A 1A 0A`
- puis le premier chunk, `IHDR`, composé de :
  - 4 octets pour la longueur des données (`00 00 00 0D`, soit 13)
  - 4 octets pour le type (`49 48 44 52`, soit « IHDR »)
  - 4 octets pour la largeur
  - 4 octets pour la hauteur
  - 5 octets pour les autres paramètres (profondeur, type de couleur, compression, filtre, entrelacement)
  - 4 octets de CRC

La hauteur déclarée dans l'en-tête étant plus petite que la hauteur réelle des données, le décodeur s'arrête trop tôt et l'image apparaît tronquée. Il suffit donc d'augmenter cette valeur : la hauteur se situe à l'offset `0x14`.

### Augmentation de la hauteur

Une recherche sur Internet permet de retrouver rapidement l'image d'origine. Elle fait 303 pixels de haut, soit `00 00 01 2F` en hexadécimal.

On modifie alors cette valeur. Attention : il faut aussi recalculer le CRC de l'en-tête, car il est calculé à partir du type et des données du chunk. Ce CRC correspond aux 4 octets situés juste après les données d'`IHDR` (offset `0x1D`). On le recalcule avec le code suivant :

```python
import zlib

# Type (IHDR) + données (largeur, hauteur modifiée, ...)
ihdr_data = bytes.fromhex('49484452000001DA0000012F0806000000')
crc = zlib.crc32(ihdr_data) & 0xffffffff
print(f'{crc:08X}')
```

Les données d'`IHDR` faisant 13 octets, on remplace les 4 octets qui les suivent par le CRC obtenu.

Voici les deux modifications effectuées avec hexed.it :  
![bonne hauteur](./bonne_hauteur.png)

On ouvre l'image et on découvre notre flag !  
![tux flag](./tux_flag.png)