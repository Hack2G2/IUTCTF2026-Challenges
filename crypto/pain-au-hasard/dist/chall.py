import os
from secret import FLAG

M = 4294967291
A = 1103515245


class Generateur:
    def __init__(self):
        self.etat = int.from_bytes(os.urandom(4), "big") % M
        self.c = int.from_bytes(os.urandom(4), "big") % M

    def suivant(self):
        self.etat = (A * self.etat + self.c) % M
        return self.etat


def chiffrer(msg, gen):
    msg += b"\x00" * (-len(msg) % 4)
    out = b""
    for i in range(0, len(msg), 4):
        bloc = int.from_bytes(msg[i:i + 4], "big")
        out += (bloc ^ gen.suivant()).to_bytes(4, "big")
    return out


if __name__ == "__main__":
    gen = Generateur()
    with open("output.txt", "w") as f:
        f.write(chiffrer(FLAG, gen).hex() + "\n")
