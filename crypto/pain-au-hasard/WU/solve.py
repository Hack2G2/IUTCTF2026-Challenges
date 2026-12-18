import sys

M = 4294967291
A = 1103515245

ct = bytes.fromhex(open(sys.argv[1] if len(sys.argv) > 1 else "../dist/output.txt").read().strip())
blocs = [int.from_bytes(ct[i:i + 4], "big") for i in range(0, len(ct), 4)]

s1 = blocs[0] ^ int.from_bytes(b"IUTC", "big")
haut = (blocs[1] >> 8) ^ int.from_bytes(b"TF{", "big")

for bas in range(256):
    s2 = (haut << 8) | bas
    c = (s2 - A * s1) % M
    etat, msg = s1, b""
    for b in blocs:
        msg += (b ^ etat).to_bytes(4, "big")
        etat = (A * etat + c) % M
    msg = msg.rstrip(b"\x00")
    if msg.endswith(b"}") and msg.isascii() and msg.decode().isprintable():
        print(msg.decode())
