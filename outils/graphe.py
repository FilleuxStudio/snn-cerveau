#!/usr/bin/env python3
"""Graphe de faits (v5) : extrait des triplets SUJET → RELATION → OBJET des réponses
des fiches d'ENTRAÎNEMENT (jamais des questions de test « hors »), puis génère les
jeux de test sémantiques.

Sorties (dans DOSSIER) :
  graphe.tsv                       sujet \\t relation \\t objet \\t phrase d'origine
  tests_semantique/tests.jsonl     {"type", "question", "attendu", "contient", "oui_non"}
    deduction      deux étapes : « De quel pays vient le constructeur de la Clio ? »
    verification   « Est-ce que Rome est la capitale de l'Italie ? » (vrai / faux)
    negation       « Est-ce que Paris n'est pas la capitale de l'Italie ? »
    synonymes      question connue, un mot remplacé par un synonyme (« produit » pour « fabrique »)

Usage : python3 outils/graphe.py [DOSSIER] [--max 60]
"""
import argparse, collections, glob, json, os, random, re

a = argparse.ArgumentParser()
a.add_argument("dossier", nargs="?", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "donnees"))
a.add_argument("--max", type=int, default=60)
o = a.parse_args()
random.seed(11)

DE = r"(?:de la |de l'|du |des |de |d')"
ART = r"(?:Le |La |L'|Les |le |la |l'|les )?"
CONTINENTS = "Afrique|Europe|Asie|Océanie|Amérique du Nord|Amérique du Sud|Antarctique|Amérique"
REGLES = [
    (rf"^La capitale {DE}(.+) est (.+)\.$", "capitale"),
    (rf"^La monnaie {DE}(.+) est {ART}(.+)\.$", "monnaie"),
    (rf"^{ART}(.+) se trouvent? en ({CONTINENTS})\.$", "continent"),
    (rf"^Le chef-lieu de la région (.+) est (.+)\.$", "chef-lieu"),
    (rf"^La préfecture {DE}(.+) est (.+)\.$", "préfecture"),
    (rf"^{ART}(.+) porte le numéro (.+)\.$", "numéro"),
    (rf"^Le symbole chimique {DE}(.+) est (.+)\.$", "symbole"),
    (rf"^Le numéro atomique {DE}(.+) est (\d+)\.$", "numéro atomique"),
    (rf"^(.+) vient {DE}(.+)\.$", "pays"),
    (r"^(.+) a été fondée? en (\d+)\.$", "fondation"),
    (r"^(.+) a été fondée? par (.+)\.$", "fondateur"),
    (r"^La (.+) est fabriquée par (.+)\.$", "constructeur"),
    (r"^La (.+) est un modèle automobile du constructeur (.+)\.$", "constructeur"),
    (r"^La (.+) est sortie en (\d+)\.$", "année"),
    (r"^« (.+) » a été réalisé par (.+)\.$", "réalisateur"),
    (r"^Le film « (.+) » est sorti en (\d+)\.$", "année"),
    (r"^« (.+) » a reçu (?:la |le |l')(.+)\.$", "prix"),
    (r"^« (.+) » a été écrit par (.+)\.$", "auteur"),
    (r"^« (.+) » est une œuvre de (.+)\.$", "peintre"),
    (r"^« (.+) » (?:a|ont) été peints? par (.+)\.$", "peintre"),
    (r"^Le langage (.+) a été créé par (.+)\.$", "créateur"),
    (r"^Le langage (.+) est apparu en (\d+)\.$", "année"),
    (r"^(.+) est développée? par (.+)\.$", "développeur"),
    (r"^(.+) est sortie? en (\d+)\.$", "année"),
    (rf"^{ART}(.+) mesure environ (\d+) kilomètres\.$", "longueur"),
    (rf"^{ART}(.+) se jette dans {ART}(.+)\.$", "embouchure"),
    (r"^(.+) culmine à environ (.+) mètres\.$", "altitude"),
    (r"^(.+) est née? en (\d+)\.$", "naissance"),
]
REGLES = [(re.compile(r), n) for r, n in REGLES]
REGION = re.compile(rf"^{ART}(.+) se trouvent? (?:en |dans les |dans le |à )(.+)\.$")
PAYS_MONT = re.compile(rf"^{ART}(.+) se trouve (?:en |au |aux |à )(.+?)(?: et (?:en |au |aux |à ).+)?\.$")

fiches = []
for p in sorted(glob.glob(os.path.join(o.dossier, "*.jsonl"))):
    for l in open(p, encoding="utf-8"):
        if l.strip():
            f = json.loads(l)
            if f.get("split") == "train" and "parent" not in f:
                fiches.append(f)

triplets, vus = [], set()
def ajouter(s, r, ob, phrase, question):
    s, ob = s.strip(), ob.strip()
    if not s or not ob or len(s) > 70 or len(ob) > 90 or (s, r) in vus:
        return
    vus.add((s, r))
    triplets.append((s, r, ob, phrase, question))

for f in fiches:
    rep = f["reponse"].strip()
    for rx, nom in REGLES:
        m = rx.match(rep)
        if m:
            ajouter(m.group(1), nom, m.group(2), rep, f["question"])
            break
    else:
        m = REGION.match(rep)
        if m and f["categorie"] == "france":
            ajouter(m.group(1), "région", m.group(2), rep, f["question"])
            continue
        m = PAYS_MONT.match(rep)
        if m and f["categorie"] == "géographie":
            ajouter(m.group(1), "pays", m.group(2), rep, f["question"])

