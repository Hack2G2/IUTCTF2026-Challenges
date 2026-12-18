#!/usr/bin/env python3
"""Partie 1 (caisse.apk): déchiffre la grille, retrouve LA suite de 8 articles, déchiffre le ticket.
Usage: solve_1.py caisse.apk"""
import re, sys, zipfile, hashlib
from collections import deque
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

apk = zipfile.ZipFile(sys.argv[1])
raw = apk.read("assets/grille_tarifaire.bin")
arsc = apk.read("resources.arsc")
m = re.search(rb"CP-[0-9.]+-grille", arsc) or re.search("CP-[0-9.]+-grille".encode("utf-16-le").replace(b"\\", b""), arsc)
key = m.group(0)
table = bytes(b ^ key[i % len(key)] for i, b in enumerate(raw))
NPROD, ACCEPT, LENGTH = 12, 8, 8

reach = [{ACCEPT}]
for _ in range(LENGTH):
    reach.append({s for s in range(16) if any(table[s * NPROD + p] in reach[-1] for p in range(NPROD))})
sols = []
def dfs(s, path):
    k = LENGTH - len(path)
    if k == 0:
        if s == ACCEPT: sols.append(path)
        return
    for p in range(NPROD):
        n = table[s * NPROD + p]
        if n in reach[k - 1]: dfs(n, path + [p])
dfs(0, [])
assert len(sols) == 1, sols
seq = sols[0]
blob = apk.read("assets/ticket.bin")
aes_key = hashlib.sha256(bytes(seq)).digest()
print("suite d'articles (ids):", seq)
print(AESGCM(aes_key).decrypt(blob[:12], blob[12:], None).decode())
