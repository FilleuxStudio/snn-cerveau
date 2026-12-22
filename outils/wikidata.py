#!/usr/bin/env python3
"""Génère donnees/30-wikidata.jsonl à partir de Wikidata (licence CC0).

Faits extraits par requêtes SPARQL :
  - pays souverains : capitale (et l'inverse), continent, monnaie
  - éléments chimiques : symbole, numéro atomique
  - œuvres littéraires célèbres : auteur
  - tableaux célèbres : peintre
  - personnalités célèbres : année de naissance, description
  - grandes villes : pays

Chaque fiche garde sa source (identifiant Q et propriété P) pour la traçabilité.
Environ 4 % des faits sont mis de côté (split "hors") pour tester l'abstention
et l'apprentissage en un essai.

Usage : python3 outils/wikidata.py [--seuil-celebrite 60] [--sortie donnees/30-wikidata.jsonl]
Aucune dépendance (bibliothèque standard uniquement). Il faut un accès internet.
"""
import argparse, hashlib, json, os, re, sys, time, unicodedata, urllib.parse, urllib.request

POINT = "https://query.wikidata.org/sparql"
AGENT = "snn-cerveau/0.3 (projet de recherche ; generation de donnees CC0)"

def sparql(requete, essais=3):
    url = POINT + "?" + urllib.parse.urlencode({"query": requete, "format": "json"})
    for i in range(essais):
        try:
            req = urllib.request.Request(url, headers={"User-Agent": AGENT})
            with urllib.request.urlopen(req, timeout=120) as r:
                return json.load(r)["results"]["bindings"]
        except Exception as e:
            attente = 5 * (i + 1)
            print(f"   ⚠️ {e} — nouvel essai dans {attente} s", file=sys.stderr)
            time.sleep(attente)
    raise RuntimeError("Wikidata ne répond pas")

def v(ligne, cle):
    return ligne.get(cle, {}).get("value", "")

def qid(url):
    return url.rsplit("/", 1)[-1]

def nfc(s):
    return unicodedata.normalize("NFC", s.replace("’", "'").strip())

def maj(s):
    """Majuscule initiale, sauf pour les noms comme « iPhone », « eBay »."""
    if not s or (len(s) > 1 and s[1].isupper()):
        return s
    return s[:1].upper() + s[1:]

def hors(cle, taux=0.04):
    return int(hashlib.sha1(cle.encode()).hexdigest()[:8], 16) / 0xFFFFFFFF < taux

# ---------------- Articles français (pays) ----------------
SANS_ARTICLE = {"Cuba", "Madagascar", "Malte", "Chypre", "Haïti", "Singapour", "Israël", "Monaco", "Bahreïn", "Oman",
                "Sri Lanka", "Saint-Marin", "Sainte-Lucie", "Trinité-et-Tobago", "Antigua-et-Barbuda", "Nauru", "Tuvalu",
                "Kiribati", "Maurice", "Saint-Kitts-et-Nevis", "Saint-Vincent-et-les-Grenadines", "Taïwan", "Palaos",
                "Tonga", "Samoa", "Sao Tomé-et-Principe", "Djibouti", "Timor oriental", "Vanuatu", "Brunei"}
PLURIEL = {"États-Unis", "Pays-Bas", "Philippines", "Émirats arabes unis", "Comores", "Seychelles", "Maldives",
           "Bahamas", "Fidji", "Îles Marshall", "Îles Salomon", "États fédérés de Micronésie"}
MASC_E = {"Mexique", "Cambodge", "Mozambique", "Zimbabwe", "Belize", "Suriname", "Libéria", "Bélize", "Royaume-Uni"}
VOYELLES = "AEIOUYÉÈÊÎÔÂH"

CONSONNE = {"Honduras", "Hongrie", "Yémen"}

