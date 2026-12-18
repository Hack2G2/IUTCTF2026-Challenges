# Fuite de miettes

> Le pare-feu de Crousti'Pain ne laisse rien sortir à part le DNS. Pourtant la recette secrète des croissants s'est retrouvée chez la boulangerie d'en face.
>
> L'admin a fait une capture sur le réseau de la boutique. Retrouvez ce qui est sorti.

## Analyse

On ouvre `capture.pcap` dans Wireshark. Il n'y a que du DNS, environ 300 paquets. La plupart des requêtes sont normales (google, discord, youtube, moodle...).

En regardant `Statistics > Resolved Addresses` ou en triant par nom, on voit des requêtes bizarres qui viennent toutes de `192.168.1.42` :

```
oa2hg4ztnz2f64buojpwym27.04.maj.crousti-pain.fr
```

Le serveur répond `No such name` à chaque fois, donc ce ne sont pas de vraies résolutions. Les données sont dans le nom de domaine lui-même : c'est de l'exfiltration DNS.

Filtre pour les isoler :

```
dns.flags.response == 0 && dns.qry.name contains "maj.crousti-pain.fr"
```

Chaque nom a la forme `<données>.<numéro>.maj.crousti-pain.fr`. Deux pièges :

- les morceaux n'arrivent pas dans l'ordre, il faut trier sur le numéro
- certains morceaux sont envoyés deux fois, il faut dédoublonner

L'alphabet utilisé (a-z et 2-7) fait penser à du base32 en minuscules sans padding.

## Résolution

Avec tshark :

```bash
tshark -r capture.pcap -Y 'dns.flags.response == 0 && dns.qry.name contains "maj.crousti"' \
  -T fields -e dns.qry.name | sort -u -t. -k2,2n | cut -d. -f1 | tr -d '\n' | tr a-z A-Z
```

On rajoute le padding `=` pour avoir une longueur multiple de 8 et on décode en base32 (CyberChef ou `base32 -d`).

Ou directement avec le script `solve.py` :

```
$ python3 solve.py capture.pcap
kevin m'a dit de pas laisser trainer ca: IUTCTF{l3s_m13tt3s_p4ss3nt_p4r_l3_dns}
```

## Flag

`IUTCTF{l3s_m13tt3s_p4ss3nt_p4r_l3_dns}`
