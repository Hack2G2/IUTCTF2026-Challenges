from itertools import zip_longest

cafe = "ITT{ncf_assce"
eau = "UCFu_aesn_ur}"
print("".join(left + right for left, right in zip_longest(cafe, eau, fillvalue="")))
