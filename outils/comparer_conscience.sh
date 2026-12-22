#!/usr/bin/env bash
# Compare la v4 AVEC et SANS conscience (même graine, même tissu, mêmes données).
# Usage : outils/comparer_conscience.sh [fiches_par_fichier] [options du cerveau…]
# Exemple : outils/comparer_conscience.sh 400 --neurones 30000 --synapses 500 --lecture 8000
set -euo pipefail
RACINE="$(cd "$(dirname "$0")/.." && pwd)"
N="${1:-400}"; shift || true
OPTS=("$@")
[ ${#OPTS[@]} -eq 0 ] && OPTS=(--neurones 30000 --synapses 500 --lecture 8000)
cargo build --release --manifest-path "$RACINE/Cargo.toml" >/dev/null
BIN="$RACINE/target/release/snn-cerveau"
XP="$RACINE/comparaison"
rm -rf "$XP"; mkdir -p "$XP/donnees"
python3 "$RACINE/outils/sous_ensemble.py" "$XP/donnees" --train "$N" --hors 60
cp -r "$RACINE/donnees/textes" "$XP/donnees/" 2>/dev/null || true
for MODE in sans avec; do
  mkdir -p "$XP/$MODE"; ln -sfn "$XP/donnees" "$XP/$MODE/donnees"
  EXTRA=(); [ "$MODE" = sans ] && EXTRA=(--sans-conscience)
  echo "▶ $MODE conscience…"
  DEBUT=$SECONDS
  ( cd "$XP/$MODE" && "$BIN" --reinit "${OPTS[@]}" "${EXTRA[@]}" --bench --bench-max 600 > journal.txt 2>&1 )
  echo "   terminé en $((SECONDS - DEBUT)) s"
done
python3 "$RACINE/outils/tableau_comparaison.py" "$XP/sans/bench/resume.json" "$XP/avec/bench/resume.json" | tee "$XP/comparaison.md"
