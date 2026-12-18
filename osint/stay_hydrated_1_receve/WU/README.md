# Stay Hydrated 1 - « Recevé »

> Les serveurs de Crousti'Pain se sont réveillés chiffrés ce matin. Les attaquants n'ont laissé que cette note. Notre RSSI dit qu'elle est « intraçable ». Prouvez-lui le contraire.
>
> Pièce jointe : `demande_de_rancon.txt`

Première étape d'une chaîne de quatre. Elle mène de la demande de rançon au site de fuite du gang, qui sert aussi aux étapes 2 et 3.

## Résolution

### 1. Repérer la phrase unique

La note est bourrée de fautes. La signature est la ligne la plus distinctive :

```
restez hydratez, recevé nos bénédictions
- le crew H2O
```

Avec ses fautes, cette phrase n'existe nulle part ailleurs : c'est un identifiant.

### 2. La chercher sur GitHub

La recherche de code GitHub (connecté) sur `"recevé nos bénédictions"` trouve le README du dépôt [`stayhydrated-crew/chiffreur-totalement-legit`](https://github.com/stayhydrated-crew/chiffreur-totalement-legit), qui contient la même phrase avec les mêmes fautes.

### 3. Lire l'historique du dépôt

Le dépôt actuel ne contient qu'un « chiffreur » en ROT13. L'historique est plus bavard :

```console
$ git clone https://github.com/stayhydrated-crew/chiffreur-totalement-legit
$ cd chiffreur-totalement-legit
$ git log --oneline
86207c2 a faire
00215e9 maj readme
74bc964 ajout du déchiffrement
b4501d4 oups mdr
b61fe03 ajout config
c36d35d ajout du chiffreur (qualité militaire)
e77f793 premier commit
$ git log -p -- config.json
```

Le commit `ajout config` ajoute un `config.json`, et le commit `oups mdr` le supprime (et l'ajoute au `.gitignore`). Son contenu reste dans l'historique :

```json
{
  "crew": "stay hydrated",
  "url_panel": "https://vitrine-b81x-f5433d.frama.io",
  "rancon_btc": 2,
  "delai": "vendredi"
}
```

### 4. Le site de fuite

<https://vitrine-b81x-f5433d.frama.io> est le blog de fuite parodique du gang. Le flag est dans le pied de page de l'accueil :

```
© 2026 Stay Hydrated crew · IUTCTF{g1t_n_0ubl13_j4m41s} · buvez de l'eau
```

La page « L'équipe » (`equipe.html`) montre Kevin, le pigeon DAF du gang : c'est le point de départ de l'étape 2.

## Flag

`IUTCTF{g1t_n_0ubl13_j4m41s}`
