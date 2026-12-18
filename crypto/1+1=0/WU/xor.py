key = b"\x54E\xB4\xF2\xB2\x8A\xD7!"

with open("image_chiffre.png", "rb") as f:
    ba = bytearray(f.read())

byte_array_res = bytearray(len(ba))

for i in range(len(ba)):
    byte_array_res[i] = ba[i] ^ key[i % len(key)]

with open("image_clair.png", "wb") as f:
    f.write(byte_array_res)