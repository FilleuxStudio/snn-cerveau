#!/usr/bin/env python3
"""Lexique grammatical du français pour la mémoire de discours (v4.5), depuis les
LEXÈMES Wikidata (CC0) : pour chaque forme écrite d'un nom ou d'un adjectif, sa
nature, son genre et son nombre.

Sortie : donnees/lexique.tsv   (forme \\t nature \\t genre \\t nombre \\t lemme)
  nature : nom | adj      genre : m | f | ?      nombre : s | p | ?

Usage : python3 outils/lexique.py
"""
import collections, os, sys, unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from dictionnaire import sparql  # noqa: E402

ICI = os.path.dirname(os.path.abspath(__file__))
SORTIE = os.path.join(ICI, "..", "donnees", "lexique.tsv")
MASC, FEM, SING, PLUR = "Q499327", "Q1775415", "Q110786", "Q146786"
NATURES = {"Q1084": "nom", "Q34698": "adj"}


def nfc(s):
    return unicodedata.normalize("NFC", s.replace("’", "'")).strip()


def qid(u):
    return u.rsplit("/", 1)[-1]


def main():
    entrees = {}
    for cat, nature in NATURES.items():
        print(f"▶ formes des {nature}s…")
        lignes = sparql(f"""
SELECT ?lemme ?rep ?genreL (GROUP_CONCAT(DISTINCT ?feat; separator="|") AS ?feats) WHERE {{
  ?l dct:language wd:Q150 ; wikibase:lexicalCategory wd:{cat} ; wikibase:lemma ?lemme ;
     ontolex:lexicalForm ?f . ?f ontolex:representation ?rep .
  OPTIONAL {{ ?f wikibase:grammaticalFeature ?feat }}
  OPTIONAL {{ ?l wdt:P5185 ?genreL }}
}} GROUP BY ?lemme ?rep ?genreL""")
        print(f"   {len(lignes)} formes")
        for x in lignes:
            forme, lemme = nfc(x["rep"]["value"]), nfc(x["lemme"]["value"])
            if " " in forme or not forme.replace("-", "").replace("'", "").isalpha():
                continue
            feats = {qid(f) for f in x.get("feats", {}).get("value", "").split("|") if f}
            gl = qid(x["genreL"]["value"]) if "genreL" in x else ""
            if MASC in feats and FEM in feats:
                genre = "?"
            elif FEM in feats or (gl == FEM and nature == "nom"):
                genre = "f"
            elif MASC in feats or (gl == MASC and nature == "nom"):
                genre = "m"
            else:
                genre = "?"
            nombre = "?" if (PLUR in feats and SING in feats) else ("p" if PLUR in feats else ("s" if SING in feats else "?"))
            cle = (forme.lower(), nature)
            e = entrees.setdefault(cle, [set(), set(), lemme])
            e[0].add(genre)
            e[1].add(nombre)
    os.makedirs(os.path.dirname(SORTIE), exist_ok=True)
    with open(SORTIE, "w", encoding="utf-8") as f:
        f.write("# Lexique grammatical (lexèmes Wikidata, CC0) : forme, nature, genre, nombre, lemme\n")
        for (forme, nature), (gs, ns, l) in sorted(entrees.items()):
            # forme commune aux deux genres (« rouge », « jeune ») ou aux deux nombres (« gris ») : « ? »
            g = next(iter(gs - {"?"})) if len(gs - {"?"}) == 1 else "?"
            n = next(iter(ns - {"?"})) if len(ns - {"?"}) == 1 else "?"
            f.write(f"{forme}\t{nature}\t{g}\t{n}\t{l}\n")
    c = collections.Counter(n for (_, n) in entrees)
    print(f"✅ {len(entrees)} formes ({c['nom']} noms, {c['adj']} adjectifs) → donnees/lexique.tsv")


if __name__ == "__main__":
    main()
