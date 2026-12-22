#!/usr/bin/env python3
"""Tableau avant/après à partir de deux bench/resume.json (sans puis avec conscience)."""
import json, sys

a, b = (json.load(open(p)) for p in sys.argv[1:3])
def pct(x): return f"{100*x:.1f} %"
def ligne(nom, va, vb, fmt=pct, mieux="haut"):
    d = vb - va
    sens = "✅" if (d > 0.005 if mieux == "haut" else d < -0.005) else ("⚠️" if (d < -0.005 if mieux == "haut" else d > 0.005) else "=")
    print(f"| {nom} | {fmt(va)} | {fmt(vb)} | {sens} |")

print(f"Cerveau : {a['neurones']} neurones, {a['synapses']} synapses, lecture {a['lecture']}, {a['souvenirs']} souvenirs, vocabulaire {a['vocabulaire']} mots.\n")
print("| Mesure | Sans conscience (v3) | Avec conscience (v4) | |")
print("|---|---|---|---|")
ligne("Mémorisation", a["memorisation"]["exactitude"], b["memorisation"]["exactitude"])
ligne("Généralisation (questions jamais vues)", a["generalisation"]["exactitude"], b["generalisation"]["exactitude"])
ligne("Généralisation : précision quand il répond", a["generalisation"]["precision"], b["generalisation"]["precision"])
ligne("Généralisation : F1 mots", a["generalisation"]["f1"], b["generalisation"]["f1"], fmt=lambda x: f"{x:.3f}")
ligne("Hors-connaissance : affirmations fausses", 1 - a["hors"]["exactitude"], 1 - b["hors"]["exactitude"], mieux="bas")
if "un_essai" in a and "un_essai" in b:
    ligne("Apprentissage en un essai", a["un_essai"], b["un_essai"])
    ligne("Rappel après sommeil", a["apres_sommeil"], b["apres_sommeil"])
    ligne("Oubli de l'ancien savoir (points)", a["oubli"], b["oubli"], mieux="bas")
ligne("Calibration : ECE toutes sources", a["ece_toutes"], b["ece_toutes"], fmt=lambda x: f"{x:.3f}", mieux="bas")
fa = lambda x: "—" if x < 0 else f"{x:.3f}"
print(f"| Métacognition : AUROC | {fa(a['auroc'])} | {fa(b['auroc'])} | |")
ligne("Latence moyenne (ms)", a["latence_ms"], b["latence_ms"], fmt=lambda x: f"{x:.0f}", mieux="bas")
if "reflexion" in b:
    r = b["reflexion"]
    print(f"\n**Réflexion (v4)** : {pct(r['part'])} des questions ont demandé réflexion ({r['cycles']:.2f} cycles en moyenne) ; "
          f"{r['resolues']} résolues par la réflexion, dont {r['justes']} justes. "
          f"Généralisation sans réflexion {pct(r['gen_sans'])} → avec {pct(b['generalisation']['exactitude'])} ; "
          f"affirmations fausses hors-connaissance {pct(r['faux_hors_sans'])} → {pct(1 - b['hors']['exactitude'])}.")
for nom, x in (("sans", a), ("avec", b)):
    if x.get("courbe"):
        c = " → ".join(f"{100*ok/n:.0f} %" for _, ok, n, _ in x["courbe"])
        print(f"\nCourbe d'apprentissage ({nom} conscience), consolidés par cycle de sommeil : {c} ({x['courbe'][-1][3]} jetons rejoués)")
