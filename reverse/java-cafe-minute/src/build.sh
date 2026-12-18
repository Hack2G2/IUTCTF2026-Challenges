#!/usr/bin/env bash
set -euo pipefail

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
build_dir=$(mktemp -d "$PWD/.build.XXXXXXXX")
trap 'rm -rf -- "$build_dir"' EXIT

mkdir -p dist
javac --release 17 -encoding UTF-8 -d "$build_dir" src/CafeMinute.java src/RecipeCheck.java
jar --create --file dist/cafe-minute.jar --main-class CafeMinute \
    -C "$build_dir" .
