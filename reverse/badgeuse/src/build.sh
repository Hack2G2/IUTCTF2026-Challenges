#!/bin/sh
et -e
python3 make_table.py > table.h
mkdir -p ../dist
gcc -O0 -o ../dist/badgeuse badgeuse.c
