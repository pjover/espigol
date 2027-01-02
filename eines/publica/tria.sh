#!/usr/bin/env bash
# Diu si s'ha de publicar el codi d'ara, i amb quin número.
#
# Rep els noms de les versions publicades per l'entrada, un per línia. Escriu
# `numero=v2.0.N`, o `numero=` si des de la darrera només han canviat documents.
# Falla si el codi d'ara no inclou tot el de la darrera: seria publicar codi vell.
set -euo pipefail

darrera=$(grep -xE 'v2\.0\.(0|[1-9][0-9]*)' | sort -t. -k3,3n | tail -n 1 || true)

if [ -z "$darrera" ]; then
  echo "numero=v2.0.1"
  exit
fi
if ! git merge-base --is-ancestor "$darrera" HEAD; then
  echo "El codi d'ara no inclou tot el de la versió $darrera." >&2
  exit 1
fi
# `recursos/` no és cap document: el logo i la lletra van dins el programa.
if git diff --quiet "$darrera" HEAD -- . \
  ':(exclude)docs' ':(exclude)eines' ':(exclude).claude' \
  ':(exclude)LICENSE' ':(exclude,glob)*.md'; then
  echo "numero="
else
  echo "numero=v2.0.$((${darrera##*.} + 1))"
fi
