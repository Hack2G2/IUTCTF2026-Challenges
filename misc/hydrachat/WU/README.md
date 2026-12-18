# HydraChat

> Après la faille de son panel, le stagiaire du crew Stay Hydrated a tout réécrit en Go : « c'est typé et compilé, donc c'est securisé ». Voici le code source de leur nouvelle messagerie SSH.
>
> Le flag a été découpé en trois morceaux. Kevin garde tout dans #coffre.
>
> Connectez-vous avec n'importe quel nom d'utilisateur (sauf `kevin`).

Une messagerie en terminal servie par SSH ([Wish](https://github.com/charmbracelet/wish) + [Bubble Tea](https://github.com/charmbracelet/bubbletea)). Le code source est fourni. Le salon `#coffre` est réservé à Kevin, et chacun des trois morceaux du flag s'y trouve derrière une erreur de logique différente : le typage et la compilation n'y changent rien.

```console
$ ssh -p <port> joueur@<instance>
```

N'importe quel nom d'utilisateur est accepté, sauf `kevin`. La première touche tapée après la connexion peut être ignorée : retapez-la.

## Morceau 1 : le sujet du salon

`/salons` ne liste pas `#coffre`, mais `/join` accepte n'importe quel salon qui existe :

```go
func (m *model) join(name string) {
	...
	m.current = c.name          // on entre dans le salon
	...
	if c.admin && !m.admin {
		m.lines = nil           // seul l'historique est masqué
		...
```

`View()` affiche le sujet du salon courant sans vérifier les droits, et `seed()` y a mis le premier morceau :

```
/join coffre
#coffre  le coffre de Kevin. IUTCTF{suj3t_s4ns_dr01ts_
```

## Morceau 2 : le brouillon de Kevin

Chaque session reçoit une copie de `defaultModel` :

```go
var defaultModel = model{
	current: "general",
	drafts:  map[string]string{},
}

m := defaultModel // une copie toute neuve pour chaque session
```

Copier une struct en Go ne copie pas les maps qu'elle contient : la map est une référence. Toutes les sessions, y compris celle du bot de Kevin, partagent donc **la même** map `drafts`. Le mutex du stagiaire empêche le plantage `concurrent map writes`, mais pas le partage.

Le bot de Kevin tape régulièrement un message dans `#coffre`, lettre par lettre, hésite 20 secondes, puis l'efface. Chaque frappe est enregistrée comme brouillon de `#coffre`. Il suffit d'attendre dans `#coffre` (un cycle dure environ 70 secondes) :

```
brouillon sauvegardé : rappel perso, le code du coffre c'est
m4p_p4rt4g33_
```

Le message est plus large que la boîte : le morceau s'affiche sur la ligne suivante.

## Morceau 3 : l'export

`/export` vérifie les droits de façon asynchrone, avec un délai de deux secondes :

```go
case text == "/export":
	m.pending = true
	return m, checkRights(m.user, m.current)   // droits vérifiés sur le salon ACTUEL

case exportMsg:
	...
	m.export = history.load(m.current)          // export du salon courant à la RÉPONSE
```

Le salon est lu deux fois : au moment de la demande pour la vérification, puis au moment de la réponse pour l'export. Entre les deux, rien n'empêche de changer de salon (TOCTOU). Depuis `#blabla`, on lance `/export`, puis on appuie sur Tab (salon suivant : `#coffre`) avant la fin de la « vérification très sérieuse » :

```
Export de #coffre

kevin: compta de novembre : 2 BTC Crousti'Pain, toujours pas payé
kevin: graines premium : 3,50 €
kevin: sauvegarde du coffre : 3xp0rt_tr0p_l3nt}
```

## Script

[`solve/solve.py`](solve/solve.py) (bibliothèque standard et client OpenSSH) enchaîne les trois étapes, en 90 secondes au plus :

```console
$ python3 solve.py <instance> <port>
morceau 1 : IUTCTF{suj3t_s4ns_dr01ts_
morceau 2 : m4p_p4rt4g33_
morceau 3 : 3xp0rt_tr0p_l3nt}
IUTCTF{suj3t_s4ns_dr01ts_m4p_p4rt4g33_3xp0rt_tr0p_l3nt}
```

## Correction

- Vérifier les droits dans `View()` avant d'afficher le sujet, ou ne pas mettre de secret dans un sujet.
- Créer une map par session dans `newModel` (`m.drafts = map[string]string{}`) au lieu de partager celle de `defaultModel`.
- Passer le salon à `checkRights` et l'utiliser dans la réponse (`exportMsg{ok, ch}`), puis exporter ce salon-là, pas `m.current`.

## Flag

`IUTCTF{suj3t_s4ns_dr01ts_m4p_p4rt4g33_3xp0rt_tr0p_l3nt}`