def formes(nom):
    """Renvoie (de, le, en) : « de la France », « la France », « en France »."""
    if nom in SANS_ARTICLE:
        de = ("d'" if nom[0] in VOYELLES else "de ") + nom
        return de, nom, "à " + nom
    if nom in PLURIEL:
        return "des " + nom, "les " + nom, "aux " + nom
    voy = nom[0] in VOYELLES and nom not in CONSONNE   # h aspiré : « la Hongrie », « le Yémen »
    premier = re.split(r"[ -]", nom)[0]          # « Corée du Sud », « Guinée-Bissau »
    fem = premier.endswith("e") and nom not in MASC_E and premier not in MASC_E
    if voy:
        return "de l'" + nom, "l'" + nom, "en " + nom
    if fem:
        return "de la " + nom, "la " + nom, "en " + nom
    return "du " + nom, "le " + nom, "au " + nom

def de_elt(nom):
    return ("de l'" if nom[0].upper() in VOYELLES else "du ") + nom

FEM_MONNAIE = {"livre", "roupie", "couronne", "hryvnia", "gourde", "dobra", "roupiah"}
def article_monnaie(m):
    premier = m.split()[0].lower()
    if premier in FEM_MONNAIE:
        return ("l'" if m[0].upper() in VOYELLES else "la ") + m
    return ("l'" if m[0].upper() in VOYELLES else "le ") + m

FICHES = []
def ajouter(cat, q, r, variantes, source, cle):
    FICHES.append({"id": f"wd-{len(FICHES)+1:05d}", "categorie": cat, "question": maj(nfc(q)), "reponse": maj(nfc(r)),
                   "variantes": [maj(nfc(x)) for x in variantes], "source": source, "licence": "CC0",
                   "split": "hors" if hors(cle) else "train"})

def src(q, p):
    return {"type": "wikidata", "id": q, "propriete": p, "url": f"https://www.wikidata.org/wiki/{q}"}

# ---------------- Requêtes ----------------
def pays():
    print("▶ pays souverains…")
    lignes = sparql("""
SELECT ?pays ?nom (GROUP_CONCAT(DISTINCT ?capL; separator="|") AS ?caps)
       (GROUP_CONCAT(DISTINCT ?contL; separator="|") AS ?conts)
       (GROUP_CONCAT(DISTINCT ?monL; separator="|") AS ?mons) WHERE {
  ?pays wdt:P31 wd:Q3624078 . FILTER NOT EXISTS { ?pays wdt:P576 ?fin }
  ?pays rdfs:label ?nom FILTER(lang(?nom)="fr")
  OPTIONAL { ?pays wdt:P36 ?cap . ?cap rdfs:label ?capL FILTER(lang(?capL)="fr") }
  OPTIONAL { ?pays wdt:P30 ?cont . ?cont rdfs:label ?contL FILTER(lang(?contL)="fr") }
  OPTIONAL { ?pays wdt:P38 ?mon . ?mon rdfs:label ?monL FILTER(lang(?monL)="fr") }
} GROUP BY ?pays ?nom""")
    n = 0
    for l in lignes:
        nom, q = v(l, "nom"), qid(v(l, "pays"))
        if not nom or "république" in nom.lower() and len(nom.split()) > 3:
            continue
        de, le, en = formes(nom)
        pl = nom in PLURIEL
        caps = [c for c in v(l, "caps").split("|") if c]
        if len(caps) == 2 and "Palestine" in nom:
            caps = []                    # statut contesté : on ne tranche pas
        if 1 <= len(caps) <= 2:
            r = (f"la capitale {de} est {caps[0]}." if len(caps) == 1 else f"{le[:1].upper()}{le[1:]} a deux capitales : {caps[0]} et {caps[1]}.")
            ajouter("géographie", f"quelle est la capitale {de} ?", r,
                    [f"capitale {de} ?", f"quelle ville est la capitale {de} ?", f"{le} a pour capitale quelle ville ?"], src(q, "P36"), "cap" + q)
            if len(caps) == 1:
                ajouter("géographie", f"{caps[0]} est la capitale de quel pays ?", f"{caps[0]} est la capitale {de}.",
                        [f"de quel pays {caps[0]} est-elle la capitale ?"], src(q, "P36"), "capinv" + q)
        conts = [c for c in v(l, "conts").split("|") if c and c != "Antarctique"]
        if 1 <= len(conts) <= 2:
            lieu = " et ".join("en " + c for c in conts)
            verbe = "se trouvent" if pl else "se trouve"
            ajouter("géographie", f"sur quel continent {verbe} {le} ?", f"{le} {verbe} {lieu}.",
                    [f"{le} est sur quel continent ?", f"continent {de} ?"], src(q, "P30"), "cont" + q)
        mons = [m for m in v(l, "mons").split("|") if m]
        if len(mons) == 1:
            ajouter("géographie", f"quelle est la monnaie {de} ?", f"la monnaie {de} est {article_monnaie(mons[0])}.",
                    [f"monnaie {de} ?", f"quelle est la devise {de} ?"], src(q, "P38"), "mon" + q)
        n += 1
    print(f"   {n} pays")

