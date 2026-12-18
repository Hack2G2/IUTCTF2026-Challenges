import base64
import struct
import sys


def lire_nom(data, i):
    labels = []
    while data[i]:
        labels.append(data[i + 1:i + 1 + data[i]].decode())
        i += 1 + data[i]
    return ".".join(labels)


data = open(sys.argv[1] if len(sys.argv) > 1 else "../dist/capture.pcap", "rb").read()
i = 24
morceaux = {}
while i < len(data):
    _, _, incl, _ = struct.unpack("<IIII", data[i:i + 16])
    p = data[i + 16:i + 16 + incl]
    i += 16 + incl
    dns = p[14 + 20 + 8:]
    if struct.unpack("!H", dns[2:4])[0] & 0x8000:
        continue
    nom = lire_nom(dns, 12)
    if nom.endswith(".maj.crousti-pain.fr"):
        m, num = nom.split(".")[:2]
        morceaux[int(num)] = m

b32 = "".join(morceaux[k] for k in sorted(morceaux)).upper()
print(base64.b32decode(b32 + "=" * (-len(b32) % 8)).decode())
