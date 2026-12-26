#!/usr/bin/env python3
"""Paires de synonymes pour les vecteurs de sens (v5) : donnees/synonymes.tsv

Sources : synonymes des lexèmes Wikidata (cache de dictionnaire_etendu.py, CC0) et une
liste rédigée de synonymes courants à l'oral (questions, véhicules, informatique).
Usage : python3 outils/synonymes.py
"""
import json, os, re

ICI = os.path.dirname(os.path.abspath(__file__))
SORTIE = os.path.join(ICI, "..", "donnees", "synonymes.tsv")

REDIGES = """
voiture automobile auto bagnole véhicule
moto motocyclette bécane
vélo bicyclette
fabriquer produire construire
fabrique produit construit
constructeur fabricant marque
fonder créer
fondé créé
fondateur créateur
écrire rédiger
écrit rédigé
écrivain auteur
réaliser tourner
réalisé tourné
réalisateur cinéaste
film long-métrage
livre roman ouvrage bouquin
tableau peinture toile
peintre artiste
ville cité
pays nation état
capitale
préfecture chef-lieu
originaire vient provient
origine provenance
signifie veut
sens signification définition
apprécier aimer adorer
aimes apprécies adores
content heureux joyeux ravi
triste malheureux déprimé
rapide véloce
lent lente
grand immense énorme
petit minuscule
travail boulot job
ordinateur pc machine
programme logiciel application
langage langue
mémoire ram
processeur cpu
carte graphique gpu
internet web réseau
moteur motorisation
puissance chevaux
essence carburant
diesel gazole gasoil
pneu pneumatique
année an
date moment
commencer débuter
finir terminer achever
dire raconter expliquer
salut bonjour coucou
merci remercie
""".strip().splitlines()

paires = set()
for ligne in REDIGES:
    mots = ligne.split()
    for i in range(len(mots)):
        for j in range(i + 1, len(mots)):
            paires.add(tuple(sorted((mots[i], mots[j]))))
n_red = len(paires)
cache = os.path.join(ICI, "cache", "dico_etendu.json")
if os.path.exists(cache):
    for f in json.load(open(cache, encoding="utf-8")):
        if f["question"].startswith("Donne-moi un synonyme"):
            a = re.search(r"« (.+?) »", f["question"])
            bs = re.findall(r"« (.+?) »", f["reponse"])[1:]
            if a:
                for b in bs:
                    if " " not in a.group(1) and " " not in b:
                        paires.add(tuple(sorted((a.group(1), b))))
with open(SORTIE, "w", encoding="utf-8") as fh:
    fh.write("# Paires de synonymes (rédigées + lexèmes Wikidata, CC0)\n")
    for a, b in sorted(paires):
        fh.write(f"{a}\t{b}\n")
print(f"✅ {len(paires)} paires ({n_red} rédigées) → donnees/synonymes.tsv")