def elements():
    print("▶ éléments chimiques…")
    lignes = sparql("""
SELECT ?el ?nom ?sym ?num WHERE {
  ?el wdt:P31 wd:Q11344 ; wdt:P246 ?sym ; wdt:P1086 ?num .
  ?el rdfs:label ?nom FILTER(lang(?nom)="fr")
} ORDER BY xsd:integer(?num)""")
    vus = set()
    for l in lignes:
        nom, sym, num, q = v(l, "nom"), v(l, "sym"), v(l, "num"), qid(v(l, "el"))
        if q in vus or not nom or not num.isdigit() or int(num) > 118 or num in vus:
            continue
        vus.add(q); vus.add(num)
        d = de_elt(nom)
        ajouter("sciences", f"quel est le symbole chimique {d} ?", f"le symbole chimique {d} est {sym}.",
                [f"symbole chimique {d} ?", f"quel est le symbole {d} ?"], src(q, "P246"), "sym" + q)
        ajouter("sciences", f"quel est le numéro atomique {d} ?", f"le numéro atomique {d} est {num}.",
                [f"numéro atomique {d} ?"], src(q, "P1086"), "num" + q)
        ajouter("sciences", f"quel élément a pour symbole {sym} ?", f"{sym} est le symbole {d}.",
                [f"quel élément chimique a le symbole {sym} ?"], src(q, "P246"), "syminv" + q)
    print(f"   {len(vus) // 2} éléments")

TYPES_LIVRES = "wd:Q7725634 wd:Q8261 wd:Q25379 wd:Q571 wd:Q5185279 wd:Q49084 wd:Q47461344 wd:Q1279564 wd:Q149537"

