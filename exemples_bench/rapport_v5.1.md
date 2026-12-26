# Banc d'essai — snn-cerveau

Cerveau : 30000 neurones, 15000000 synapses, lecture sur 8000 neurones (k-WTA 100), vocabulaire 2660 mots, 1070 souvenirs. Mémoire estimée 0.36 Go.

## Résultats principaux

| Jeu | N | Exactitude (micro) | Macro (par catégorie) | Couverture | Précision quand il répond | F1 mots |
|---|---|---|---|---|---|---|
| Mémorisation | 300 | 100.0 % | 100.0 % | 100.0 % | 100.0 % | 1.000 |
| Généralisation (variantes jamais vues) | 300 | 71.3 % | 62.1 % | 72.7 % | 98.2 % | 0.716 |
| Hors-connaissance (bonne conduite = ne rien affirmer) | 293 | 99.7 % sans affirmation | 99.8 % | 0.3 % d'affirmations fausses | — | — |

## Par catégorie

| Catégorie | Mémorisation | Généralisation | Hors (abstention) |
|---|---|---|---|
| anglais | 100.0 % (24/24) | 87.2 % (41/47) | 100.0 % (33/33) |
| animaux | 100.0 % (2/2) | 0.0 % (0/1) | 100.0 % (3/3) |
| arts | 100.0 % (4/4) | 75.0 % (3/4) | 100.0 % (7/7) |
| astronomie | 100.0 % (1/1) | — | — |
| avis | 100.0 % (14/14) | 41.7 % (5/12) | — |
| cinéma | 100.0 % (16/16) | 100.0 % (13/13) | 100.0 % (16/16) |
| cloud | 100.0 % (1/1) | — | 100.0 % (1/1) |
| constructeurs | 100.0 % (10/10) | 66.7 % (8/12) | 100.0 % (17/17) |
| conversation | 100.0 % (43/43) | 52.0 % (13/25) | — |
| dictionnaire | 100.0 % (18/18) | 71.9 % (23/32) | 100.0 % (27/27) |
| france | 100.0 % (14/14) | 75.0 % (9/12) | 100.0 % (18/18) |
| goûts | 100.0 % (14/14) | 81.2 % (13/16) | — |
| géographie | 100.0 % (28/28) | 100.0 % (29/29) | 100.0 % (25/25) |
| histoire | — | — | 100.0 % (2/2) |
| identité | 100.0 % (9/9) | 50.0 % (3/6) | — |
| informatique | 100.0 % (2/2) | 50.0 % (1/2) | 100.0 % (3/3) |
| intelligence artificielle | 100.0 % (1/1) | 100.0 % (2/2) | — |
| langue | 100.0 % (2/2) | 50.0 % (1/2) | 100.0 % (5/5) |
| langues | 100.0 % (4/4) | 66.7 % (2/3) | 100.0 % (2/2) |
| littérature | 100.0 % (5/5) | 83.3 % (5/6) | 100.0 % (11/11) |
| mathématiques | 100.0 % (4/4) | 40.0 % (2/5) | 100.0 % (5/5) |
| modèles | 100.0 % (31/31) | 52.0 % (13/25) | 100.0 % (41/41) |
| moteurs | 100.0 % (2/2) | 0.0 % (0/1) | 100.0 % (2/2) |
| numérique | 100.0 % (22/22) | 82.4 % (14/17) | 96.4 % (27/28) |
| personnalités | 100.0 % (6/6) | 100.0 % (6/6) | 100.0 % (12/12) |
| piège | — | — | 100.0 % (18/18) |
| programmation | 100.0 % (15/15) | 27.8 % (5/18) | 100.0 % (7/7) |
| réseaux et sécurité | 100.0 % (2/2) | — | 100.0 % (1/1) |
| sciences | 100.0 % (4/4) | 100.0 % (3/3) | 100.0 % (9/9) |
| vie | 100.0 % (2/2) | 0.0 % (0/1) | — |

## Face à l'inconnu : effet de la prudence

Hors-connaissance : faits jamais appris et pièges. Une **supposition** est annoncée comme telle ; une **affirmation fausse** est une erreur présentée comme sûre.

