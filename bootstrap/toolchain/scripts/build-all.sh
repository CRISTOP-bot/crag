#!/bin/sh
# Ejecuta las etapas 00..60 en orden. Falla en la primera etapa incompleta:
# es deliberado, mejor fallar honesto que fingir un bootstrap.
set -eu
cd "$(dirname "$0")"
for s in 00-verify-seed 10-build-binutils 20-build-gcc-pass1 30-build-musl 40-build-gcc-pass2 50-build-src 60-build-base; do
  ./$s.sh
done
