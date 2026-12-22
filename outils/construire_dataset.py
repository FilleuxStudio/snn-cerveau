#!/usr/bin/env python3
"""Assemble les 7 fichiers de donnees/ à une taille cible (2 Mo par défaut).

Étapes :
  1. fiches de base : rédigées (generer_donnees.py), Wikidata (wikidata.py, wikidata_themes.py)
     et dictionnaire (dictionnaire.py, dictionnaire_etendu.py) — lues depuis donnees/ et outils/cache/ ;
  2. dédoublonnage GLOBAL sur la question perçue (même normalisation que le tokeniseur Rust) :
     le premier fichier (00 → 35) gagne ;
  3. complément jusqu'à la taille cible par des REFORMULATIONS des questions d'entraînement
     (« dis-moi, … », « Leffy, … », « … stp »). Elles portent un champ "parent".

Garanties :
  - les variantes (test de généralisation) et les questions hors/piège ne sont jamais reformulées,
    et aucune reformulation ne tombe sur leur forme perçue → pas de fuite vers le banc d'essai ;
  - une reformulation garde exactement la réponse de sa fiche parente.

Usage : python3 outils/construire_dataset.py [--taille-mo 2.0] [--sans-reformulations]
"""
import argparse, hashlib, json, os, re, unicodedata

ICI = os.path.dirname(os.path.abspath(__file__))
DONNEES = os.path.join(ICI, "..", "donnees")
CACHE = os.path.join(ICI, "cache")
NOM = "Leffy"

# ---------------------------------------------------------------- perception (copie de src/tokeniseur.rs)
ACC = str.maketrans({"à": "a", "â": "a", "ä": "a", "é": "e", "è": "e", "ê": "e", "ë": "e", "î": "i", "ï": "i",
                     "ô": "o", "ö": "o", "ù": "u", "û": "u", "ü": "u", "ç": "c", "ÿ": "y"})

def percevoir_phrase(t):
    t = t.replace("’", "'").replace("«", '"').replace("»", '"').replace("+", " plus ").replace("×", " fois ").replace("*", " fois ")
    mots, cour = [], ""
    for ch in t:
        if ch.isalnum() or ch == "-":
            cour += ch
        elif ch == "'":
            mots.append(cour + ch); cour = ""
        else:
            if cour:
                mots.append(cour); cour = ""
    if cour:
        mots.append(cour)
    sortie = []
    for m in mots:
        for x in m.split("-"):
            x = x.lower().translate(ACC).replace("œ", "oe").replace("æ", "ae")
            x = "".join(c for c in x if c.isalnum() or c == "-")
            if x:
                sortie.append(x)
    return " ".join(sortie)

def nfc(s):
    return unicodedata.normalize("NFC", s)

def taille(f):
    return len(json.dumps(f, ensure_ascii=False).encode("utf-8")) + 1

def lire_jsonl(chemin):
    if not os.path.exists(chemin):
        return []
    return [json.loads(l) for l in open(chemin, encoding="utf-8") if l.strip()]

def lire_cache(nom):
    c = os.path.join(CACHE, nom)
    return json.load(open(c, encoding="utf-8")) if os.path.exists(c) else []

# ---------------------------------------------------------------- reformulations
# Préfixes et suffixes de QUESTIONS (sens inchangé)
PQ = ["dis-moi, {q}", "dis-moi {q}", "au fait, {q}", "question : {q}", "petite question : {q}", "une question : {q}",
      "je me demandais : {q}", "j'aimerais savoir : {q}", "tu peux me dire : {q}", "{N}, {q}", "dis {N}, {q}",
      "hé {N}, {q}", "salut {N}, {q}", "bonjour, {q}", "coucou, {q}", "excuse-moi, {q}", "dis donc, {q}",
      "alors, {q}", "et sinon, {q}", "rapidement : {q}", "sais-tu : {q}", "j'ai une question : {q}",
      "je voudrais savoir : {q}", "aide-moi : {q}", "bonsoir, {q}", "salut, {q}", "ok, {q}", "{N} : {q}",
      "dis-moi {N}, {q}", "une petite question {N} : {q}"]
SQ = ["{q}", "{s} stp ?", "{s} s'il te plaît ?", "{s}, tu sais ?", "{s} {N} ?", "{s}, merci !"]
SQ_INTERRO = ["{s} déjà ?"]      # seulement pour les questions qui commencent par un mot interrogatif
# Préfixes et suffixes d'AFFIRMATIONS (conversation)
PA = ["{N}, {q}", "eh {N}, {q}", "tu sais, {q}", "écoute, {q}", "bon, {q}", "bah {q}", "franchement, {q}",
      "en fait, {q}", "hé, {q}", "dis donc, {q}", "ok {N}, {q}", "alors, {q}", "bon ben {q}", "oh, {q}", "tiens, {q}",
      "{N} : {q}", "ah, {q}", "voilà, {q}", "euh, {q}", "honnêtement, {q}"]
