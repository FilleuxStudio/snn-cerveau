#!/usr/bin/env python3
"""Mesures de Leffy (v5) : courbes d'apprentissage, compréhension, raisonnement, coûts.

Fait naître plusieurs cerveaux sur des jeux de données de taille croissante (même graine,
même tissu), lance le banc d'essai sur chacun, puis trace :

  courbe_apprentissage.png  qualité selon la quantité de savoir appris
  sommeil.png               surprise par époque et consolidation par cycle (plus gros cerveau)
  semantique.png            avec / sans sémantique, par type de test
  couts.png                 temps de naissance, mémoire, temps de réponse, énergie
  mesures.md, mesures.json  tableau récapitulatif

Usage :
  python3 outils/mesures.py                                   # 3 tailles, petit tissu de test
  python3 outils/mesures.py --tailles 50,100,200,400 --options "--neurones 30000 --synapses 500 --lecture 8000"
Requiert matplotlib (pip install matplotlib).
"""
import argparse, json, os, resource, shutil, subprocess, sys, time

ICI = os.path.dirname(os.path.abspath(__file__))
RACINE = os.path.dirname(ICI)

a = argparse.ArgumentParser()
a.add_argument("--tailles", default="75,150,300", help="fiches d'entraînement par fichier, séparées par des virgules")
a.add_argument("--options", default="--neurones 30000 --synapses 500 --lecture 8000", help="options du cerveau")
a.add_argument("--sortie", default=os.path.join(RACINE, "mesures"))
a.add_argument("--binaire", default=os.path.join(RACINE, "target", "release", "snn-cerveau"))
a.add_argument("--reutiliser", action="store_true", help="ne relance pas les tailles déjà mesurées")
o = a.parse_args()

if not os.path.exists(o.binaire):
    subprocess.run(["cargo", "build", "--release", "--manifest-path", os.path.join(RACINE, "Cargo.toml")], check=True)
os.makedirs(o.sortie, exist_ok=True)
tailles = [int(x) for x in o.tailles.split(",")]
points = []

for n in tailles:
    dossier = os.path.join(o.sortie, f"n{n}")
    resume_chemin = os.path.join(dossier, "bench", "resume.json")
    if o.reutiliser and os.path.exists(resume_chemin):
        points.append(json.load(open(os.path.join(dossier, "point.json"))))
        print(f"↺ {n} fiches/fichier : déjà mesuré")
        continue
    shutil.rmtree(dossier, ignore_errors=True)
    don = os.path.join(dossier, "donnees")
    os.makedirs(don)
    subprocess.run([sys.executable, os.path.join(ICI, "sous_ensemble.py"), don, "--train", str(n), "--hors", "60"], check=True, stdout=subprocess.DEVNULL)
    for f in ("lexique.tsv", "synonymes.tsv"):
        if os.path.exists(os.path.join(RACINE, "donnees", f)):
            shutil.copy(os.path.join(RACINE, "donnees", f), don)
    if os.path.isdir(os.path.join(RACINE, "donnees", "textes")):
        shutil.copytree(os.path.join(RACINE, "donnees", "textes"), os.path.join(don, "textes"))
    subprocess.run([sys.executable, os.path.join(ICI, "graphe.py"), don, "--max", "40"], check=True, stdout=subprocess.DEVNULL)
    subprocess.run([sys.executable, os.path.join(ICI, "dialogues.py"), don, "--max", "20"], check=True, stdout=subprocess.DEVNULL)
    print(f"▶ {n} fiches par fichier : naissance + banc d'essai…", flush=True)
    t = time.time()
    with open(os.path.join(dossier, "journal.txt"), "w") as j:
        subprocess.run([o.binaire, "--reinit", *o.options.split(), "--bench-rapide", "--bench-max", "400"], cwd=dossier, stdout=j, stderr=subprocess.STDOUT, check=True)
    duree = time.time() - t
    ram = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / (1024 if sys.platform != "darwin" else 1024 * 1024)
    journal = open(os.path.join(dossier, "journal.txt"), encoding="utf-8", errors="replace").read().replace("\r", "\n")
    naissance = next((float(l.split("prêt en")[1].split("s")[0]) for l in journal.splitlines() if "prêt en" in l), duree)
    r = json.load(open(resume_chemin))
    sem = {x["type"]: x for x in r.get("semantique", [])}
    dlg = r.get("dialogues", [])
    def taux(t, cle="avec"):
        return sem[t][cle] / sem[t]["n"] if t in sem and sem[t]["n"] else None
    raisonnement = [sem[t] for t in ("deduction", "verification", "negation") if t in sem]
    p = {
        "fiches_par_fichier": n,
        "souvenirs": r["souvenirs"],
        "vocabulaire": r["vocabulaire"],
        "memorisation": r["memorisation"]["exactitude"],
        "generalisation": r["generalisation"]["exactitude"],
        "generalisation_sans_semantique": r.get("gen_sans_semantique"),
        "faux_hors": 1 - r["hors"]["exactitude"],
        "synonymes": taux("synonymes"),
        "synonymes_sans": taux("synonymes", "sans"),
        "raisonnement": sum(x["avec"] for x in raisonnement) / max(1, sum(x["n"] for x in raisonnement)) if raisonnement else None,
        "raisonnement_sans": sum(x["sans"] for x in raisonnement) / max(1, sum(x["n"] for x in raisonnement)) if raisonnement else None,
        "dialogues": sum(x["avec"] for x in dlg) / max(1, sum(x["n"] for x in dlg)) if dlg else None,
        "ece": r.get("ece_toutes"),
        "latence_ms": r["latence_ms"],
        "energie_uj": r["energie_snn_uj"],
        "energie_dense_uj": r["energie_dense_uj"],
        "naissance_s": naissance,
        "ram_max_mo": ram,
        "semantique": r.get("semantique", []),
        "pertes": r.get("pertes", []),
        "courbe": r.get("courbe", []),
    }
    json.dump(p, open(os.path.join(dossier, "point.json"), "w"), ensure_ascii=False)
    points.append(p)
    print(f"   ✓ {r['souvenirs']} souvenirs · mémorisation {p['memorisation']:.0%} · généralisation {p['generalisation']:.0%} · naissance {naissance:.0f} s")

