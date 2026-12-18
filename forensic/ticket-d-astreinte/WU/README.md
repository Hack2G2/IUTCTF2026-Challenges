# Ticket d’astreinte

## Reconnaissance

`http-access.log` suit le format texte d'un journal d'accès Apache,
avec des horodatages à la milliseconde. La ligne de requête entre
guillemets contient le chemin complet et sa query string. Les essais viennent de la même IP et ciblent `/api/recherche`. Après décodage du paramètre `q`, on lit par exemple
`1' AND IF(BINARY SUBSTRING((SELECT secret FROM vault LIMIT 1),4,1)='x',SLEEP(2),0)-- `.
Le test compare le quatrième caractère du secret à `x` en respectant la casse. Quand la condition
est vraie, `SLEEP(2)` retarde la réponse. La requête SQL est conservée dans
le chemin HTTP encodé en URL.

## Analyse

Toutes les requêtes de l'attaquant ont un statut HTTP 200. Le client envoie
ses requêtes en série. L'écart entre deux horodatages successifs de la même
IP donne donc une estimation du temps de réponse de la première requête.
Les essais rapides sont suivis d'une autre requête en moins de 300 ms.
Quand le candidat correspond, l'écart dépasse une seconde. La visite du
catalogue après le dernier essai permet de mesurer ce dernier intervalle.

## Résolution

On garde les essais qui dépassent une seconde, puis on regroupe les
candidats par position. Chaque position donne une lettre ou un signe. On les remet dans l'ordre en commençant par la position 1.

```text
$ python3 WU/solve.py dist/http-access.log
IUTCTF{l3_t3mps_tr4h1t_l3s_s3cr3ts}
```
