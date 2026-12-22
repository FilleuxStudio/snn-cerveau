#!/usr/bin/env python3
"""Extrait de Wikidata (CC0) des faits thématiques, mis en cache dans outils/cache/ :

  theme_moteurs.json       constructeurs (pays, fondation, fondateurs), modèles (année, constructeur)
  theme_culture.json       départements, régions, rivières, montagnes, films primés
  theme_informatique.json  langages de programmation, systèmes d'exploitation, navigateurs, consoles

Ces faits sont ensuite assemblés par outils/construire_dataset.py.
Usage : python3 outils/wikidata_themes.py      (accès internet requis, ~1 minute)
"""
import json, os, re, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from wikidata import sparql, formes, maj, nfc, hors, PLURIEL, SANS_ARTICLE, VOYELLES  # noqa: E402

ICI = os.path.dirname(os.path.abspath(__file__))
CACHE = os.path.join(ICI, "cache")
L = 'rdfs:label ?{0}L FILTER(lang(?{0}L)="fr")'

def v(l, k):
    return l.get(k, {}).get("value", "")

def qid(u):
    return u.rsplit("/", 1)[-1]

def annee(d):
    m = re.match(r"^\+?(\d{3,4})-", d or "")
    return m.group(1).lstrip("0") if m else None

def src(q, p):
    return {"type": "wikidata", "id": q, "propriete": p, "url": f"https://www.wikidata.org/wiki/{q}"}

def propre(t):
    return t and not re.search(r"[()\[\]]", t) and len(t) <= 60

def provenance(pays):
    """« vient de France », « du Japon », « des États-Unis », « d'Italie »."""
    if pays in PLURIEL:
        return "des " + pays
    if pays in SANS_ARTICLE:
        return ("d'" if pays[0] in VOYELLES else "de ") + pays
    de, _, en = formes(pays)
    if de.startswith("du "):
        return de
    return ("d'" if pays[0] in VOYELLES else "de ") + pays

class Lot:
    def __init__(self, prefixe):
        self.prefixe, self.fiches = prefixe, []
    def ajouter(self, cat, q, r, variantes, source, cle):
        self.fiches.append({"id": f"{self.prefixe}-{len(self.fiches)+1:05d}", "categorie": cat,
                            "question": maj(nfc(q)), "reponse": maj(nfc(r)),
                            "variantes": [maj(nfc(x)) for x in variantes], "source": source,
                            "licence": "CC0", "split": "hors" if hors(cle) else "train"})

def requete(nom, q):
    t = time.time()
    try:
        r = sparql(q)
        print(f"   {nom:28s} {len(r):5d} lignes ({time.time()-t:.1f} s)")
        return r
    except RuntimeError:
        print(f"   ⚠️ {nom} ignoré (délai dépassé)")
        return []
    finally:
        time.sleep(1)

