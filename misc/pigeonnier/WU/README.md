# Pigeonnier : write-up

**Catégorie** : pwn · **Difficulté** : easy · **Flag** : `IUTCTF{4st3r1sk_3g4l_4st3r1sk_l3_p1g30n_0uvr3_t0ut}`

## Reconnaissance

```
$ ssh kevin@<hôte> -p <port>
```

La version SSH annonce `SSH-2.0-OpenSSH_10.6`, et la bannière affichée avant l'authentification précise `OpenSSH 10.6p1 compilé maison, sans PAM, sur Alpine` : musl, pas de PAM, version antérieure à 10.6p2. Aucune clé n'est fournie, seul le mot de passe est accepté, et celui de `kevin` est introuvable : son champ est `*`, donc verrouillé.

## La faille : SSHole (CVE-2026-123158)

OpenSSH avant 10.6p2, sur musl et sans PAM, accepte la connexion à un compte dont le champ mot de passe vaut `*` :

1. Sans PAM, sshd vérifie le mot de passe lui-même avec `crypt()`.
2. Pour un compte au hash trop court (`*`), sshd emprunte le sel d'un autre compte local (celui de `stagiaire`, en `$6$`), pour hacher quand même (protection contre l'énumération par le temps de réponse).
3. Avec un mot de passe de plus de 256 octets, le `crypt()` de musl échoue et renvoie la chaîne `*`.
4. sshd compare `*` (résultat de `crypt()`) à `*` (champ du compte) : égalité, accès accordé.

Sur glibc (libxcrypt), l'échec ne renvoie jamais une valeur égale au champ, d'où l'absence de faille.

## Exploitation

Un mot de passe de 257 à 1024 octets suffit (au-delà, sshd refuse avant de hacher) :

```
$ python3 -c "print('A'*300)" | ssh -o PreferredAuthentications=password kevin@<hôte> -p <port>
```

`ssh` ne lit pas le mot de passe sur l'entrée standard, d'où le script : `WU/solve/solve.py <hôte> <port>` (paramiko).

## Correctif

OpenSSH 10.6p2 refuse tout hash stocké de moins de 4 octets, donc `*` ne peut plus correspondre. Alpine propose aussi des paquets corrigés (`10.6_p2-r0` sur edge).

## Sources

- [SecurityWeek](https://www.securityweek.com/hackers-exploiting-sshole-authentication-bypass-in-openssh/amp/)
- [Safe Security](https://safe.security/resources/blog/sshole-high-severity-openssh-vulnerability-turns-disabled-passwords-into-unauthorized-access/)
- [TryHackMe](https://tryhackme.com/resources/blog/sshole)
