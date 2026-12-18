#!/bin/sh
et -e
python3 make_data.py > data.h
mkdir -p ../dist
gcc -O1 -s -o ../dist/four four.c