with open(os.path.join(o.dossier, "graphe.tsv"), "w", encoding="utf-8") as fh:
    fh.write("# Graphe de faits extrait des fiches d'entraînement : sujet, relation, objet, phrase, question\n")
    for t in triplets:
        fh.write("\t".join(x.replace("\t", " ") for x in t) + "\n")
c = collections.Counter(t[1] for t in triplets)
print(f"✅ {len(triplets)} triplets → graphe.tsv  {dict(c.most_common())}")

# ---------------------------------------------------------------- tests
par = collections.defaultdict(dict)
for s, r, ob, *_ in triplets:
    par[r][s] = ob
def cle(x):
    return re.sub(r"^(le |la |l'|les )", "", x.lower())
tests = []
def test(t, q, attendu=None, contient=None, oui_non=None):
    tests.append({"type": t, "question": q, "attendu": attendu, "contient": contient, "oui_non": oui_non})

# Déduction en deux étapes
modeles = [(m, c) for m, c in par["constructeur"].items() if c in par["pays"] or c in par["fondateur"]]
random.shuffle(modeles)
n = 0
for m, cons in modeles:
    if cons in par["pays"] and n < o.max // 2:
        test("deduction", f"De quel pays vient le constructeur de la {m} ?", contient=par["pays"][cons]); n += 1
for m, cons in modeles[: o.max // 4]:
    if cons in par["fondateur"]:
        test("deduction", f"Qui a fondé le constructeur de la {m} ?", contient=par["fondateur"][cons].split(" et ")[0].split(", ")[0])
caps = {cle(p): v for p, v in par["capitale"].items()}
k = 0
for cons, pays in sorted(par["pays"].items(), key=lambda _: random.random()):
    if cle(pays) in caps and k < o.max // 3:
        test("deduction", f"Quelle est la capitale du pays d'origine de {cons} ?", contient=caps[cle(pays)]); k += 1
chefs = {cle(r): v for r, v in par["chef-lieu"].items()}
k = 0
for dep, reg in sorted(par["région"].items(), key=lambda _: random.random()):
    if cle(reg) in chefs and k < o.max // 3:
        test("deduction", f"Quel est le chef-lieu de la région où se trouve {dep} ?", contient=chefs[cle(reg)]); k += 1

# Vérification et négation
paires = list(par["capitale"].items()) + list(par["préfecture"].items())
random.shuffle(paires)
rel = {**{p: "capitale" for p in par["capitale"]}, **{p: "préfecture" for p in par["préfecture"]}}
autres = [v for _, v in paires]
DEF = lambda nom: "de " + nom
for (lieu, vrai) in paires[: o.max]:
    r = rel[lieu]
    faux = random.choice([x for x in autres if x != vrai])
    # retrouver la forme « de la France » dans la question d'origine
    q0 = next((t[4] for t in triplets if t[0] == lieu and t[1] == r), "")
    m = re.search(rf"{r} ({DE}.+?) \?$", q0)
    de = m.group(1) if m else f"de {lieu}"
    if random.random() < 0.5:
        test("verification", f"Est-ce que {vrai} est la {r} {de} ?", oui_non="oui", contient=vrai)
    else:
        test("verification", f"Est-ce que {faux} est la {r} {de} ?", oui_non="non", contient=vrai)
    if random.random() < 0.5:
        test("negation", f"Est-ce que {faux} n'est pas la {r} {de} ?", oui_non="oui", contient=vrai)
    else:
        test("negation", f"Est-ce que {vrai} n'est pas la {r} {de} ?", oui_non="non", contient=vrai)

# Synonymes : la question connue avec un mot remplacé (la réponse ne change pas)
SYN = [("fabrique", "produit"), ("Quel constructeur", "Quelle marque"), ("a fondé", "a créé"), ("a écrit", "a rédigé"),
       ("a réalisé", "a tourné"), ("Quelle est la capitale", "Quelle est la ville capitale"), ("vient", "est originaire"),
       ("En quelle année", "En quelle année exactement"), ("Que veut dire", "Que signifie"), ("Comment dit-on", "Comment on dit"),
       ("Quel est le numéro du département", "Quel numéro porte le département"), ("Qui a peint", "Qui est l'auteur du tableau"),
       ("Qu'est-ce que", "C'est quoi"), ("tu aimes", "tu apprécies"), ("Quelle est la préfecture", "Quel est le chef-lieu")]
syn = []
for f in fiches:
    for a_, b_ in SYN:
        if a_ in f["question"]:
            syn.append((f["question"].replace(a_, b_, 1), f["reponse"]))
            break
random.shuffle(syn)
for q, r in syn[: o.max]:
    test("synonymes", q, attendu=r)

os.makedirs(os.path.join(o.dossier, "tests_semantique"), exist_ok=True)
with open(os.path.join(o.dossier, "tests_semantique", "tests.jsonl"), "w", encoding="utf-8") as fh:
    for t in tests:
        fh.write(json.dumps(t, ensure_ascii=False) + "\n")
print(f"✅ {len(tests)} tests sémantiques → tests_semantique/tests.jsonl  {dict(collections.Counter(t['type'] for t in tests))}")
