#!/usr/bin/env python3
"""Extension du dictionnaire à partir des LEXÈMES Wikidata (CC0), mise en cache dans
outils/cache/dico_etendu.json :

  - définitions de tous les lexèmes français pourvus d'une glose française (premier sens) ;
  - traductions français → anglais et anglais → français (sens reliés au même élément, P5137) ;
  - synonymes (P5973) et antonymes (P5974).

Le fichier 35-dictionnaire.jsonl (mots fréquents des textes) reste prioritaire : l'assemblage
(outils/construire_dataset.py) ignore ici les mots qu'il définit déjà.
Usage : python3 outils/dictionnaire_etendu.py
"""
import collections, json, os, re, sys, unicodedata

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from dictionnaire import sparql  # noqa: E402

ICI = os.path.dirname(os.path.abspath(__file__))
CACHE = os.path.join(ICI, "cache")
CAT = {"Q1084": "nom", "Q24905": "verbe", "Q34698": "adjectif", "Q380057": "adverbe", "Q147276": "nom propre",
       "Q4833830": "préposition", "Q36484": "conjonction", "Q83034": "interjection", "Q36224": "pronom"}

def nfc(s):
    return unicodedata.normalize("NFC", s.replace("’", "'")).strip()

def mot_ok(m):
    return re.fullmatch(r"[a-zàâäéèêëîïôöùûüçœæ' -]{2,30}", m) is not None

def src(lex, p):
    return {"type": "wikidata-lexeme", "id": lex, "propriete": p, "url": f"https://www.wikidata.org/wiki/Lexeme:{lex}"}

def main():
    os.makedirs(CACHE, exist_ok=True)
    fiches = []
    def ajout(cat, q, r, var, source):
        fiches.append({"id": f"dicx-{len(fiches)+1:05d}", "categorie": cat, "question": q, "reponse": r,
                       "variantes": var, "source": source, "licence": "CC0",
                       "split": "hors" if len(fiches) % 40 == 39 else "train"})

    print("▶ définitions")
    lignes = sparql("""SELECT ?l ?lemme ?s ?gloss ?c WHERE { ?l dct:language wd:Q150 ; wikibase:lemma ?lemme ;
        wikibase:lexicalCategory ?c ; ontolex:sense ?s . ?s skos:definition ?gloss . FILTER(lang(?gloss)="fr") }""")
    meilleur = {}
    for x in lignes:
        lemme, gloss = nfc(x["lemme"]["value"]), nfc(x["gloss"]["value"]).rstrip(" .;")
        sid = x["s"]["value"].rsplit("/", 1)[-1]
        num = int(sid.rsplit("S", 1)[-1]) if re.search(r"-S\d+$", sid) else 99
        if mot_ok(lemme) and 4 <= len(gloss) <= 160 and (lemme not in meilleur or num < meilleur[lemme][0]):
            meilleur[lemme] = (num, gloss, CAT.get(x["c"]["value"].rsplit("/", 1)[-1], ""), sid)
    for lemme, (_, gloss, cat, sid) in sorted(meilleur.items()):
        nature = f" ({cat})" if cat else ""
        ajout("dictionnaire", f"Que veut dire « {lemme} » ?", f"« {lemme[0].upper() + lemme[1:]} »{nature} : {gloss}.",
              [f"C'est quoi « {lemme} » ?", f"Définition de {lemme} ?", f"Que signifie {lemme} ?"], src(sid.split("-")[0], "définition"))
    print(f"   {len(meilleur)} définitions")

    print("▶ traductions")
    # même nature grammaticale des deux côtés : évite « respectful » → « respect »
    lignes = sparql("""SELECT ?l ?fr ?en WHERE { ?l dct:language wd:Q150 ; wikibase:lemma ?fr ; wikibase:lexicalCategory ?c ;
        ontolex:sense ?s . ?s wdt:P5137 ?item . ?l2 dct:language wd:Q1860 ; wikibase:lemma ?en ; wikibase:lexicalCategory ?c ;
        ontolex:sense ?s2 . ?s2 wdt:P5137 ?item . }""")
    fr_en, en_fr, lex = collections.defaultdict(set), collections.defaultdict(set), {}
    for x in lignes:
        fr, en = nfc(x["fr"]["value"]), nfc(x["en"]["value"])
        if mot_ok(fr) and re.fullmatch(r"[a-z' -]{2,30}", en) and fr != en:
            fr_en[fr].add(en); en_fr[en].add(fr); lex[fr] = x["l"]["value"].rsplit("/", 1)[-1]
    n = 0
    for fr, ens in sorted(fr_en.items()):
        if len(ens) <= 3:
            liste = " ou ".join(f"« {e} »" for e in sorted(ens))
            ajout("anglais", f"Comment dit-on « {fr} » en anglais ?", f"En anglais, « {fr} » se dit {liste}.",
                  [f"« {fr} » en anglais ?", f"Traduis « {fr} » en anglais.", f"Quelle est la traduction de « {fr} » en anglais ?"],
                  src(lex[fr], "P5137"))
            n += 1
    for en, frs in sorted(en_fr.items()):
        if len(frs) <= 2 and en not in fr_en:
            liste = " ou ".join(f"« {f} »" for f in sorted(frs))
            ajout("anglais", f"Que veut dire « {en} » en français ?", f"« {en[0].upper() + en[1:]} » veut dire {liste} en français.",
                  [f"« {en} » en français ?", f"Traduis « {en} » en français.", f"Comment traduire « {en} » ?"],
                  src(lex[sorted(frs)[0]], "P5137"))
            n += 1
    print(f"   {n} traductions")

    for prop, nom, phrase in [("P5973", "synonymes", "un synonyme"), ("P5974", "antonymes", "le contraire")]:
        print(f"▶ {nom}")
        lignes = sparql(f"""SELECT ?l ?a ?b WHERE {{ ?l dct:language wd:Q150 ; wikibase:lemma ?a ; ontolex:sense ?s .
            ?s wdt:{prop} ?s2 . ?l2 ontolex:sense ?s2 ; wikibase:lemma ?b ; dct:language wd:Q150 . }}""")
        paires = collections.defaultdict(set)
        for x in lignes:
            a, b = nfc(x["a"]["value"]), nfc(x["b"]["value"])
            if mot_ok(a) and mot_ok(b) and a != b:
                paires[a].add(b); lex[a] = x["l"]["value"].rsplit("/", 1)[-1]
                if prop == "P5974" or True:
                    paires[b].add(a); lex.setdefault(b, lex[a])
        for a, bs in sorted(paires.items()):
            liste = ", ".join(f"« {b} »" for b in sorted(bs)[:4])
            if prop == "P5973":
                ajout("dictionnaire", f"Donne-moi un synonyme de « {a} ».", f"Un synonyme de « {a} » : {liste}.",
                      [f"Synonyme de {a} ?", f"Quel mot veut dire la même chose que « {a} » ?"], src(lex[a], prop))
            else:
                ajout("dictionnaire", f"Quel est le contraire de « {a} » ?", f"Le contraire de « {a} » : {liste}.",
                      [f"Contraire de {a} ?", f"Quel est l'antonyme de « {a} » ?"], src(lex[a], prop))
        print(f"   {len(paires)} mots")

    json.dump(fiches, open(os.path.join(CACHE, "dico_etendu.json"), "w", encoding="utf-8"), ensure_ascii=False)
    print(f"✅ {len(fiches)} fiches → cache/dico_etendu.json")

if __name__ == "__main__":
    main()
