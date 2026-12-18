# Genesis

> Voici une introduction aux smart contracts. Appelez la bonne fonction et le flag viendra à vous !
> Connectez-vous à l'instance, récupérez votre wallet sur `/info`, exploitez le contrat, puis demandez le flag sur `/flag`.

## Write-up

Dans un premier temps, il suffit de récupérer les informations du challenge en accédant à `/info`.

Exemple de réponse :

```json
{
    "rpc":"/rpc",
    "chain_id":31337,
    "contract":"0x38Dc04cB7b13E6f3Ad59EbDf7ba38F1531458b3F",
    "player_address":"0xDeeCE2F024742c7A6EAa704a8B546A788585FB19",
    "player_private_key":"20d484812020cc34efd70657dab9649f1bf60122ed042f008868a3550cafb796"
}
```

On examine ensuite le code source du contrat. L'objectif est de faire en sorte que `isSolved()` renvoie `true`.

On remarque que la fonction `unlock()` permet de définir à `true` le booléen utilisé par `isSolved()`. Il suffit donc simplement d'appeler cette fonction.

Voici un exemple d'utilisation de l'outil Foundry :

```bash
$ cast send 0x38Dc04cB7b13E6f3Ad59EbDf7ba38F1531458b3F "unlock()" --private-key="20d484812020cc34efd70657dab9649f1bf60122ed042f008868a3550cafb796" --rpc-url="http://127.0.0.1:8000/rpc"

blockHash            0xbd9bc24aae57deefddd3d1b90b6a7bf0c073d0fb680f2635bacef760cc76b636
blockNumber          2
contractAddress      
cumulativeGasUsed    43394
effectiveGasPrice    1875984309
from                 0xDeeCE2F024742c7A6EAa704a8B546A788585FB19
gasUsed              43394
logs                 []
logsBloom            0x00000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000
root                 
status               1 (success)
transactionHash      0x193982db8638bffa9676c3f4871d3b96db2e4c92fa0ec444768aaaa4a4430752
transactionIndex     0
type                 2
blobGasPrice         1
blobGasUsed          
to                   0x38Dc04cB7b13E6f3Ad59EbDf7ba38F1531458b3F
```

La transaction a bien été exécutée (statut `success`). On peut alors appeler `isSolved()` pour vérifier que le challenge est bien résolu :

```bash
$ cast call 0x38Dc04cB7b13E6f3Ad59EbDf7ba38F1531458b3F "isSolved()(bool)" --rpc-url="http://127.0.0.1:8000/rpc"
true
```

Le challenge est maintenant résolu ! Il ne reste plus qu'à récupérer le flag en accédant à `/flag`.