def oeuvres(seuil):
    """Œuvres notables (P800) d'auteurs reconnus : prix Nobel de littérature,
    Académie française, écrivains français et anglophones célèbres."""
    print("▶ œuvres littéraires…")
    groupes = {
        "Nobel de littérature": "?aut wdt:P166 wd:Q37922 .",
        "Académie française": "?aut wdt:P463 wd:Q161806 .",
        "écrivains français": f"?aut wdt:P27 wd:Q142 ; wdt:P106 wd:Q36180 ; wikibase:sitelinks ?sl . FILTER(?sl >= {seuil})",
        "écrivains anglophones": f"VALUES ?pays {{ wd:Q145 wd:Q30 wd:Q174193 }} ?aut wdt:P27 ?pays ; wdt:P106 wd:Q36180 ; wikibase:sitelinks ?sl . FILTER(?sl >= {seuil * 2})",
        "écrivains russes, allemands, espagnols, italiens": f"VALUES ?pays {{ wd:Q34266 wd:Q159 wd:Q183 wd:Q29 wd:Q38 }} ?aut wdt:P27 ?pays ; wdt:P106 wd:Q36180 ; wikibase:sitelinks ?sl . FILTER(?sl >= {seuil * 2})",
    }
    par_oeuvre = {}
    for nom, filtre in groupes.items():
        try:
            lignes = sparql(f"""
SELECT ?w ?titre ?autL WHERE {{
  {filtre}
  ?aut wdt:P800 ?w . ?w wdt:P31 ?type . VALUES ?type {{ {TYPES_LIVRES} }}
  ?w wikibase:sitelinks ?wsl . FILTER(?wsl >= {max(8, seuil // 5)})
  ?w rdfs:label ?titre FILTER(lang(?titre)="fr")
  ?aut rdfs:label ?autL FILTER(lang(?autL)="fr")
}}""")
        except RuntimeError:
            print(f"   ⚠️ groupe « {nom} » ignoré (délai dépassé)")
            continue
        for l in lignes:
            par_oeuvre.setdefault(qid(v(l, "w")), (maj(v(l, "titre")), set()))[1].add(v(l, "autL"))
        time.sleep(1)
    n = 0
    for q, (t, auts) in par_oeuvre.items():
        if not auts or len(auts) > 2 or re.search(r"[()\[\]]", t) or len(t) > 60:
            continue
        a = " et ".join(sorted(auts))
        ajouter("littérature", f"qui a écrit « {t} » ?", f"« {t} » a été écrit par {a}.",
                [f"qui est l'auteur de « {t} » ?", f"« {t} », c'est de qui ?"], src(q, "P50"), "aut" + q)
        n += 1
    print(f"   {n} œuvres")

def tableaux(seuil):
    print("▶ tableaux…")
    try:
        lignes = sparql(f"""
SELECT ?w ?titre ?autL WHERE {{
  ?aut wdt:P106 wd:Q1028181 ; wdt:P800 ?w ; wikibase:sitelinks ?sl . FILTER(?sl >= {seuil})
  ?w wdt:P31 wd:Q3305213 ; wikibase:sitelinks ?wsl . FILTER(?wsl >= {max(6, seuil // 8)})
  ?w rdfs:label ?titre FILTER(lang(?titre)="fr")
  ?aut rdfs:label ?autL FILTER(lang(?autL)="fr")
}}""")
    except RuntimeError:
        print("   ⚠️ section ignorée (délai dépassé)")
        return
    par = {}
    for l in lignes:
        par.setdefault(qid(v(l, "w")), (maj(v(l, "titre")), set()))[1].add(v(l, "autL"))
    n = 0
    for q, (t, auts) in par.items():
        if len(auts) != 1 or re.search(r"[()\[\]]", t) or len(t) > 60:
            continue
        ajouter("arts", f"qui a peint « {t} » ?", f"« {t} » est une œuvre de {next(iter(auts))}.",
                [f"qui est le peintre de « {t} » ?", f"« {t} », c'est de qui ?"], src(q, "P170"), "pei" + q)
        n += 1
    print(f"   {n} tableaux")

