# KevinBank

> Après le Go, le stagiaire du crew Stay Hydrated est passé au Rust : « zéro `unsafe`, si ça compile c'est que c'est bon ». Voici le code source de KevinBank, la banque du crew.
>
> Le flag a été découpé en trois morceaux.

Une banque web en Rust ([axum](https://github.com/tokio-rs/axum)), sans une ligne d'`unsafe`. Le code source est fourni. Le compilateur garantit la sûreté mémoire, pas la logique : les trois morceaux du flag se trouvent derrière trois erreurs que Rust laisse passer.

On commence par ouvrir un compte (100 gouttes offertes). Au démarrage, le morceau 1 est écrit dans `flag1.txt`, et les morceaux 2 et 3 sont gardés en mémoire, puis le serveur se relance avec un environnement vide.

## Morceau 1 : le reçu

Les reçus de virement sont servis par `/recu?fichier=...` :

```rust
// Protection contre le path traversal.
if q.fichier.contains("..") || !q.fichier.ends_with(".txt") {
    return (StatusCode::FORBIDDEN, "bien essayé.").into_response();
}
let chemin = app.recus.join(&q.fichier);
```

`Path::join` avec un chemin **absolu** ne concatène pas : il remplace la base. Pas besoin de `..`. Le dossier de données est dans le code (`KB_DATA`, par défaut `/tmp/kevinbank`) :

```console
$ curl -b session=<cookie> 'http://<instance>/recu?fichier=/tmp/kevinbank/flag1.txt'
IUTCTF{ch3m1n_4bs0lu_
```

## Morceau 2 : les graines dorées

Le club des graines dorées s'ouvre à partir de 1 000 graines dorées, à 7 000 gouttes l'unité. Le total est calculé en `u32` :

```rust
let prix: u32 = match f.article.as_str() { "graines" => 3, "dorees" => 7_000, ... };
let quantite: u32 = ...; // max 1 milliard
let total = prix * quantite;
```

En mode debug, un débordement d'entier provoque un panic. En **release** (le `Dockerfile` compile avec `--release`), il boucle silencieusement modulo 2³². Le test du stagiaire ne vérifie que des petites valeurs.

On cherche une quantité d'au moins 1 000 dont le total, modulo 2³², tient dans 100 gouttes. Comme 7 000 = 8 × 875, il suffit de prendre 2³² / 8 = 536 870 912 :

```
7 000 × 536 870 912 = 875 × 2³² ≡ 0 (mod 2³²)
```

536 870 912 graines dorées pour 0 goutte :

```
Club des graines dorées : u32_qu1_d3b0rd3_
```

## Morceau 3 : le coffre

Le coffre coûte 1 000 000 gouttes. Le virement crédite le destinataire **avant** de vérifier et de débiter l'émetteur :

```rust
// On crédite d'abord, comme ça le destinataire attend pas.
b.comptes.get_mut(&dest).unwrap().solde += montant;
journaliser(&mut b, &moi, &dest, montant, &f.memo);

if b.comptes[&moi].solde < montant {
    b.comptes.get_mut(&dest).unwrap().solde -= montant; // on annule
    ...
```

Si `journaliser` panique, l'annulation n'a jamais lieu. Or le mémo est tronqué à 140 **octets** :

```rust
let memo = if memo.len() > 140 { &memo[..140] } else { memo };
```

Couper une chaîne UTF-8 au milieu d'un caractère fait paniquer Rust. Avec `"a" + "é" × 70` (141 octets), le 140e octet tombe au milieu d'un `é`. Le handler panique, la connexion est coupée, mais le destinataire a déjà été crédité. Le `Mutex` empoisonné par le panic est récupéré par `verrou()` (« maintenant ça plante plus jamais »), et la banque continue de tourner.

Le `maxlength="140"` du formulaire compte des caractères, et c'est une limite côté client : on envoie la requête directement. Il faut deux comptes, A et B :

1. A vire 1 000 000 000 gouttes à B avec le mémo piégé : B est crédité, A n'est pas débité.
2. B achète le coffre :

```
Le coffre de Kevin s'ouvre : p4n1c_4pr3s_l3_cr3d1t}
```

## Script

[`solve/solve.py`](solve/solve.py) (bibliothèque standard uniquement) enchaîne les trois étapes :

```console
$ python3 solve.py http://<instance>
morceau 1 : IUTCTF{ch3m1n_4bs0lu_
morceau 2 : u32_qu1_d3b0rd3_
morceau 3 : p4n1c_4pr3s_l3_cr3d1t}
IUTCTF{ch3m1n_4bs0lu_u32_qu1_d3b0rd3_p4n1c_4pr3s_l3_cr3d1t}
```

## Correction

- Refuser les chemins absolus (ou ne servir que des noms de fichiers connus du compte), et ne jamais ranger un secret à côté des fichiers servis.
- Calculer le total en `u64` avec `checked_mul`, et refuser l'achat en cas de débordement.
- Vérifier le solde et débiter **avant** de créditer, et tronquer le mémo sur une frontière de caractère (`memo.chars().take(140)`).

## Flag

`IUTCTF{ch3m1n_4bs0lu_u32_qu1_d3b0rd3_p4n1c_4pr3s_l3_cr3d1t}`
