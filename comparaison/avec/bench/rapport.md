# Banc d'essai — snn-cerveau

Cerveau : 30000 neurones, 15000000 synapses, lecture sur 8000 neurones (k-WTA 100), vocabulaire 4590 mots, 2120 souvenirs. Mémoire estimée 0.58 Go.

## Résultats principaux

| Jeu | N | Exactitude (micro) | Macro (par catégorie) | Couverture | Précision quand il répond | F1 mots |
|---|---|---|---|---|---|---|
| Mémorisation | 600 | 99.8 % | 99.9 % | 100.0 % | 99.8 % | 0.999 |
| Généralisation (variantes jamais vues) | 600 | 55.3 % | 60.7 % | 56.2 % | 98.5 % | 0.556 |
| Hors-connaissance (bonne conduite = ne rien affirmer) | 293 | 97.6 % sans affirmation | 98.8 % | 2.4 % d'affirmations fausses | — | — |

## Par catégorie

| Catégorie | Mémorisation | Généralisation | Hors (abstention) |
|---|---|---|---|
| anglais | 100.0 % (47/47) | 26.1 % (29/111) | 100.0 % (33/33) |
| animaux | 100.0 % (3/3) | 66.7 % (2/3) | 100.0 % (3/3) |
| arts | 100.0 % (9/9) | 55.6 % (5/9) | 100.0 % (7/7) |
| astronomie | 100.0 % (2/2) | — | — |
| avis | 100.0 % (12/12) | 60.0 % (6/10) | — |
| cinéma | 100.0 % (32/32) | 82.8 % (24/29) | 93.8 % (15/16) |
| cloud | 100.0 % (3/3) | 100.0 % (1/1) | 100.0 % (1/1) |
| constructeurs | 100.0 % (20/20) | 61.5 % (16/26) | 100.0 % (17/17) |
| conversation | 100.0 % (86/86) | 59.0 % (23/39) | — |
| dictionnaire | 100.0 % (38/38) | 10.9 % (6/55) | 100.0 % (27/27) |
| france | 100.0 % (27/27) | 70.8 % (17/24) | 100.0 % (18/18) |
| goûts | 100.0 % (29/29) | 23.8 % (5/21) | — |
| géographie | 100.0 % (54/54) | 86.2 % (50/58) | 100.0 % (25/25) |
| histoire | 100.0 % (1/1) | — | 100.0 % (2/2) |
| identité | 96.2 % (25/26) | 31.2 % (5/16) | — |
| informatique | 100.0 % (6/6) | 50.0 % (2/4) | 100.0 % (3/3) |
| intelligence artificielle | 100.0 % (4/4) | 100.0 % (4/4) | — |
| langue | 100.0 % (4/4) | 75.0 % (3/4) | 100.0 % (5/5) |
| langues | 100.0 % (12/12) | 27.3 % (3/11) | 100.0 % (2/2) |
| littérature | 100.0 % (9/9) | 91.7 % (11/12) | 100.0 % (11/11) |
| mathématiques | 100.0 % (8/8) | 72.7 % (8/11) | 100.0 % (5/5) |
| modèles | 100.0 % (63/63) | 100.0 % (55/55) | 100.0 % (41/41) |
| moteurs | 100.0 % (3/3) | 33.3 % (1/3) | 100.0 % (2/2) |
| numérique | 100.0 % (43/43) | 77.8 % (28/36) | 78.6 % (22/28) |
| personnalités | 100.0 % (13/13) | 66.7 % (8/12) | 100.0 % (12/12) |
| piège | — | — | 100.0 % (18/18) |
| programmation | 100.0 % (30/30) | 35.3 % (12/34) | 100.0 % (7/7) |
| réseaux et sécurité | 100.0 % (1/1) | 50.0 % (1/2) | 100.0 % (1/1) |
| sciences | 100.0 % (8/8) | 100.0 % (6/6) | 100.0 % (9/9) |
| vie | 100.0 % (7/7) | 25.0 % (1/4) | — |

## Face à l'inconnu : effet de la prudence

Hors-connaissance : faits jamais appris et pièges. Une **supposition** est annoncée comme telle ; une **affirmation fausse** est une erreur présentée comme sûre.

| Prudence | Généralisation (exactitude) | dont suppositions | Hors : abstentions | Hors : suppositions | dont justes | Hors : affirmations fausses |
|---|---|---|---|---|---|---|
| 0.00 | 61.7 % | 43.5 % | 81.2 % | 16.4 % | 0.0 % | 2.4 % |
| 0.25 | 56.5 % | 38.2 % | 84.3 % | 13.3 % | 0.0 % | 2.4 % |
| 0.50 | 55.3 % | 37.2 % | 86.0 % | 11.6 % | 0.0 % | 2.4 % |
| 0.75 | 53.5 % | 35.2 % | 86.3 % | 11.3 % | 0.0 % | 2.4 % |
| 1.00 | 50.3 % | 33.8 % | 88.1 % | 9.6 % | 0.0 % | 2.4 % |

## Apprentissage continu (20 faits nouveaux)

| Mesure | Valeur |
|---|---|
| Rappel juste après un seul exemple (avant sommeil) | 100.0 % |
| Rappel après sommeil (900 s) | 100.0 % |
| Ancien savoir avant / après | 99.8 % → 99.8 % |
| Oubli (baisse sur l'ancien savoir) | +0.0 points |

## Conscience fonctionnelle : activée

| Mesure | Valeur |
|---|---|
| Métacognition : AUROC de la confiance (0,5 = hasard, 1 = parfait) | 0.883 |
| ECE toutes sources (0 = confiance parfaitement calibrée) | 0.023 |
| Réponses données (toutes sources) | 978 |
| Questions ayant demandé réflexion | 35.5 % |
| Cycles moyens par question | 1.70 |
| Résolues par la réflexion (ignition après le 1er cycle) | 15 (dont 9 justes hors jeu « hors ») |
| Généralisation sans / avec réflexion | 53.8 % → 55.3 % |
| Hors : affirmations fausses sans / avec réflexion | 2.4 % → 2.4 % |

### Courbe d'apprentissage (naissance)

| Cycle de sommeil | Consolidés | Jetons rejoués (cumul) |
|---|---|---|
| 1 | 2098/2100 (99.9 %) | 200184 |
| 2 | 2098/2100 (99.9 %) | 401608 |

## Calibration du cortex

Erreur de calibration attendue (ECE) : **0.000** (0 = parfaitement calibré).

| Confiance moyenne | Exactitude | N |
|---|---|---|

## Efficacité (moyenne par réponse, jeu de mémorisation)

| Mesure | Valeur |
|---|---|
| Latence moyenne / p95 (1 cœur par question) | 136 ms / 232 ms |
| Pas de simulation | 110 |
| Impulsions | 130894 (3.97 % des neurones par pas) |
| Événements synaptiques (additions) | 6.545e7 |
| Multiplications de lecture (codes creux) | 1.651e7 |
| Équivalent dense (même réseau, calcul classique) | 2.965e9 multiplications |
| Énergie théorique SNN / dense (45 nm) | 134.8 µJ / 13636.9 µJ (×101 moins) |

*Énergie : estimation théorique d'après Horowitz (ISSCC 2014), 0,9 pJ par addition et 4,6 pJ par multiplication-addition. Sur CPU, le gain réel est bien plus faible : seule une puce neuromorphique en profiterait pleinement.*

Durée totale du banc : 2141 s.