# ======================================================================
def moteurs():
    lot = Lot("wdm")
    lignes = requete("constructeurs", f"""
SELECT ?c ?cL (GROUP_CONCAT(DISTINCT ?paysL; separator="|") AS ?pays) (MIN(?d) AS ?date)
       (GROUP_CONCAT(DISTINCT ?fondL; separator="|") AS ?fond) WHERE {{
  ?c wdt:P31 wd:Q786820 ; wikibase:sitelinks ?sl . FILTER(?sl >= 10)
  ?c {L.format('c')}
  OPTIONAL {{ ?c wdt:P17 ?p . ?p {L.format('pays')} }}
  OPTIONAL {{ ?c wdt:P571 ?d }}
  OPTIONAL {{ ?c wdt:P112 ?f . ?f {L.format('fond')} }}
}} GROUP BY ?c ?cL""")
    vus = set()
    for l in lignes:
        q, nom = qid(v(l, "c")), v(l, "cL")
        if not propre(nom) or nom.lower() in vus:
            continue
        vus.add(nom.lower())
        pays = [p for p in v(l, "pays").split("|") if p]
        if len(pays) == 1:
            lot.ajouter("constructeurs", f"De quel pays vient le constructeur {nom} ?", f"{nom} vient {provenance(pays[0])}.",
                        [f"{nom}, c'est une marque de quel pays ?", f"{nom} est un constructeur de quel pays ?"], src(q, "P17"), "pays" + q)
        an = annee(v(l, "date"))
        if an:
            lot.ajouter("constructeurs", f"En quelle année a été fondé {nom} ?", f"{nom} a été fondé en {an}.",
                        [f"Quand a été créé {nom} ?", f"{nom} existe depuis quand ?"], src(q, "P571"), "fond" + q)
        fond = [f for f in v(l, "fond").split("|") if f and propre(f)]
        if 1 <= len(fond) <= 3:
            liste = fond[0] if len(fond) == 1 else ", ".join(fond[:-1]) + " et " + fond[-1]
            lot.ajouter("constructeurs", f"Qui a fondé {nom} ?", f"{nom} a été fondé par {liste}.",
                        [f"Qui est le fondateur de {nom} ?", f"Qui a créé {nom} ?"], src(q, "P112"), "fdr" + q)
    lignes = requete("modèles automobiles", f"""
SELECT ?m ?mL ?fabL (MIN(?d) AS ?date) WHERE {{
  ?m wdt:P31 wd:Q3231690 ; wdt:P176 ?fab ; wikibase:sitelinks ?sl . FILTER(?sl >= 6)
  ?m {L.format('m')} ?fab {L.format('fab')}
  OPTIONAL {{ ?m wdt:P571|wdt:P729|wdt:P5444 ?d }}
}} GROUP BY ?m ?mL ?fabL""")
    par_modele = {}
    for l in lignes:
        par_modele.setdefault(qid(v(l, "m")), (v(l, "mL"), set(), annee(v(l, "date"))))[1].add(v(l, "fabL"))
    for q, (nom, fabs, an) in par_modele.items():
        if not propre(nom):
            continue
        if an:
            lot.ajouter("modèles", f"En quelle année est sortie la {nom} ?", f"La {nom} est sortie en {an}.",
                        [f"Quand est sortie la {nom} ?", f"La {nom} date de quelle année ?"], src(q, "P571"), "an" + q)
        if len(fabs) == 1:
            fab = next(iter(fabs))
            evident = nom.lower().startswith(fab.lower().split()[0])
            if not evident and propre(fab):
                lot.ajouter("modèles", f"Quel constructeur fabrique la {nom} ?", f"La {nom} est fabriquée par {fab}.",
                            [f"Qui fabrique la {nom} ?", f"La {nom}, c'est quel constructeur ?"], src(q, "P176"), "fab" + q)
            elif evident and an is None:
                lot.ajouter("modèles", f"Qu'est-ce que la {nom} ?", f"La {nom} est un modèle automobile du constructeur {fab}.",
                            [f"C'est quoi la {nom} ?"], src(q, "P176"), "mod" + q)
    return lot.fiches

# ======================================================================
DEPT_MASC = {"Rhône", "Finistère", "Territoire de Belfort", "Maine-et-Loire", "Calvados", "Doubs", "Gers", "Pas-de-Calais"}
REGIONS_EN = {"Hauts-de-France": "dans les Hauts-de-France", "Pays de la Loire": "dans les Pays de la Loire",
              "La Réunion": "à La Réunion", "Mayotte": "à Mayotte", "Grand Est": "dans le Grand Est"}

DEPT_FEM = {"Vendée"}
DEPT_SANS = {"Paris", "Mayotte"}

def de_dept(nom):
    if nom in DEPT_SANS:
        return "de " + nom
    if nom.startswith("La "):
        return "de " + nom
    premier = re.split(r"[ -]", nom)[0]
    if nom not in DEPT_MASC and (premier.endswith("s") or premier.endswith("x")):
        return "des " + nom
    if nom[0] in VOYELLES and not nom.startswith("Haut"):
        return "de l'" + nom
    if nom.startswith("Haut-"):
        return "du " + nom
    if (premier.endswith("e") or nom in DEPT_FEM) and nom not in DEPT_MASC and premier not in {"Maine", "Territoire"}:
        return "de la " + nom
    return "du " + nom

def le_dept(nom):
    d = de_dept(nom)
    return {"du ": "le ", "de la ": "la ", "de l'": "l'", "des ": "les ", "de ": ""}[next(p for p in ("du ", "de la ", "de l'", "des ", "de ") if d.startswith(p))] + nom

def article_cours(nom):
    """« la Marne », « le Rhône », « l'Allier »."""
    if nom[0] in VOYELLES:
        return "l'" + nom
    return ("la " if nom.endswith("e") and nom not in {"Rhône", "Rhin"} else "le ") + nom

