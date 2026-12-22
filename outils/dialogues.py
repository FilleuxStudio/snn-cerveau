#!/usr/bin/env python3
"""Génère des DIALOGUES de test (plusieurs tours) pour mesurer la mémoire de discours,
à partir des fiches d'entraînement d'un dossier de données.

Sortie : DOSSIER/dialogues/dialogues.jsonl, une ligne par dialogue :
  {"id", "type", "tours": [...], "attendu_question": "...", "attendu_reponse": "...", "contient": "..."}

Types :
  possessif   « Parle-moi de l'Italie. » → « Quelle est sa capitale ? »
  complement  « Parlons de Porsche. »    → « Qui l'a fondé ? »
  ellipse     « Quelle est la capitale de l'Italie ? » → « Et de l'Espagne ? »
  interlocuteur  « J'ai une voiture rouge. » → « De quelle couleur est ma voiture ? »
Un tour neutre est parfois intercalé (le sujet doit survivre à la fuite de saillance).

Usage : python3 outils/dialogues.py [DOSSIER] [--max 60]
"""
import argparse, glob, json, os, random, re

a = argparse.ArgumentParser()
a.add_argument("dossier", nargs="?", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "donnees"))
a.add_argument("--max", type=int, default=60, help="dialogues maximum par type")
o = a.parse_args()
random.seed(7)

fiches = []
for p in sorted(glob.glob(os.path.join(o.dossier, "*.jsonl"))):
    for l in open(p, encoding="utf-8"):
        if l.strip():
            f = json.loads(l)
            if f.get("split") == "train" and "parent" not in f:
                fiches.append(f)

NEUTRES = ["D'accord.", "Intéressant.", "Je vois.", "Ok, merci."]
dialogues = []


def ajouter(type_, tours, q=None, r=None, contient=None, neutre=False):
    if neutre:
        tours = tours[:-1] + [random.choice(NEUTRES)] + tours[-1:]
    dialogues.append({"id": f"dlg-{len(dialogues)+1:04d}", "type": type_, "tours": tours,
                      "attendu_question": q, "attendu_reponse": r, "contient": contient})


# Possessifs : capitale, préfecture
MOD = [
    (re.compile(r"^Quelle est la capitale (de la |de l'|du |des |de |d')(.+) \?$"), "capitale"),
    (re.compile(r"^Quelle est la préfecture (de la |de l'|du |des |de |d')(.+) \?$"), "préfecture"),
]
groupes = {}
n = 0
for f in fiches:
    for rx, nom in MOD:
        m = rx.match(f["question"])
        if not m:
            continue
        prep, x = m.groups()
        groupes.setdefault(nom, []).append((f, prep, x))