SA = ["{q}", "{s} !", "{s} {N}", "{s} haha", "{s}, voilà", "{s} quoi", "{s} !!", "{s}, tu vois"]
INTERRO = {"qui", "que", "quel", "quelle", "quels", "quelles", "quoi", "comment", "combien", "où", "quand", "pourquoi", "qu'est-ce"}

MINUSCULES = set()   # mots vus en minuscule au milieu d'une phrase : ce ne sont pas des noms propres

def apprendre_minuscules(fiches):
    for f in fiches:
        for t in (f["question"], f["reponse"]):
            for m in re.findall(r"(?<=[ '’])([a-zàâäéèêëîïôöùûüçœ]+)", t):
                MINUSCULES.add(m)

def debut_minuscule(q):
    """Met la première lettre en minuscule, sauf pour un nom propre (Quito, Leffy, iPhone…)."""
    premier = re.split(r"[ ,'’-]", q, maxsplit=1)[0]
    if premier and premier[0].isupper() and premier.lower() in MINUSCULES and not any(c.isupper() for c in premier[1:]):
        return q[0].lower() + q[1:]
    return q

def reformulations(f, est_question):
    q = f["question"].strip()
    base = debut_minuscule(q)
    s = base.rstrip(" ?!.").rstrip()
    premier = re.split(r"[ ,-]", base.lower(), maxsplit=1)[0].replace("’", "'")
    pre, suf = (PQ, SQ + (SQ_INTERRO if premier in INTERRO else [])) if est_question else (PA, SA)
    cands = []
    for p in pre:
        for x in suf:
            if "{N}" in p and "{N}" in x or NOM in base and ("{N}" in p or "{N}" in x):
                continue      # pas deux fois « Leffy » dans la même phrase
            corps = x.format(q=base, s=s, N=NOM)
            cands.append(p.format(q=corps, N=NOM))
    for x in suf[1:]:
        cands.append(x.format(q=base, s=s, N=NOM))
    # ordre déterministe mais mélangé, propre à chaque fiche
    cands.sort(key=lambda c: hashlib.md5((f["id"] + c).encode()).hexdigest())
    for c in cands:
        c = c[0].upper() + c[1:]
        c = re.sub(r"\s+", " ", c).replace(" ,", ",")
        yield nfc(c)

