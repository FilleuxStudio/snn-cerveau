# Banc d'essai — snn-cerveau

Cerveau : 30000 neurones, 15000000 synapses, lecture sur 8000 neurones (k-WTA 100), vocabulaire 4558 mots, 2100 souvenirs. Mémoire estimée 0.55 Go.

## Résultats principaux

| Jeu | N | Exactitude (micro) | Macro (par catégorie) | Couverture | Précision quand il répond | F1 mots |
|---|---|---|---|---|---|---|
| Mémorisation | 600 | 99.8 % | 99.9 % | 100.0 % | 99.8 % | 0.999 |
| Généralisation (variantes jamais vues) | 600 | 71.5 % | 69.6 % | 72.7 % | 98.4 % | 0.718 |
| Hors-connaissance (bonne conduite = ne rien affirmer) | 293 | 97.6 % sans affirmation | 98.8 % | 2.4 % d'affirmations fausses | — | — |

## Par catégorie

| Catégorie | Mémorisation | Généralisation | Hors (abstention) |
|---|---|---|---|
| anglais | 100.0 % (47/47) | 66.7 % (74/111) | 100.0 % (33/33) |
| animaux | 100.0 % (3/3) | 66.7 % (2/3) | 100.0 % (3/3) |
| arts | 100.0 % (9/9) | 88.9 % (8/9) | 100.0 % (7/7) |
| astronomie | 100.0 % (2/2) | — | — |
| avis | 100.0 % (12/12) | 60.0 % (6/10) | — |
| cinéma | 100.0 % (32/32) | 89.7 % (26/29) | 93.8 % (15/16) |
| cloud | 100.0 % (3/3) | 100.0 % (1/1) | 100.0 % (1/1) |
| constructeurs | 100.0 % (20/20) | 80.8 % (21/26) | 100.0 % (17/17) |
| conversation | 100.0 % (86/86) | 66.7 % (26/39) | — |
| dictionnaire | 100.0 % (38/38) | 58.2 % (32/55) | 100.0 % (27/27) |
| france | 100.0 % (27/27) | 70.8 % (17/24) | 100.0 % (18/18) |
| goûts | 100.0 % (29/29) | 23.8 % (5/21) | — |
| géographie | 100.0 % (54/54) | 100.0 % (58/58) | 100.0 % (25/25) |
| histoire | 100.0 % (1/1) | — | 100.0 % (2/2) |
| identité | 96.2 % (25/26) | 31.2 % (5/16) | — |
| informatique | 100.0 % (6/6) | 50.0 % (2/4) | 100.0 % (3/3) |
| intelligence artificielle | 100.0 % (4/4) | 100.0 % (4/4) | — |
| langue | 100.0 % (4/4) | 75.0 % (3/4) | 100.0 % (5/5) |
| langues | 100.0 % (12/12) | 27.3 % (3/11) | 100.0 % (2/2) |
| littérature | 100.0 % (9/9) | 100.0 % (12/12) | 100.0 % (11/11) |
| mathématiques | 100.0 % (8/8) | 72.7 % (8/11) | 100.0 % (5/5) |
| modèles | 100.0 % (63/63) | 100.0 % (55/55) | 100.0 % (41/41) |
| moteurs | 100.0 % (3/3) | 66.7 % (2/3) | 100.0 % (2/2) |
| numérique | 100.0 % (43/43) | 77.8 % (28/36) | 78.6 % (22/28) |
| personnalités | 100.0 % (13/13) | 100.0 % (12/12) | 100.0 % (12/12) |
| piège | — | — | 100.0 % (18/18) |
| programmation | 100.0 % (30/30) | 32.4 % (11/34) | 100.0 % (7/7) |
| réseaux et sécurité | 100.0 % (1/1) | 50.0 % (1/2) | 100.0 % (1/1) |
| sciences | 100.0 % (8/8) | 100.0 % (6/6) | 100.0 % (9/9) |
| vie | 100.0 % (7/7) | 25.0 % (1/4) | — |

## Face à l'inconnu : effet de la prudence

Hors-connaissance : faits jamais appris et pièges. Une **supposition** est annoncée comme telle ; une **affirmation fausse** est une erreur présentée comme sûre.

| Prudence | Généralisation (exactitude) | dont suppositions | Hors : abstentions | Hors : suppositions | dont justes | Hors : affirmations fausses |
|---|---|---|---|---|---|---|

## Conscience fonctionnelle : activée

| Mesure | Valeur |
|---|---|
| Métacognition : AUROC de la confiance (0,5 = hasard, 1 = parfait) | 0.908 |
| ECE toutes sources (0 = confiance parfaitement calibrée) | 0.017 |
| Réponses données (toutes sources) | 1123 |
| Questions ayant demandé réflexion | 28.3 % |
| Cycles moyens par question | 1.54 |
| Résolues par la réflexion (ignition après le 1er cycle) | 52 (dont 18 justes hors jeu « hors ») |
| Généralisation sans / avec réflexion | 68.5 % → 71.5 % |
| Hors : affirmations fausses sans / avec réflexion | 2.4 % → 2.4 % |

## Compréhension et raisonnement (v5)

| Test | Questions | SANS sémantique | AVEC sémantique |
|---|---|---|---|
| deduction | 17 | 5.9 % | 88.2 % |
| negation | 30 | 0.0 % | 100.0 % |
| synonymes | 40 | 95.0 % | 100.0 % |
| verification | 30 | 0.0 % | 96.7 % |
| généralisation (variantes du banc) | 600 | 68.0 % | 71.5 % |
| hors-connaissance : affirmations fausses | 293 | 2.4 % | 2.4 % |

## Mémoire de conversation (dialogues sur plusieurs tours)

| Type | Dialogues | Références bien résolues | Bonnes réponses SANS mémoire | Bonnes réponses AVEC mémoire |
|---|---|---|---|---|
| complement | 40 | 100.0 % (40/40) | 2.5 % | 100.0 % |
| ellipse | 40 | 100.0 % (40/40) | 97.5 % | 100.0 % |
| interlocuteur | 100 | — | 0.0 % | 100.0 % |
| possessif | 30 | 100.0 % (30/30) | 0.0 % | 100.0 % |
| **Total** | 210 | | 19.0 % | 100.0 % |

### Courbe d'apprentissage (naissance)

| Cycle de sommeil | Consolidés | Jetons rejoués (cumul) |
|---|---|---|
| 1 | 2099/2100 (100.0 %) | 200184 |
| 2 | 2088/2100 (99.4 %) | 268512 |

## Calibration du cortex

Erreur de calibration attendue (ECE) : **0.003** (0 = parfaitement calibré).

| Confiance moyenne | Exactitude | N |
|---|---|---|
| 1.00 | 100.0 % | 75 |

## Efficacité (moyenne par réponse, jeu de mémorisation)

| Mesure | Valeur |
|---|---|
| Latence moyenne / p95 (1 cœur par question) | 217 ms / 386 ms |
| Pas de simulation | 110 |
| Impulsions | 130726 (3.97 % des neurones par pas) |
| Événements synaptiques (additions) | 6.536e7 |
| Multiplications de lecture (codes creux) | 1.635e7 |
| Équivalent dense (même réseau, calcul classique) | 2.950e9 multiplications |
| Énergie théorique SNN / dense (45 nm) | 134.1 µJ / 13570.6 µJ (×101 moins) |

*Énergie : estimation théorique d'après Horowitz (ISSCC 2014), 0,9 pJ par addition et 4,6 pJ par multiplication-addition. Sur CPU, le gain réel est bien plus faible : seule une puce neuromorphique en profiterait pleinement.*

Durée totale du banc : 873 s.
