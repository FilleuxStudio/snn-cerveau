#!/usr/bin/env python3
"""Télécharge des extraits de romans français du DOMAINE PUBLIC (Project
Gutenberg) dans donnees/textes/, pour la « mémoire de lecture ».

Seules des œuvres dont les auteurs sont morts depuis plus de 70 ans sont
utilisées. L'en-tête et le pied de page de Project Gutenberg sont retirés
(comme le permet sa licence pour une redistribution en domaine public).

Usage : python3 outils/textes.py [--max-caracteres 250000]
"""
import argparse, os, re, unicodedata, urllib.request

LIVRES = [
    (14155, "Madame Bovary", "Gustave Flaubert", "roman"),
    (798, "Le Rouge et le Noir", "Stendhal", "roman"),
    (20262, "La Princesse de Clèves", "Madame de La Fayette", "roman"),
    (11049, "Eugénie Grandet", "Honoré de Balzac", "roman"),
    (2650, "Du côté de chez Swann", "Marcel Proust", "roman"),
    (19657, "Notre-Dame de Paris", "Victor Hugo", "roman"),
    (17489, "Les Misérables, tome I : Fantine", "Victor Hugo", "roman"),
    (13951, "Les Trois Mousquetaires", "Alexandre Dumas", "roman"),
    (5097, "Vingt mille lieues sous les mers", "Jules Verne", "roman"),
    (4791, "Voyage au centre de la Terre", "Jules Verne", "roman"),
    (4647, "Zadig", "Voltaire", "conte"),
    (13846, "Discours de la méthode", "René Descartes", "essai"),
]

def nettoyer(brut):
    t = brut.replace("\r\n", "\n")
    d = re.search(r"\*\*\* ?START OF (THE|THIS) PROJECT GUTENBERG[^\n]*\n", t)
    f = re.search(r"\*\*\* ?END OF (THE|THIS) PROJECT GUTENBERG", t)
    t = t[d.end() if d else 0: f.start() if f else len(t)]
    # Paragraphes : lignes coupées à 70 caractères → recollées
    paragraphes = [re.sub(r"\s+", " ", p).strip() for p in re.split(r"\n\s*\n", t)]
    paragraphes = [p for p in paragraphes if len(p) > 40 and not p.isupper()
                   and not re.search(r"gutenberg|produced by|e-text|ebook|transcriber", p, re.I)]
    return paragraphes

def main():
    a = argparse.ArgumentParser()
    a.add_argument("--max-caracteres", type=int, default=250_000)
    o = a.parse_args()
    dossier = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "donnees", "textes")
    os.makedirs(dossier, exist_ok=True)
    for gid, titre, auteur, genre in LIVRES:
        url = f"https://www.gutenberg.org/cache/epub/{gid}/pg{gid}.txt"
        try:
            req = urllib.request.Request(url, headers={"User-Agent": "snn-cerveau/0.3"})
            brut = urllib.request.urlopen(req, timeout=60).read().decode("utf-8", "replace")
        except Exception as e:
            print(f"⚠️ {titre} : {e}")
            continue
        paragraphes, total, garde = nettoyer(brut), 0, []
        for p in paragraphes[1:]:          # on saute la page de titre
            if total > o.max_caracteres:
                break
            garde.append(p)
            total += len(p)
        sans_accents = unicodedata.normalize("NFKD", titre.lower()).encode("ascii", "ignore").decode()
        nom = re.sub(r"[^a-z0-9]+", "-", sans_accents).strip("-")
        with open(os.path.join(dossier, f"{nom}.txt"), "w", encoding="utf-8") as fh:
            fh.write(f"# {titre} — {auteur} ({genre}). Extrait. Domaine public, d'après Project Gutenberg n° {gid}.\n\n")
            fh.write("\n\n".join(garde) + "\n")
        print(f"✅ {titre:40s} {total:7d} caractères, {len(garde)} paragraphes")

if __name__ == "__main__":
    main()