# ---------------------------------------------------------------- assemblage
def main():
    a = argparse.ArgumentParser()
    a.add_argument("--taille-mo", type=float, default=2.0)
    a.add_argument("--sans-reformulations", action="store_true")
    o = a.parse_args()
    cible = int(o.taille_mo * 1_000_000)

    # 1. fiches de base (les fichiers rédigés viennent d'être produits par generer_donnees.py)
    wd_existant = lire_jsonl(os.path.join(DONNEES, "30-wikidata.jsonl"))
    wd_existant = [f for f in wd_existant if "parent" not in f]
    dico_existant = [f for f in lire_jsonl(os.path.join(DONNEES, "35-dictionnaire.jsonl")) if "parent" not in f and not f["id"].startswith("dicx-")]
    culture_t = lire_cache("theme_culture.json")
    # dictionnaire étendu : synonymes/antonymes d'abord, puis définitions et traductions entrelacées
    # dans un ordre mélangé (si on rogne, on garde un échantillon de tout l'alphabet)
    dx = lire_cache("dico_etendu.json")
    melange = lambda L: sorted(L, key=lambda f: hashlib.md5(f["id"].encode()).hexdigest())
    syn = [f for f in dx if f["question"].startswith(("Donne-moi un synonyme", "Quel est le contraire"))]
    defs = melange([f for f in dx if f["question"].startswith("Que veut dire") and "en français" not in f["question"]])
    fr_en = melange([f for f in dx if f["question"].startswith("Comment dit-on")])
    en_fr = melange([f for f in dx if "en français" in f["question"]])
    dico_x = syn + [f for trio in zip(defs, fr_en[:len(defs)], en_fr[:len(defs)]) for f in trio]
    fichiers = [
        ("00-persona.jsonl", [f for f in lire_jsonl(os.path.join(DONNEES, "00-persona.jsonl")) if "parent" not in f], True),
        ("10-conversation.jsonl", [f for f in lire_jsonl(os.path.join(DONNEES, "10-conversation.jsonl")) if "parent" not in f], True),
        ("15-moteurs.jsonl", [f for f in lire_jsonl(os.path.join(DONNEES, "15-moteurs.jsonl")) if "parent" not in f and not f["id"].startswith("wdm-")] + lire_cache("theme_moteurs.json"), True),
        ("20-culture.jsonl", [f for f in lire_jsonl(os.path.join(DONNEES, "20-culture.jsonl")) if "parent" not in f and not f["id"].startswith("wdc-")]
                             + [f for f in culture_t if f["categorie"] in ("france", "cinéma")], True),
        ("25-informatique.jsonl", [f for f in lire_jsonl(os.path.join(DONNEES, "25-informatique.jsonl")) if "parent" not in f and not f["id"].startswith("wdi-")] + lire_cache("theme_informatique.json"), True),
        ("30-wikidata.jsonl", [f for f in wd_existant if not f["id"].startswith("wdc-")] + [f for f in culture_t if f["categorie"] == "géographie"], True),
        ("35-dictionnaire.jsonl", dico_existant + dico_x, False),
    ]

    apprendre_minuscules(f for _, fs, _ in fichiers for f in fs)

    # 2. clés protégées (variantes, hors, pièges) et dédoublonnage global
    protegees, prises = set(), set()
    for _, fs, _ in fichiers:
        for f in fs:
            for v in f.get("variantes", []):
                protegees.add(percevoir_phrase(v))
            if f["split"] != "train":
                protegees.add(percevoir_phrase(f["question"]))
    sorties = []
    for nom, fs, _ in fichiers:
        garde = []
        for f in fs:
            k = percevoir_phrase(f["question"])
            if not k or k in prises:
                continue
            if f["split"] == "train" and k in protegees:
                continue      # identique à une variante ou à une question de test : fausserait le banc d'essai
            prises.add(k)
            garde.append(f)
        sorties.append(garde)
    # 3. taille cible : on rogne ce qui dépasse (fin de fichier = sources les moins prioritaires),
    #    puis on complète par des reformulations, une par fiche et par tour
    print(f"Cible : {cible/1e6:.2f} Mo par fichier\n")
    total = 0
    for (nom, _, reformulable), fs in zip(fichiers, sorties):
        t = sum(taille(f) for f in fs)
        while t > cible and fs:
            t -= taille(fs.pop())
        n_base = len(fs)
        ajout = []
        if reformulable and not o.sans_reformulations:
            anglais = {"what", "what's", "how", "where", "do", "can", "are", "nice", "see", "good", "goodbye", "thank", "thanks", "i'm", "hello", "bye"}
            sources = [f for f in fs if f["split"] == "train" and f["question"].split()[0].lower().strip("?,!") not in anglais]
            gens = {f["id"]: reformulations(f, f["question"].rstrip().endswith("?")) for f in sources}
            numero = {f["id"]: 0 for f in sources}
            while t < cible and gens:
                progres = False
                for f in sources:
                    if t >= cible:
                        break
                    g = gens.get(f["id"])
                    if g is None:
                        continue
                    for cand in g:
                        k = percevoir_phrase(cand)
                        if k in prises or k in protegees:
                            continue
                        prises.add(k)
                        numero[f["id"]] += 1
                        r = {"id": f"{f['id']}-r{numero[f['id']]:02d}", "categorie": f["categorie"], "question": cand,
                             "reponse": f["reponse"], "variantes": [], "source": f["source"], "licence": f["licence"],
                             "split": "train", "parent": f["id"]}
                        ajout.append(r); t += taille(r); progres = True
                        break
                    else:
                        del gens[f["id"]]
                if not progres:
                    break
        fs.extend(ajout)
        with open(os.path.join(DONNEES, nom), "w", encoding="utf-8") as fh:
            for f in fs:
                fh.write(json.dumps(f, ensure_ascii=False) + "\n")
        reel = os.path.getsize(os.path.join(DONNEES, nom))
        total += reel
        n = {s: sum(1 for f in fs if f["split"] == s) for s in ("train", "hors", "piege")}
        print(f"{nom:24s} {reel/1e6:5.2f} Mo · {n_base:6d} fiches de base + {len(ajout):6d} reformulations "
              f"· {n['hors']:4d} hors · {n['piege']:3d} pièges")
    print(f"\nTotal : {total/1e6:.1f} Mo")

if __name__ == "__main__":
    main()
