#!/bin/sh
# Downloads FrequencyWords corpora into target/corpus (idempotent). Only network access of the build.
set -eu
dir="${1:-target/corpus}"
mkdir -p "$dir"
for l in en ru; do
  [ -s "$dir/${l}_full.txt" ] || curl -fsSL \
    "https://raw.githubusercontent.com/hermitdave/FrequencyWords/master/content/2018/$l/${l}_full.txt" \
    -o "$dir/${l}_full.txt"
done