for nom, liste in groupes.items():
    random.shuffle(liste)
    for k, (f, prep, x) in enumerate(liste[: o.max // 2]):
        poss = "leur" if prep == "des " else "sa"
        ajouter("possessif", [f"Parle-moi {prep}{x}.", f"Quelle est {poss} {nom} ?"], f["question"], f["reponse"], neutre=k % 3 == 2)

# Compléments : « Qui l'a fondé ? », « Qui l'a écrit ? »…
COMP = [
    (re.compile(r"^Qui a fondé (.+) \?$"), "Parlons de {x}.", "Qui l'a fondé ?"),
    (re.compile(r"^Qui a écrit (« .+ ») \?$"), "Je lis {x}.", "Qui l'a écrit ?"),
    (re.compile(r"^Qui a réalisé (« .+ ») \?$"), "J'ai vu {x}.", "Qui l'a réalisé ?"),
    (re.compile(r"^Qui a peint (« .+ ») \?$"), "J'admire {x}.", "Qui l'a peint ?"),
]
comp = []
for f in fiches:
    for rx, t1, t2 in COMP:
        m = rx.match(f["question"])
        if m:
            comp.append((f, t1.format(x=m.group(1)), t2))
random.shuffle(comp)
for k, (f, t1, t2) in enumerate(comp[: o.max]):
    ajouter("complement", [t1, t2], f["question"], f["reponse"], neutre=k % 3 == 2)

# Ellipses : deux questions de même forme
ELL = [
    re.compile(r"^(Quelle est la capitale )(de la |de l'|du |des |de |d')(.+)( \?)$"),
    re.compile(r"^(Quelle est la préfecture )(de la |de l'|du |des |de |d')(.+)( \?)$"),
    re.compile(r"^(Qui a écrit )()(« .+ »)( \?)$"),
    re.compile(r"^(Qui a fondé )()(.+)( \?)$"),
    re.compile(r"^(Qui a réalisé )()(« .+ »)( \?)$"),
]
ell = {}
for f in fiches:
    for i, rx in enumerate(ELL):
        m = rx.match(f["question"])
        if m:
            ell.setdefault(i, []).append((f, m.group(2), m.group(3)))
paires = []
for i, liste in ell.items():
    random.shuffle(liste)
    for (f1, _, _), (f2, p2, x2) in zip(liste[0::2], liste[1::2]):
        paires.append((f1, f2, p2, x2))
random.shuffle(paires)
for f1, f2, p2, x2 in paires[: o.max]:
    ajouter("ellipse", [f1["question"], f"Et {p2}{x2} ?"], f2["question"], f2["reponse"])

# Interlocuteur : ce que la personne dit d'elle
PRENOMS = ["Camille", "Dimitri", "Inès", "Hugo", "Léa", "Nathan", "Sarah", "Lucas"]
VILLES = ["Nantes", "Lyon", "Grenoble", "Bordeaux", "Lille", "Rennes"]
COUL = ["rouge", "bleue", "verte", "noire", "blanche", "grise"]
OBJETS = [("une voiture", "ma voiture"), ("une moto", "ma moto"), ("un vélo", "mon vélo")]
ANIMAUX = [("Mon chien", "mon chien", "Rex"), ("Mon chat", "mon chat", "Félix"), ("Ma tortue", "ma tortue", "Caramel")]
COULEURS_PREF = ["le vert", "le bleu", "le rouge", "le violet"]
DISTRACTEUR = "Quelle est la capitale du Japon ?"
for k in range(o.max // 2):
    p, v, c = random.choice(PRENOMS), random.choice(VILLES), random.choice(COUL)
    obj, ref = random.choice(OBJETS)
    if obj.startswith("un "):
        c = {"bleue": "bleu", "verte": "vert", "noire": "noir", "blanche": "blanc", "grise": "gris"}.get(c, c)
    an, ref_an, nom_an = random.choice(ANIMAUX)
    cp = random.choice(COULEURS_PREF)
    ajouter("interlocuteur", [f"Je m'appelle {p}.", DISTRACTEUR, "Comment je m'appelle ?"], contient=p)
    ajouter("interlocuteur", [f"J'habite à {v}.", "Où est-ce que j'habite ?"], contient=v)
    ajouter("interlocuteur", [f"J'ai {obj} {c}.", f"De quelle couleur est {ref} ?"], contient=c)
    ajouter("interlocuteur", [f"{an} s'appelle {nom_an}.", f"Comment s'appelle {ref_an} ?"], contient=nom_an)
    ajouter("interlocuteur", [f"Ma couleur préférée est {cp}.", DISTRACTEUR, "Quelle est ma couleur préférée ?"], contient=cp.split()[-1])

os.makedirs(os.path.join(o.dossier, "dialogues"), exist_ok=True)
with open(os.path.join(o.dossier, "dialogues", "dialogues.jsonl"), "w", encoding="utf-8") as f:
    for d in dialogues:
        f.write(json.dumps(d, ensure_ascii=False) + "\n")
from collections import Counter
print(f"✅ {len(dialogues)} dialogues → {o.dossier}/dialogues/dialogues.jsonl  {dict(Counter(d['type'] for d in dialogues))}")
