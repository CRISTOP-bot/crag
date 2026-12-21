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
# src install @base desde distro/base/base.txt, offline contra las fuentes de la ISO.
echo "60-build-base: pendiente de src install real" >&2; exit 1
