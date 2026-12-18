# Café minute

> Le distributeur de café du local CTF réclame un code pour lancer un espresso.
> Son programme de test tourne en local. Retrouvez le code qu'il attend.

## Premier tour

Depuis le dossier du challenge, on lance le JAR et on essaie un code au hasard.
Les sorties ci-dessous commencent après la bannière.

```text
$ printf '%s\n' test | java -jar dist/cafe-minute.jar
…
Code de service ?
Code refusé.
```

## Recaf

On ouvre `dist/cafe-minute.jar` dans Recaf, puis on sélectionne la classe
`CafeMinute` dans la vue décompilée. Dans `main`, la ligne lue sur l'entrée
standard est passée à `RecipeCheck.accepts`. On ouvre la classe `RecipeCheck`
pour suivre la vérification. La méthode répartit les caractères entre deux
chaînes nommées `cafe` et `eau`.

```java
for (int i = 0; i < code.length(); i += 2) {
    cafe.append(code.charAt(i));
    if (i + 1 < code.length()) {
        eau.append(code.charAt(i + 1));
    }
}
return CAFE.contentEquals(cafe) && EAU.contentEquals(eau);
```

`CAFE` contient donc les caractères d'indices 0, 2, 4, etc. `EAU`
contient ceux d'indices 1, 3, 5, etc. On relève les deux valeurs dans la
classe décompilée.

## Résolution

On prend un caractère de `CAFE`, puis un caractère de `EAU`, et on répète
l'opération. `CAFE` a un caractère de plus, qu'on ajoute à la fin.
Le script `WU/solve.py` automatise cette étape.

```text
$ python3 WU/solve.py | java -jar dist/cafe-minute.jar
…
Code de service ?
Espresso en préparation.
```

## Flag

`IUTCTF{un_cafe_sans_sucre}`
