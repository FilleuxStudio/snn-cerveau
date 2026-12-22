#!/usr/bin/env python3
"""Extrait un petit jeu de données équilibré (pour comparer des variantes du cerveau
rapidement) : N fiches d'entraînement de base par fichier + M fiches hors/piège.

Usage : python3 outils/sous_ensemble.py SORTIE [--train 400] [--hors 60]
"""
import argparse, json, os, glob

ICI = os.path.dirname(os.path.abspath(__file__))
a = argparse.ArgumentParser()
a.add_argument("sortie")
a.add_argument("--train", type=int, default=400)
a.add_argument("--hors", type=int, default=60)
o = a.parse_args()
os.makedirs(o.sortie, exist_ok=True)
for chemin in sorted(glob.glob(os.path.join(ICI, "..", "donnees", "*.jsonl"))):
    fiches = [json.loads(l) for l in open(chemin, encoding="utf-8") if l.strip()]
    base = [f for f in fiches if "parent" not in f]
    train = [f for f in base if f["split"] == "train"]
    autres = [f for f in base if f["split"] != "train"]
    pas = max(1, len(train) // o.train)
    choix = train[::pas][: o.train] + autres[:: max(1, len(autres) // o.hors)][: o.hors]
    with open(os.path.join(o.sortie, os.path.basename(chemin)), "w", encoding="utf-8") as f:
        for x in choix:
            f.write(json.dumps(x, ensure_ascii=False) + "\n")
    print(f"{os.path.basename(chemin):24s} {len(choix):5d} fiches")
