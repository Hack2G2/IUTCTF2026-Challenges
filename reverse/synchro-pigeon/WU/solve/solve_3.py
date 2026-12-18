#!/usr/bin/env python3
"""Partie 3 (caisse.apk + vitrine.apk), voie statique: blob du coffre (caisse) + clé du coffre (vitrine).
Usage: solve_3.py caisse.apk vitrine.apk
Constantes lues dans jadx: chaîne hex + masque de la clé du coffre (vitrine, Store.coffre) ; SHA-256 de la chaîne déchiffrée = clé AES-GCM."""
import sys, zipfile, hashlib
from cryptography.hazmat.primitives.ciphers.aead import AESGCM

CK_MASK = 0x37
vit = zipfile.ZipFile(sys.argv[2]).read("classes.dex")
import re
cands = re.findall(rb"[0-9a-f]{40}", vit)
blob = zipfile.ZipFile(sys.argv[1]).read("assets/coffre.bin")
for c in cands:
    src = bytes(int(c[i:i + 2], 16) ^ CK_MASK for i in range(0, 40, 2))
    try:
        k = hashlib.sha256(src).digest()
        print(AESGCM(k).decrypt(blob[:12], blob[12:], None).decode()); break
    except Exception:
        continue