def personnes(seuil):
    """Lauréats des prix Nobel scientifiques et littéraire les plus connus."""
    print("▶ personnalités (prix Nobel)…")
    try:
        lignes = sparql(f"""
SELECT ?p ?nom ?desc ?sexe (MIN(?nais) AS ?n) (MIN(?mort) AS ?m) WHERE {{
  VALUES ?prix {{ wd:Q38104 wd:Q44585 wd:Q80061 wd:Q37922 }}
  ?p wdt:P166 ?prix ; wdt:P569 ?nais ; wikibase:sitelinks ?sl . FILTER(?sl >= {seuil})
  OPTIONAL {{ ?p wdt:P570 ?mort }}
  OPTIONAL {{ ?p wdt:P21 ?sexe }}
  ?p rdfs:label ?nom FILTER(lang(?nom)="fr")
  OPTIONAL {{ ?p schema:description ?desc FILTER(lang(?desc)="fr") }}
}} GROUP BY ?p ?nom ?desc ?sexe""")
    except RuntimeError:
        print("   ⚠️ section ignorée (délai dépassé)")
        return
    vus, n = set(), 0
    for l in lignes:
        q, nom = qid(v(l, "p")), v(l, "nom")
        if q in vus or not nom or re.search(r"[()\d]", nom):
            continue
        vus.add(q)
        an = v(l, "n")[:4]
        if not re.fullmatch(r"\d{4}", an):
            continue
        fem = qid(v(l, "sexe")) == "Q6581072"
        ne = "née" if fem else "né"
        ajouter("personnalités", f"en quelle année est {ne} {nom} ?", f"{nom} est {ne} en {an}.",
                [f"quand est {ne} {nom} ?", f"année de naissance de {nom} ?"], src(q, "P569"), "nais" + q)
        desc = re.sub(r"\s*\(.*?\)", "", v(l, "desc")).strip(" ,.")
        if desc and len(desc.split()) <= 14:
            etre = "était" if v(l, "m") else "est"
            ajouter("personnalités", f"qui {etre} {nom} ?", f"{nom} {etre} {desc}.",
                    [f"qui est {nom} ?" if etre == "était" else f"c'est qui {nom} ?"], src(q, "description"), "desc" + q)
        n += 1
    print(f"   {n} personnalités")

def villes():
    print("▶ grandes villes…")
    lignes = sparql("""
SELECT ?v ?nom ?paysNom (MAX(?pop) AS ?p) WHERE {
  VALUES ?type { wd:Q1549591 wd:Q515 wd:Q1637706 wd:Q200250 }
  ?v wdt:P31 ?type ; wdt:P1082 ?pop ; wdt:P17 ?pays . FILTER(?pop >= 1500000)
  ?pays wdt:P31 wd:Q3624078 .
  ?v rdfs:label ?nom FILTER(lang(?nom)="fr")
  ?pays rdfs:label ?paysNom FILTER(lang(?paysNom)="fr")
} GROUP BY ?v ?nom ?paysNom""")
    vus, n = set(), 0
    for l in lignes:
        q, nom, pn = qid(v(l, "v")), v(l, "nom"), v(l, "paysNom")
        if q in vus or nom in vus or not nom or re.search(r"[()\d]", nom):
            continue
        vus.add(q); vus.add(nom)
        _, _, en = formes(pn)
        ajouter("géographie", f"dans quel pays se trouve {nom} ?", f"{nom} se trouve {en}.",
                [f"{nom} est dans quel pays ?", f"{nom}, c'est où ?"], src(q, "P17"), "ville" + q)
        n += 1
    print(f"   {n} villes")

def main():
    a = argparse.ArgumentParser()
    a.add_argument("--seuil-celebrite", type=int, default=70, help="nombre minimal de liens interwikis")
    a.add_argument("--sortie", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "donnees", "30-wikidata.jsonl"))
    o = a.parse_args()
    for nom, f in [("pays", pays), ("éléments", elements), ("œuvres", lambda: oeuvres(o.seuil_celebrite)),
                   ("tableaux", lambda: tableaux(o.seuil_celebrite)), ("personnes", lambda: personnes(o.seuil_celebrite)),
                   ("villes", villes)]:
        try:
            f()
        except RuntimeError as e:
            print(f"   ⚠️ section « {nom} » ignorée : {e}")
        time.sleep(2)
    vus, sortie = set(), []
    for f in FICHES:
        k = f["question"].lower()
        if k not in vus:
            vus.add(k); sortie.append(f)
    with open(o.sortie, "w", encoding="utf-8") as fh:
        for f in sortie:
            fh.write(json.dumps(f, ensure_ascii=False) + "\n")
    n_h = sum(f["split"] == "hors" for f in sortie)
    print(f"✅ {len(sortie)} fiches ({len(sortie)-n_h} train, {n_h} hors) → {o.sortie}")

if __name__ == "__main__":
    main()
