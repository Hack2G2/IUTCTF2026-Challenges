FLAG = "IUTCTF{gh1dr4_c_3st_qu4nd_m3m3_pr4t1qu3}"
vals = ", ".join(str(ord(c) + i) for i, c in enumerate(FLAG))
print(f"static const int code[] = {{ {vals} }};")
