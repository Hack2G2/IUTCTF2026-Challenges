FLAG = b"IUTCTF{x0r_3t_str1p_c_3st_p4s_d3_l4_s3cur1t3}"
CLE = bytes([0x8e, 0x13, 0xc7, 0x5a, 0xf1, 0x2d])

enc = bytes(b ^ CLE[i % len(CLE)] for i, b in enumerate(FLAG))
fmt = lambda bs: ", ".join(f"0x{b:02x}" for b in bs)
print(f"static const unsigned char enc[] = {{ {fmt(enc)} }};")
print(f"static const unsigned char cle[] = {{ {fmt(CLE)} }};")
