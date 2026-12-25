#!/usr/bin/env bash
# Check the promises.  Usage: ./check.sh /path/to/tla2tools.jar
# (from https://github.com/tlaplus/tlaplus/releases)
set -euo pipefail
JAR="$(realpath "${1:?path to tla2tools.jar}")"
cd "$(dirname "$0")"
D="$(mktemp -d)"; trap 'rm -rf "$D"' EXIT
java -XX:+UseParallelGC -Djava.io.tmpdir="$D" -cp "$JAR" tlc2.TLC -workers auto -metadir "$D/states" -config Ravn.cfg Ravn | tee "$D/out" | grep -E "Error|violated|No error|distinct states found, 0" || true
grep -q "No error has been found" "$D/out"
