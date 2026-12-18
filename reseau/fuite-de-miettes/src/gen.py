import base64
import random
import struct
import os

random.seed(1337)

MSG = b"kevin m'a dit de pas laisser trainer ca: IUTCTF{l3s_m13tt3s_p4ss3nt_p4r_l3_dns}"
DOMAINE_EXFIL = "maj.crousti-pain.fr"
PC_KEVIN = "192.168.1.42"
AUTRES_PC = ["192.168.1.10", "192.168.1.23", "192.168.1.57"]
DNS = "192.168.1.1"
BRUIT = ["google.com", "www.youtube.com", "discord.com", "gateway.discord.gg",
         "fonts.googleapis.com", "www.crousti-pain.fr", "api.crousti-pain.fr",
         "moodle.univ-rennes.fr", "github.com", "cdn.jsdelivr.net",
         "time.windows.com", "connectivitycheck.gstatic.com", "spotify.com"]


def mac(ip):
    return bytes([0x02, 0, 0, 0, 0, int(ip.split(".")[-1])])


def checksum(data):
    s = sum(struct.unpack("!%dH" % (len(data) // 2), data))
    s = (s >> 16) + (s & 0xffff)
    s += s >> 16
    return ~s & 0xffff


def ip2b(ip):
    return bytes(int(x) for x in ip.split("."))


def paquet(src, dst, sport, dport, payload):
    udp = struct.pack("!HHHH", sport, dport, 8 + len(payload), 0) + payload
    ip = struct.pack("!BBHHHBBH4s4s", 0x45, 0, 20 + len(udp), random.randint(0, 0xffff),
                     0x4000, 64, 17, 0, ip2b(src), ip2b(dst))
    ip = ip[:10] + struct.pack("!H", checksum(ip)) + ip[12:]
    return mac(dst) + mac(src) + b"\x08\x00" + ip + udp


def qname(nom):
    return b"".join(bytes([len(l)]) + l.encode() for l in nom.split(".")) + b"\x00"


def requete(tid, nom, qtype):
    return struct.pack("!HHHHHH", tid, 0x0100, 1, 0, 0, 0) + qname(nom) + struct.pack("!HH", qtype, 1)


def reponse(tid, nom, qtype, nx=False):
    flags = 0x8183 if nx else 0x8180
    rep = struct.pack("!HHHHHH", tid, flags, 1, 0 if nx else 1, 0, 0) + qname(nom) + struct.pack("!HH", qtype, 1)
    if not nx:
        ip = bytes([random.randint(1, 223), random.randint(0, 255), random.randint(0, 255), random.randint(1, 254)])
        rep += struct.pack("!HHHIH", 0xc00c, 1, 1, 300, 4) + ip
    return rep


def echange(src, nom, qtype=1, nx=False):
    tid = random.randint(0, 0xffff)
    sport = random.randint(40000, 65000)
    return [paquet(src, DNS, sport, 53, requete(tid, nom, qtype)),
            paquet(DNS, src, 53, sport, reponse(tid, nom, qtype, nx))]


b32 = base64.b32encode(MSG).decode().rstrip("=").lower()
morceaux = [b32[i:i + 24] for i in range(0, len(b32), 24)]
exfil = [(i, m) for i, m in enumerate(morceaux)]
random.shuffle(exfil)
exfil += random.sample(exfil, 3)
random.shuffle(exfil)

evenements = []
for _ in range(140):
    evenements.append(echange(random.choice(AUTRES_PC + [PC_KEVIN]), random.choice(BRUIT), random.choice([1, 1, 1, 28])))
for i, m in exfil:
    evenements.insert(random.randint(10, len(evenements)), echange(PC_KEVIN, f"{m}.{i:02d}.{DOMAINE_EXFIL}", 1, nx=True))

t = 1765960200.0
out = struct.pack("<IHHiIII", 0xa1b2c3d4, 2, 4, 0, 0, 65535, 1)
for ev in evenements:
    t += random.uniform(0.05, 2.5)
    for p in ev:
        t += random.uniform(0.002, 0.04)
        out += struct.pack("<IIII", int(t), int((t % 1) * 1e6), len(p), len(p)) + p

chemin = os.path.join(os.path.dirname(__file__), "..", "dist", "capture.pcap")
os.makedirs(os.path.dirname(chemin), exist_ok=True)
with open(chemin, "wb") as f:
    f.write(out)
print(len(morceaux), "morceaux,", sum(len(e) for e in evenements), "paquets")
