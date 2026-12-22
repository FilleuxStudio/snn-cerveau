#!/bin/sh
# Courbe qualité / coût en fonction de l'activité du tissu (2 % → 10 %),
# en lecture fixe et en lecture adaptative.
#
# Usage (depuis le dossier du projet) :
#   sh outils/balayage_activite.sh                       # taille réduite (rapide)
#   TAILLE="--neurones 250000 --synapses 1200" sh outils/balayage_activite.sh
#
# Résultat : balayage/resultats.csv (une ligne par essai).
# Le cerveau.snn existant est mis de côté puis restauré.

set -e
TAILLE=${TAILLE:-"--neurones 20000 --synapses 600 --lecture 16000"}
ACTIVITES=${ACTIVITES:-"2 4 6 8 10"}
BIN=./target/release/snn-cerveau
cargo build --release -q
mkdir -p balayage
[ -f cerveau.snn ] && mv cerveau.snn balayage/cerveau.snn.sauvegarde
echo "mode,activite_cible,activite_mesuree_pct,k,memorisation,generalisation,abstention_hors,latence_ms,impulsions,energie_uj,duree_naissance_s" > balayage/resultats.csv
for MODE in fixe adaptatif; do
  OPT=""; [ "$MODE" = adaptatif ] && OPT="--k-adaptatif"
  for A in $ACTIVITES; do
    echo "▶ lecture $MODE, activité $A %"
    T0=$(date +%s)
    printf '/quitter\n' | $BIN --reinit $TAILLE --activite $A $OPT > balayage/naissance_${MODE}_$A.log 2>&1
    T1=$(date +%s)
    $BIN --bench-rapide --bench-max 300 > balayage/bench_${MODE}_$A.log 2>&1
    python3 - "$MODE" "$A" "$((T1-T0))" <<'EOF' >> balayage/resultats.csv
import json, re, sys
mode, a, duree = sys.argv[1:]
r = json.load(open("bench/resume.json"))
log = open(f"balayage/bench_{mode}_{a}.log").read()
m = re.search(r"Impulsions \| \d+ \(([\d.]+) %", log)
print(f"{mode},{a},{m.group(1) if m else ''},{r['k_wta']},{r['memorisation']['exactitude']:.4f},{r['generalisation']['exactitude']:.4f},"
      f"{r['hors']['exactitude']:.4f},{r['latence_ms']:.1f},{r['impulsions_par_reponse']:.0f},{r['energie_snn_uj']:.2f},{duree}")
EOF
    tail -1 balayage/resultats.csv
  done
done
[ -f balayage/cerveau.snn.sauvegarde ] && mv balayage/cerveau.snn.sauvegarde cerveau.snn
echo "✅ balayage/resultats.csv"
