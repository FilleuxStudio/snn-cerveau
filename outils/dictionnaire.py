#!/usr/bin/env python3
"""Génère donnees/35-dictionnaire.jsonl : définitions de mots courants.

Les mots sont choisis parmi les plus fréquents des textes de donnees/textes/
(et des données existantes) ; leurs définitions viennent des LEXÈMES de
Wikidata, publiés sous licence CC0.

Usage : python3 outils/dictionnaire.py [--nombre 600]
"""
import argparse, collections, glob, json, os, re, time, urllib.parse, urllib.request, unicodedata

ICI = os.path.dirname(os.path.abspath(__file__))
DONNEES = os.path.join(ICI, "..", "donnees")
AGENT = "snn-cerveau/0.3 (projet de recherche ; donnees CC0)"
# mots-outils sans intérêt pour un dictionnaire
VIDES = set("""le la les un une des de du d l et ou mais donc or ni car que qui quoi dont où ce cet cette ces
il elle ils elles on je tu nous vous me te se lui leur leurs y en ne pas plus moins très bien
mon ma mes ton ta tes son sa ses notre votre nos vos au aux par pour sur sous dans avec sans
est sont était étaient été être avoir avait a ont fait faire dit comme tout tous toute toutes
si alors aussi encore même autre autres quand puis peu trop là ici cela ça ceci celui celle
ceux celles quel quelle quels quelles sa son m s c n j t qu lorsque oui non""".split())

def sparql(q):
    url = "https://query.wikidata.org/sparql?" + urllib.parse.urlencode({"query": q, "format": "json"})
    for i in range(3):
        try:
            r = urllib.request.urlopen(urllib.request.Request(url, headers={"User-Agent": AGENT}), timeout=90)
            return json.load(r)["results"]["bindings"]
        except Exception as e:
            print(f"   ⚠️ {e}, nouvel essai")
            time.sleep(5 * (i + 1))
    return []

def main():
    a = argparse.ArgumentParser()
    a.add_argument("--nombre", type=int, default=600)
    o = a.parse_args()
    freq = collections.Counter()
    for f in glob.glob(os.path.join(DONNEES, "textes", "*.txt")):
        for m in re.findall(r"[a-zàâäéèêëîïôöùûüçœ]{4,}", open(f, encoding="utf-8").read().lower()):
            if m not in VIDES:
                freq[m] += 1
    candidats = [m for m, _ in freq.most_common(o.nombre * 3)]
    print(f"{len(candidats)} mots candidats (les plus fréquents des textes)")
    trouves = {}
    for i in range(0, len(candidats), 150):
        lot = candidats[i:i + 150]
        valeurs = " ".join(f'"{m}"@fr' for m in lot)
        lignes = sparql(f"""
SELECT ?lemme ?sens ?gloss ?cat WHERE {{
  VALUES ?lemme {{ {valeurs} }}
  ?l dct:language wd:Q150 ; wikibase:lemma ?lemme ; wikibase:lexicalCategory ?c ; ontolex:sense ?sens .
  ?sens skos:definition ?gloss . FILTER(lang(?gloss)="fr")
  ?c rdfs:label ?cat FILTER(lang(?cat)="fr")
}}""")
        for l in lignes:
            lemme, sens, gloss = l["lemme"]["value"], l["sens"]["value"], l["gloss"]["value"].strip()
            num = int(re.search(r"-S(\d+)$", sens).group(1)) if re.search(r"-S(\d+)$", sens) else 99
            if 3 <= len(gloss) <= 140 and (lemme not in trouves or num < trouves[lemme][0]):
                trouves[lemme] = (num, gloss, l["cat"]["value"], sens.rsplit("/", 1)[-1])
        time.sleep(1)
        if len(trouves) >= o.nombre:
            break
    fiches = []
    for m in candidats:
        if m not in trouves or len(fiches) >= o.nombre:
            continue
        _, gloss, cat, sid = trouves[m]
        gloss = unicodedata.normalize("NFC", gloss.replace("’", "'")).rstrip(" .;")
        fiches.append({
            "id": f"dico-{len(fiches)+1:04d}", "categorie": "dictionnaire",
            "question": f"Que veut dire « {m} » ?",
            "reponse": f"« {m.capitalize()} » ({cat}) : {gloss}.",
            "variantes": [f"C'est quoi « {m} » ?", f"Définition de {m} ?", f"Que signifie {m} ?"],
            "source": {"type": "wikidata-lexeme", "id": sid, "url": f"https://www.wikidata.org/wiki/Lexeme:{sid.split('-')[0]}"},
            "licence": "CC0",
            "split": "hors" if len(fiches) % 25 == 24 else "train",
        })
    with open(os.path.join(DONNEES, "35-dictionnaire.jsonl"), "w", encoding="utf-8") as fh:
        for f in fiches:
            fh.write(json.dumps(f, ensure_ascii=False) + "\n")
    print(f"✅ {len(fiches)} définitions → donnees/35-dictionnaire.jsonl")

if __name__ == "__main__":
    main()
