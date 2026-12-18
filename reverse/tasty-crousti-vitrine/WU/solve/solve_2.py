#!/usr/bin/env python3
"""Partie 2 (vitrine.apk): suite D-pad -> clé AES -> module.bin (DEX) -> inversion du code technicien -> flag.
Usage: JADX=/chemin/vers/jadx solve_2.py vitrine.apk
Constante lue dans jadx (defpackage/m.java): tableau SEQ masqué, démasqué par `^ (i*7+3)` (MainActivity.onKeyDown)."""
import os, re, sys, zipfile, hashlib, subprocess, tempfile
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes
from cryptography.hazmat.primitives import padding

SEQ_MASQUEE = [16, 25, 5, 12, 10, 48, 56, 34, 44, 85]
seq = [v ^ (i * 7 + 3) for i, v in enumerate(SEQ_MASQUEE)]
print("touches (KEYCODE_*):", seq)
key = hashlib.sha256("-".join(map(str, seq)).encode()).digest()[:16]

blob = zipfile.ZipFile(sys.argv[1]).read("assets/module.bin")
dec = Cipher(algorithms.AES(key), modes.CBC(blob[:16])).decryptor()
un = padding.PKCS7(128).unpadder()
dex = un.update(dec.update(blob[16:]) + dec.finalize()) + un.finalize()
tmp = tempfile.mkdtemp(); open(f"{tmp}/module.dex", "wb").write(dex)
print("module.dex déchiffré:", len(dex), "octets ->", f"{tmp}/module.dex")

jadx = os.environ.get("JADX", "jadx")
subprocess.check_call([jadx, "-q", "-d", f"{tmp}/out", f"{tmp}/module.dex"])
src = open(f"{tmp}/out/sources/fr/croustipain/mod/Maint.java").read()
def arr(name):
    return [int(x) for x in re.search(name + r"\s*=\s*\{([^}]*)\}", src).group(1).replace("(byte)", "").split(",")]
EXP, ENC = arr(r"int\[\] EXP"), [b & 0xFF for b in arr(r"byte\[\] ENC")]

rotr = lambda v, n: ((v >> n) | (v << (8 - n))) & 0xFF
code = "".join(chr(rotr(e ^ ((i * 13 + 0x21) & 0xFF), i % 7 + 1)) for i, e in enumerate(EXP))
flag = bytes(c ^ code.encode()[i % len(code)] for i, c in enumerate(ENC)).decode()
print("code technicien:", code)
print(flag)