def culture():
    lot = Lot("wdc")
    lignes = requete("départements", f"""
SELECT ?d ?dL ?capL ?num ?regL WHERE {{
  ?d wdt:P31 wd:Q6465 ; wdt:P36 ?cap ; wdt:P2586 ?num . FILTER NOT EXISTS {{ ?d wdt:P576 ?fin }}
  ?d {L.format('d')} ?cap {L.format('cap')}
  OPTIONAL {{ ?d wdt:P131 ?reg . ?reg wdt:P31 wd:Q36784 . FILTER NOT EXISTS {{ ?reg wdt:P576 ?fin }} ?reg {L.format('reg')} }}
}}""")
    vus = set()
    for l in lignes:
        q, nom, cap, num, reg = qid(v(l, "d")), v(l, "dL"), v(l, "capL"), v(l, "num"), v(l, "regL")
        if nom in vus or not propre(nom):
            continue
        vus.add(nom)
        de, le = de_dept(nom), le_dept(nom)
        pl = de.startswith("des ")
        lot.ajouter("france", f"Quelle est la préfecture {de} ?", f"La préfecture {de} est {cap}.",
                    [f"Préfecture {de} ?", f"Quel est le chef-lieu {de} ?"], src(q, "P36"), "pref" + q)
        lot.ajouter("france", f"{cap} est la préfecture de quel département ?", f"{cap} est la préfecture {de}.",
                    [f"De quel département {cap} est-elle la préfecture ?"], src(q, "P36"), "prefinv" + q)
        lot.ajouter("france", f"Quel est le numéro du département {de} ?", f"{maj(le)} porte le numéro {num}.",
                    [f"Numéro {de} ?", f"{maj(le)}, c'est quel numéro ?"], src(q, "P2586"), "num" + q)
        lot.ajouter("france", f"Quel département porte le numéro {num} ?", f"Le numéro {num} est celui {de}.",
                    [f"Le département {num}, c'est lequel ?", f"Département numéro {num} ?"], src(q, "P2586"), "numinv" + q)
        if reg:
            en = REGIONS_EN.get(reg, ("en " + reg) if not reg.startswith("La ") else "à " + reg)
            verbe = "se trouvent" if pl else "se trouve"
            lot.ajouter("france", f"Dans quelle région {verbe} {le} ?", f"{maj(le)} {verbe} {en}.",
                        [f"{maj(le)} est dans quelle région ?"], src(q, "P131"), "reg" + q)
    lignes = requete("régions", f"""
SELECT ?r ?rL ?capL WHERE {{ ?r wdt:P31 wd:Q36784 ; wdt:P36 ?cap . FILTER NOT EXISTS {{ ?r wdt:P576 ?fin }}
  ?r {L.format('r')} ?cap {L.format('cap')} }}""")
    CHEFS = {"Auvergne-Rhône-Alpes": "Lyon", "Bourgogne-Franche-Comté": "Dijon", "Bretagne": "Rennes",
             "Centre-Val de Loire": "Orléans", "Corse": "Ajaccio", "Grand Est": "Strasbourg", "Hauts-de-France": "Lille",
             "Île-de-France": "Paris", "Normandie": "Rouen", "Nouvelle-Aquitaine": "Bordeaux", "Occitanie": "Toulouse",
             "Pays de la Loire": "Nantes", "Provence-Alpes-Côte d'Azur": "Marseille", "Guadeloupe": "Basse-Terre",
             "Martinique": "Fort-de-France", "Guyane": "Cayenne", "La Réunion": "Saint-Denis", "Mayotte": "Mamoudzou"}
    for l in lignes:
        q, nom, cap = qid(v(l, "r")), v(l, "rL"), v(l, "capL")
        if CHEFS.get(nom) == cap:
            de = "des " + nom if nom in {"Hauts-de-France", "Pays de la Loire"} else ("de l'" + nom if nom[0] in VOYELLES else ("de " + nom if nom.startswith("La ") else ("du " + nom if nom == "Grand Est" else "de la " + nom if nom.split()[0].split("-")[0].endswith("e") else "de " + nom)))
            lot.ajouter("france", f"Quel est le chef-lieu de la région {nom} ?", f"Le chef-lieu de la région {nom} est {cap}.",
                        [f"Capitale régionale {de} ?"], src(q, "P36"), "regcap" + q)
    lignes = requete("rivières de France", f"""
SELECT ?r ?rL (MAX(?lg) AS ?long) (SAMPLE(?embL) AS ?emb) WHERE {{
  ?r wdt:P31 wd:Q4022 ; wdt:P17 wd:Q142 ; wikibase:sitelinks ?sl . FILTER(?sl >= 8)
  ?r {L.format('r')}
  OPTIONAL {{ ?r wdt:P2043 ?lg }}
  OPTIONAL {{ ?r wdt:P403 ?e . ?e {L.format('emb')} }}
}} GROUP BY ?r ?rL""")
    vus = set()
    for l in lignes:
        q, nom = qid(v(l, "r")), v(l, "rL")
        if not propre(nom) or nom in vus or " " in nom and nom[0].islower():
            continue
        vus.add(nom)
        art = article_cours(nom)
        lg = v(l, "long")
        if lg:
            km = round(float(lg))
            if 5 <= km <= 7000:
                lot.ajouter("géographie", f"Quelle est la longueur de {art} ?", f"{maj(art)} mesure environ {km} kilomètres.",
                            [f"{maj(art)} mesure combien de kilomètres ?", f"Longueur de {art} ?"], src(q, "P2043"), "lg" + q)
        emb = v(l, "emb")
        if emb and propre(emb):
            dans = "dans " + (emb if emb.split()[0].lower() in {"mer", "océan", "lac"} and False else article_cours(emb) if emb[0].isupper() else ("la " + emb if emb.startswith("mer") else "l'" + emb if emb[0] in "aeiouéèêîôâ" else "le " + emb))
            lot.ajouter("géographie", f"Où se jette {art} ?", f"{maj(art)} se jette {dans}.",
                        [f"Dans quoi se jette {art} ?", f"{maj(art)} se jette où ?"], src(q, "P403"), "emb" + q)
    lignes = requete("montagnes", f"""
SELECT ?m ?mL (MAX(?a) AS ?alt) (GROUP_CONCAT(DISTINCT ?paysL; separator="|") AS ?pays) WHERE {{
  ?m wdt:P31 wd:Q8502 ; wdt:P2044 ?a ; wikibase:sitelinks ?sl . FILTER(?sl >= 25)
  ?m {L.format('m')}
  OPTIONAL {{ ?m wdt:P17 ?p . ?p {L.format('pays')} }}
}} GROUP BY ?m ?mL""")
    for l in lignes:
        q, nom = qid(v(l, "m")), v(l, "mL")
        if not propre(nom):
            continue
        premier = nom.split()[0]
        if premier in {"mont", "pic", "massif", "volcan", "puy", "piton", "dôme", "ballon", "col"}:
            nom = "le " + nom
        elif premier in {"pointe", "dent", "aiguille", "montagne", "cime", "grande"}:
            nom = "la " + nom
        alt = round(float(v(l, "alt")))
        if 200 <= alt <= 8900:
            altf = f"{alt:,}".replace(",", " ")
            lot.ajouter("géographie", f"À quelle altitude culmine {nom} ?", f"{nom} culmine à environ {altf} mètres.",
                        [f"Quelle est l'altitude de {nom} ?" if nom[0].islower() else f"{nom} culmine à combien de mètres ?"], src(q, "P2044"), "alt" + q)
        pays = [p for p in v(l, "pays").split("|") if p]
        if 1 <= len(pays) <= 2:
            lieux = " et ".join(formes(p)[2] for p in pays)
            lot.ajouter("géographie", f"Dans quel pays se trouve {nom} ?", f"{nom} se trouve {lieux}.",
                        [f"{nom}, c'est dans quel pays ?"], src(q, "P17"), "mpays" + q)
    prix = {"Q179808": "la Palme d'or", "Q102427": "l'Oscar du meilleur film", "Q209459": "le Lion d'or"}
    lignes = requete("films primés", f"""
SELECT ?f ?fL ?prix (GROUP_CONCAT(DISTINCT ?realL; separator="|") AS ?real) (MIN(?d) AS ?date) WHERE {{
  VALUES ?prix {{ wd:Q179808 wd:Q102427 wd:Q209459 }}
  ?f wdt:P166 ?prix ; wdt:P57 ?r . ?f {L.format('f')} ?r {L.format('real')}
  OPTIONAL {{ ?f wdt:P577 ?d }}
}} GROUP BY ?f ?fL ?prix""")
    vus = set()
    for l in lignes:
        q, titre = qid(v(l, "f")), maj(v(l, "fL"))
        if not propre(titre):
            continue
        reals = [r for r in v(l, "real").split("|") if r]
        if q not in vus and 1 <= len(reals) <= 2:
            lot.ajouter("cinéma", f"Qui a réalisé « {titre} » ?", f"« {titre} » a été réalisé par {' et '.join(reals)}.",
                        [f"Qui est le réalisateur de « {titre} » ?", f"« {titre} », c'est un film de qui ?"], src(q, "P57"), "real" + q)
            an = annee(v(l, "date"))
            if an:
                lot.ajouter("cinéma", f"En quelle année est sorti le film « {titre} » ?", f"Le film « {titre} » est sorti en {an}.",
                            [f"« {titre} » date de quelle année ?"], src(q, "P577"), "fan" + q)
        vus.add(q)
        p = prix.get(qid(v(l, "prix")))
        if p:
            lot.ajouter("cinéma", f"Quel prix a reçu « {titre} » ?", f"« {titre} » a reçu {p}.",
                        [f"« {titre} » a gagné quel prix ?"], src(q, "P166"), "prix" + q + p)
    return lot.fiches