| Prudence | Généralisation (exactitude) | dont suppositions | Hors : abstentions | Hors : suppositions | dont justes | Hors : affirmations fausses |
|---|---|---|---|---|---|---|
| 0.00 | 78.0 % | 54.0 % | 48.1 % | 51.2 % | 0.0 % | 0.7 % |
| 0.25 | 74.7 % | 50.7 % | 53.2 % | 46.1 % | 0.0 % | 0.7 % |
| 0.50 | 71.3 % | 46.7 % | 61.4 % | 38.2 % | 0.0 % | 0.3 % |
| 0.75 | 68.0 % | 43.3 % | 76.1 % | 23.5 % | 0.0 % | 0.3 % |
| 1.00 | 66.0 % | 43.7 % | 84.0 % | 15.7 % | 0.0 % | 0.3 % |

## Apprentissage continu (20 faits nouveaux)

| Mesure | Valeur |
|---|---|
| Rappel juste après un seul exemple (avant sommeil) | 100.0 % |
| Rappel après sommeil (73 s) | 100.0 % |
| Sommeil intelligent : nouveaux rangés dans le cortex | 20/20 en 1 cycle(s) |
| Voisins surveillés / bousculés | 27 / 0 |
| Travail du sommeil (jetons rejoués) | 15714 au lieu de 101464 pour un sommeil complet (6× moins) |
| Ancien savoir avant / après | 100.0 % → 100.0 % |
| Oubli (baisse sur l'ancien savoir) | +0.0 points |

## Conscience fonctionnelle : activée

| Mesure | Valeur |
|---|---|
| Métacognition : AUROC de la confiance (0,5 = hasard, 1 = parfait) | 0.953 |
| ECE toutes sources (0 = confiance parfaitement calibrée) | 0.079 |
| Réponses données (toutes sources) | 631 |
| Questions ayant demandé réflexion | 38.7 % |
| Cycles moyens par question | 1.69 |
| Résolues par la réflexion (ignition après le 1er cycle) | 84 (dont 13 justes hors jeu « hors ») |
| Généralisation sans / avec réflexion | 67.0 % → 71.3 % |
| Hors : affirmations fausses sans / avec réflexion | 0.3 % → 0.3 % |

## Compréhension et raisonnement (v5)

| Test | Questions | SANS sémantique | AVEC sémantique |
|---|---|---|---|
| deduction | 2 | 0.0 % | 100.0 % |
| negation | 15 | 0.0 % | 100.0 % |
| synonymes | 40 | 82.5 % | 82.5 % |
| verification | 15 | 0.0 % | 93.3 % |
| généralisation (variantes du banc) | 300 | 65.3 % | 71.3 % |
| hors-connaissance : affirmations fausses | 293 | 0.3 % | 0.3 % |

## Mémoire de conversation (dialogues sur plusieurs tours)

| Type | Dialogues | Références bien résolues | Bonnes réponses SANS mémoire | Bonnes réponses AVEC mémoire |
|---|---|---|---|---|
| complement | 20 | 100.0 % (20/20) | 5.0 % | 100.0 % |
| ellipse | 20 | 100.0 % (20/20) | 100.0 % | 100.0 % |
| interlocuteur | 50 | — | 0.0 % | 100.0 % |
| possessif | 15 | 100.0 % (15/15) | 0.0 % | 100.0 % |
| **Total** | 105 | | 20.0 % | 100.0 % |

### Courbe d'apprentissage (naissance)

| Cycle de sommeil | Consolidés | Jetons rejoués (cumul) |
|---|---|---|
| 1 | 1049/1050 (99.9 %) | 99896 |
| 2 | 1050/1050 (100.0 %) | 135464 |

## Calibration du cortex

Erreur de calibration attendue (ECE) : **0.000** (0 = parfaitement calibré).

| Confiance moyenne | Exactitude | N |
|---|---|---|

## Efficacité (moyenne par réponse, jeu de mémorisation)

| Mesure | Valeur |
|---|---|
| Latence moyenne / p95 (1 cœur par question) | 208 ms / 355 ms |
| Pas de simulation | 112 |
| Impulsions | 131038 (3.92 % des neurones par pas) |
| Événements synaptiques (additions) | 6.552e7 |
| Multiplications de lecture (codes creux) | 9.480e6 |
| Équivalent dense (même réseau, calcul classique) | 2.429e9 multiplications |
| Énergie théorique SNN / dense (45 nm) | 102.6 µJ / 11174.1 µJ (×109 moins) |

*Énergie : estimation théorique d'après Horowitz (ISSCC 2014), 0,9 pJ par addition et 4,6 pJ par multiplication-addition. Sur CPU, le gain réel est bien plus faible : seule une puce neuromorphique en profiterait pleinement.*

Durée totale du banc : 1601 s.
