# Tasty Crousti'Caisse — WU (partie 1)

**Flag** : `IUTCTF{8_v13nn01s3r13s_3t_l4_c41ss3_s0nn3}`

APK fourni : `caisse.apk` (Caisse Crousti'Pain v2.4.1).

## Reconnaissance

L'appli est une caisse : des boutons de produits, un panier, « Encaisser » qui affiche un ticket. Rien d'intéressant en jouant au hasard. On ouvre l'APK dans jadx (`jadx-gui caisse.apk`) et on lit `fr.croustipain.caisse.Caisse`.

## Analyse

```kotlin
fun ajouter(id: Int) {
    panier.add(id)
    etat = grille[etat * 12 + id].toInt()
}
...
if (etat == 8 && panier.size == 8) {
    val cle = SHA-256(ByteArray(panier.size) { panier[it].toByte() })
    // déchiffre assets/ticket.bin en AES-GCM -> "MODE KEVIN"
}
```

- Chaque article ajouté fait avancer un automate à 16 états et 12 symboles (un symbole par produit, l'id du catalogue).
- Le ticket secret n'apparaît que si on termine à l'état 8 après **exactement 8 articles**.
- La clé AES-GCM est le SHA-256 de la liste des 8 ids : impossible de la deviner sans connaître la suite, mais inutile de la chercher à la main non plus.
- La table de transitions `grille` est dans `assets/grille_tarifaire.bin`, XORée (clé répétée) avec la chaîne `tarif_ref` de `res/values/strings.xml` : `CP-2.4.1-grille`.

## Résolution

1. Extraire `assets/grille_tarifaire.bin` et `tarif_ref` (jadx, onglet Resources, ou `strings` sur `resources.arsc`).
2. XOR → table de 16 × 12 octets.
3. Chercher les suites de 8 symboles qui mènent de l'état 0 à l'état 8. Le concepteur a vérifié qu'il y en a **une seule** : `[1, 1, 2, 7, 3, 8, 8, 11]` (2 croissants, pain au chocolat, pain aux raisins, chausson, 2 brioches, café). L'état 8 est un cul-de-sac : tout article de plus part dans les états leurres.
4. Deux options :
   - taper la suite dans l'appli et encaisser, le ticket « MODE KEVIN » affiche le flag ;
   - ou déchiffrer `assets/ticket.bin` à la main : `iv = blob[:12]`, `clé = sha256(bytes(suite))`, AES-GCM.

Attention, énumérer naïvement 12⁸ ≈ 430 M chemins en gardant les listes en mémoire ne passe pas : faire une programmation dynamique à rebours (états depuis lesquels on atteint l'état 8 en k articles) puis un DFS élagué. C'est ce que fait le solveur.

```
python3 solve/solve_1.py caisse.apk
suite d'articles (ids): [1, 1, 2, 7, 3, 8, 8, 11]
IUTCTF{8_v13nn01s3r13s_3t_l4_c41ss3_s0nn3}
```
