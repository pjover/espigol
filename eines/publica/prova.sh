#!/usr/bin/env bash
# Comprova `tria.sh` amb un repositori inventat, que s'esborra en acabar.
set -euo pipefail

tria=$(cd "$(dirname "$0")" && pwd)/tria.sh
carpeta=$(mktemp -d)
trap 'rm -rf "$carpeta"' EXIT
cd "$carpeta"

# Sense la configuració ni els ganxos de qui fa la prova.
export GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null
export GIT_AUTHOR_NAME=prova GIT_AUTHOR_EMAIL=prova GIT_COMMITTER_NAME=prova GIT_COMMITTER_EMAIL=prova
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE

desa() {
  mkdir -p "$(dirname "$1")"
  echo "$RANDOM$RANDOM" >>"$1"
  git add -A
  git commit -qm prova
}
espera() {
  local surt
  surt=$(printf '%s\n' "${@:2}" | bash "$tria")
  [ "$surt" = "numero=$1" ] || { echo "MALAMENT: esperava «$1» i surt «$surt»"; exit 1; }
}

git init -q -b main
desa codi.rs
espera v2.0.1 ""
espera v2.0.1 v1.9.9 una-altra
git tag v2.0.9
git tag v2.0.10
espera "" v2.0.10 v2.0.9

for document in docs/a.md eines/b.py .claude/c.md LICENSE README.md; do desa "$document"; done
espera "" v2.0.9 v2.0.10
desa recursos/logo.svg
espera v2.0.11 v2.0.9 v2.0.10
# Encara que la darrera fusió només sigui de documents.
desa docs/a.md
espera v2.0.11 v2.0.10
desa crates/LLEGEIX-ME.md
git tag v2.0.11
desa .github/workflows/x.yml
espera v2.0.12 v2.0.11

git checkout -q v2.0.10
if echo v2.0.11 | bash "$tria" 2>/dev/null; then echo "MALAMENT: publicaria codi vell"; exit 1; fi
echo "La tria de la versió va bé."