json.dump(points, open(os.path.join(o.sortie, "mesures.json"), "w"), ensure_ascii=False, indent=1)

# ---------------------------------------------------------------- graphiques
try:
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
except ImportError:
    print("⚠️ matplotlib absent : pip install matplotlib (les mesures sont dans mesures.json)")
    sys.exit(0)

plt.rcParams.update({"figure.dpi": 130, "font.size": 10, "axes.spines.top": False, "axes.spines.right": False})
C = {"bleu": "#2a6fdb", "vert": "#1a9e5f", "orange": "#e8871e", "violet": "#7b4fd6", "rouge": "#d64545", "gris": "#6b7280"}
x = [p["souvenirs"] for p in points]

fig, ax = plt.subplots(figsize=(7.5, 4.5))
series = [("memorisation", "Mémorisation", C["bleu"]), ("generalisation", "Généralisation (questions jamais vues)", C["vert"]),
          ("synonymes", "Compréhension (synonymes)", C["violet"]), ("raisonnement", "Raisonnement (déduction, vérification, négation)", C["orange"]),
          ("dialogues", "Conversation (références)", C["gris"]), ("faux_hors", "Affirmations fausses (plus bas = mieux)", C["rouge"])]
for cle, nom, coul in series:
    y = [p[cle] for p in points]
    if all(v is not None for v in y):
        ax.plot(x, [100 * v for v in y], "o--" if cle == "memorisation" else "o-", label=nom, color=coul, lw=3.5 if cle == "memorisation" else 2, zorder=1 if cle == "memorisation" else 2)
ax.set_xlabel("Souvenirs appris")
ax.set_ylabel("%")
ax.set_ylim(0, 105)
ax.set_title("Courbe d'apprentissage de Leffy (v5)")
ax.legend(fontsize=8, loc="center right")
ax.grid(alpha=0.25)
fig.tight_layout()
fig.savefig(os.path.join(o.sortie, "courbe_apprentissage.png"))

grand = points[-1]
fig, (a1, a2) = plt.subplots(1, 2, figsize=(10, 3.8))
if grand["pertes"]:
    ys = [p[2] for p in grand["pertes"]]
    a1.plot(range(1, len(ys) + 1), ys, "o-", color=C["bleu"], lw=2)
    cycle = 1
    for i, p in enumerate(grand["pertes"]):
        if p[0] != cycle:
            a1.axvline(i + 0.5, color=C["gris"], ls="--", lw=1)
            cycle = p[0]
    a1.set_xlabel("Époque (les pointillés séparent les cycles de sommeil)")
    a1.set_ylabel("Surprise moyenne (entropie croisée)")
    a1.set_title("Sommeil : le cortex apprend")
