#!/bin/sh
# Etapa del bootstrap de crag. Ver docs/bootstrap.md.
# Variables requeridas: SRC_SOURCES (dir con tarballs), PREFIX (destino), JOBS.
# Los hashes reales viven en las recetas de distro/recipes/base/*.recipe;
# este script NO compila si el hash de la receta es el placeholder de ceros.
set -eu
STAGE=$(basename "$0" .sh)
WORK="/tmp/src-builds/$STAGE"
mkdir -p "$WORK/logs"
echo "[$STAGE] work=$WORK (esto se conserva; usa: src clean)"
# src (Rust) con el rustc de la seed, enlazado contra musl/toolchain reconstruida.
# En un host de desarrollo: (cd src-gestor && cargo build --release)
echo "50-build-src: usa cargo en src-gestor; pendiente de integracion a la cadena" >&2; exit 1