# ======================================================================
def informatique():
    lot = Lot("wdi")
    lignes = requete("langages", f"""
SELECT ?l ?lL (GROUP_CONCAT(DISTINCT ?aL; separator="|") AS ?auteurs) (MIN(?d) AS ?date) WHERE {{
  ?l wdt:P31 wd:Q9143 ; wikibase:sitelinks ?sl . FILTER(?sl >= 10)
  ?l {L.format('l')}
  OPTIONAL {{ ?l wdt:P287 ?a . ?a {L.format('a')} }}
  OPTIONAL {{ ?l wdt:P571 ?d }}
}} GROUP BY ?l ?lL""")
    for l in lignes:
        q, nom = qid(v(l, "l")), v(l, "lL")
        if not propre(nom):
            continue
        auteurs = [a for a in v(l, "auteurs").split("|") if a and propre(a)]
        if 1 <= len(auteurs) <= 3:
            liste = auteurs[0] if len(auteurs) == 1 else ", ".join(auteurs[:-1]) + " et " + auteurs[-1]
            lot.ajouter("programmation", f"Qui a créé le langage {nom} ?", f"Le langage {nom} a été créé par {liste}.",
                        [f"Qui a inventé le langage {nom} ?", f"Qui est l'auteur du langage {nom} ?"], src(q, "P287"), "aut" + q)
        an = annee(v(l, "date"))
        if an:
            lot.ajouter("programmation", f"En quelle année est apparu le langage {nom} ?", f"Le langage {nom} est apparu en {an}.",
                        [f"Le langage {nom} date de quand ?", f"Quand a été créé le langage {nom} ?"], src(q, "P571"), "lan" + q)
    types = {"Q9135": ("système d'exploitation", "un système d'exploitation"), "Q6368": ("navigateur web", "un navigateur web"),
             "Q8076": ("console de jeux vidéo", "une console de jeux vidéo")}
    lignes = requete("OS, navigateurs, consoles", f"""
SELECT ?x ?xL ?type (GROUP_CONCAT(DISTINCT ?devL; separator="|") AS ?devs) (MIN(?d) AS ?date) WHERE {{
  VALUES ?type {{ wd:Q9135 wd:Q6368 wd:Q8076 }}
  ?x wdt:P31 ?type ; wikibase:sitelinks ?sl . FILTER(?sl >= 10)
  ?x {L.format('x')}
  OPTIONAL {{ ?x wdt:P178|wdt:P176 ?dev . ?dev {L.format('dev')} }}
  OPTIONAL {{ ?x wdt:P571|wdt:P577 ?d }}
}} GROUP BY ?x ?xL ?type""")
    for l in lignes:
        q, nom = qid(v(l, "x")), v(l, "xL")
        t = types.get(qid(v(l, "type")))
        if not propre(nom) or not t:
            continue
        devs = [d for d in v(l, "devs").split("|") if d and propre(d)]
        if 1 <= len(devs) <= 2:
            d = " et ".join(devs)
            fem = t[1].startswith("une")
            lot.ajouter("numérique", f"Qu'est-ce que {nom} ?", f"{nom} est {t[1]} développé{'e' if fem else ''} par {d}.",
                        [f"C'est quoi {nom} ?"], src(q, "P31"), "def" + q)
            lot.ajouter("numérique", f"Qui développe {nom} ?", f"{nom} est développé{'e' if fem else ''} par {d}.",
                        [f"Qui a créé {nom} ?", f"{nom}, c'est de quelle entreprise ?"], src(q, "P178"), "dev" + q)
        an = annee(v(l, "date"))
        if an:
            lot.ajouter("numérique", f"En quelle année est sorti {nom} ?", f"{nom} est sorti{'e' if t[1].startswith('une') else ''} en {an}.",
                        [f"Quand est sorti {nom} ?"], src(q, "P571"), "oan" + q)
    return lot.fiches

def main():
    os.makedirs(CACHE, exist_ok=True)
    for nom, f in [("moteurs", moteurs), ("culture", culture), ("informatique", informatique)]:
        print(f"▶ {nom}")
        fiches = f()
        json.dump(fiches, open(os.path.join(CACHE, f"theme_{nom}.json"), "w", encoding="utf-8"), ensure_ascii=False)
        print(f"   ✅ {len(fiches)} fiches → cache/theme_{nom}.json")

if __name__ == "__main__":
    main()