if grand["courbe"]:
    a2.bar([f"cycle {c[0]}" for c in grand["courbe"]], [100 * c[1] / c[2] for c in grand["courbe"]], color=C["vert"])
    a2.set_ylim(0, 105)
    a2.set_ylabel("% de souvenirs consolidés dans le cortex")
    a2.set_title("Consolidation par cycle")
fig.tight_layout()
fig.savefig(os.path.join(o.sortie, "sommeil.png"))

if grand["semantique"]:
    noms = {"synonymes": "Synonymes", "deduction": "Déduction\n(2 étapes)", "verification": "Vérification\n(oui / non)", "negation": "Négation"}
    t = [s for s in grand["semantique"] if s["type"] in noms]
    fig, ax = plt.subplots(figsize=(7.5, 4))
    pos = range(len(t))
    ax.bar([i - 0.2 for i in pos], [100 * s["sans"] / s["n"] for s in t], 0.4, label="sans sémantique (v4.5)", color=C["gris"])
    ax.bar([i + 0.2 for i in pos], [100 * s["avec"] / s["n"] for s in t], 0.4, label="avec sémantique (v5)", color=C["violet"])
    if grand.get("generalisation_sans_semantique") is not None:
        k = len(t)
        ax.bar([k - 0.2], [100 * grand["generalisation_sans_semantique"]], 0.4, color=C["gris"])
        ax.bar([k + 0.2], [100 * grand["generalisation"]], 0.4, color=C["violet"])
        etiquettes = [noms[s["type"]] for s in t] + ["Généralisation"]
    else:
        etiquettes = [noms[s["type"]] for s in t]
    ax.set_xticks(range(len(etiquettes)))
    ax.set_xticklabels(etiquettes)
    ax.set_ylim(0, 105)
    ax.set_ylabel("% de bonnes réponses")
    ax.set_title(f"Compréhension et raisonnement ({grand['souvenirs']} souvenirs)")
    ax.legend(loc="upper center", bbox_to_anchor=(0.5, -0.18), ncol=2, frameon=False)
    fig.tight_layout()
    fig.savefig(os.path.join(o.sortie, "semantique.png"))

fig, axs = plt.subplots(1, 4, figsize=(13, 3.2))
for ax, (cle, nom, coul) in zip(axs, [("naissance_s", "Naissance (s)", C["bleu"]), ("ram_max_mo", "RAM max (Mo)", C["orange"]),
                                      ("latence_ms", "Temps de réponse (ms)", C["vert"]), ("energie_uj", "Énergie / réponse (µJ, théorique)", C["violet"])]):
    ax.plot(x, [p[cle] for p in points], "o-", color=coul, lw=2)
    ax.set_title(nom, fontsize=9)
    ax.set_xlabel("Souvenirs")
    ax.grid(alpha=0.25)
fig.tight_layout()
fig.savefig(os.path.join(o.sortie, "couts.png"))

def pc(v):
    return "—" if v is None else f"{100 * v:.1f} %"
with open(os.path.join(o.sortie, "mesures.md"), "w", encoding="utf-8") as f:
    f.write(f"# Mesures de Leffy v5\n\nOptions : `{o.options}`\n\n")
    f.write("| Souvenirs | Mémorisation | Généralisation (sans → avec sémantique) | Synonymes (sans → avec) | Raisonnement (sans → avec) | Conversation | Affirmations fausses | Naissance | RAM max | Réponse | Énergie / réponse |\n")
    f.write("|---|---|---|---|---|---|---|---|---|---|---|\n")
    for p in points:
        f.write(f"| {p['souvenirs']} | {pc(p['memorisation'])} | {pc(p['generalisation_sans_semantique'])} → {pc(p['generalisation'])} | "
                f"{pc(p['synonymes_sans'])} → {pc(p['synonymes'])} | {pc(p['raisonnement_sans'])} → {pc(p['raisonnement'])} | {pc(p['dialogues'])} | "
                f"{pc(p['faux_hors'])} | {p['naissance_s']:.0f} s | {p['ram_max_mo']:.0f} Mo | {p['latence_ms']:.0f} ms | "
                f"{p['energie_uj']:.1f} µJ ({p['energie_dense_uj'] / max(p['energie_uj'], 1e-9):.0f}× moins qu'un réseau dense) |\n")
    f.write("\n![Courbe d'apprentissage](courbe_apprentissage.png)\n\n![Sommeil](sommeil.png)\n\n![Sémantique](semantique.png)\n\n![Coûts](couts.png)\n")
print(f"✅ graphiques et tableau dans {o.sortie}/")
