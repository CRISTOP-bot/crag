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
# Verifica cada pieza de la seed contra bootstrap/seed/MANIFEST.md (a fijar).
# Falla si algun hash sigue PENDIENTE o no coincide.
echo "00-verify-seed: fija los SHA-256 en bootstrap/seed/MANIFEST.md antes de continuar" >&2
exit 1
