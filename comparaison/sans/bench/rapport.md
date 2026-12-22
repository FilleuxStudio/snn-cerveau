# Banc d'essai — snn-cerveau

Cerveau : 30000 neurones, 15000000 synapses, lecture sur 8000 neurones (k-WTA 100), vocabulaire 4590 mots, 2120 souvenirs. Mémoire estimée 0.58 Go.

## Résultats principaux

| Jeu | N | Exactitude (micro) | Macro (par catégorie) | Couverture | Précision quand il répond | F1 mots |
|---|---|---|---|---|---|---|
| Mémorisation | 600 | 100.0 % | 100.0 % | 100.0 % | 100.0 % | 1.000 |
| Généralisation (variantes jamais vues) | 600 | 35.2 % | 41.9 % | 41.5 % | 84.7 % | 0.378 |
| Hors-connaissance (bonne conduite = ne rien affirmer) | 293 | 96.9 % sans affirmation | 96.5 % | 3.1 % d'affirmations fausses | — | — |

## Par catégorie

| Catégorie | Mémorisation | Généralisation | Hors (abstention) |
|---|---|---|---|
| anglais | 100.0 % (47/47) | 25.2 % (28/111) | 100.0 % (33/33) |
| animaux | 100.0 % (3/3) | 33.3 % (1/3) | 100.0 % (3/3) |
| arts | 100.0 % (9/9) | 44.4 % (4/9) | 100.0 % (7/7) |
| astronomie | 100.0 % (2/2) | — | — |
| avis | 100.0 % (12/12) | 40.0 % (4/10) | — |
| cinéma | 100.0 % (32/32) | 41.4 % (12/29) | 93.8 % (15/16) |
| cloud | 100.0 % (3/3) | 100.0 % (1/1) | 100.0 % (1/1) |
| constructeurs | 100.0 % (20/20) | 7.7 % (2/26) | 100.0 % (17/17) |
| conversation | 100.0 % (86/86) | 2.6 % (1/39) | — |
| dictionnaire | 100.0 % (38/38) | 41.8 % (23/55) | 96.3 % (26/27) |
| france | 100.0 % (27/27) | 37.5 % (9/24) | 100.0 % (18/18) |
| goûts | 100.0 % (29/29) | 23.8 % (5/21) | — |
| géographie | 100.0 % (54/54) | 41.4 % (24/58) | 100.0 % (25/25) |
| histoire | 100.0 % (1/1) | — | 100.0 % (2/2) |
| identité | 100.0 % (26/26) | 18.8 % (3/16) | — |
| informatique | 100.0 % (6/6) | 25.0 % (1/4) | 100.0 % (3/3) |
| intelligence artificielle | 100.0 % (4/4) | 75.0 % (3/4) | — |
| langue | 100.0 % (4/4) | 75.0 % (3/4) | 100.0 % (5/5) |
| langues | 100.0 % (12/12) | 18.2 % (2/11) | 100.0 % (2/2) |
| littérature | 100.0 % (9/9) | 16.7 % (2/12) | 100.0 % (11/11) |
| mathématiques | 100.0 % (8/8) | 36.4 % (4/11) | 100.0 % (5/5) |
| modèles | 100.0 % (63/63) | 72.7 % (40/55) | 100.0 % (41/41) |
| moteurs | 100.0 % (3/3) | 66.7 % (2/3) | 50.0 % (1/2) |
| numérique | 100.0 % (43/43) | 52.8 % (19/36) | 78.6 % (22/28) |
| personnalités | 100.0 % (13/13) | 66.7 % (8/12) | 100.0 % (12/12) |
| piège | — | — | 100.0 % (18/18) |
| programmation | 100.0 % (30/30) | 8.8 % (3/34) | 100.0 % (7/7) |
| réseaux et sécurité | 100.0 % (1/1) | 50.0 % (1/2) | 100.0 % (1/1) |
| sciences | 100.0 % (8/8) | 83.3 % (5/6) | 100.0 % (9/9) |
| vie | 100.0 % (7/7) | 25.0 % (1/4) | — |

## Face à l'inconnu : effet de la prudence

Hors-connaissance : faits jamais appris et pièges. Une **supposition** est annoncée comme telle ; une **affirmation fausse** est une erreur présentée comme sûre.

| Prudence | Généralisation (exactitude) | dont suppositions | Hors : abstentions | Hors : suppositions | dont justes | Hors : affirmations fausses |
|---|---|---|---|---|---|---|
| 0.00 | 35.3 % | 9.5 % | 15.4 % | 80.2 % | 8.9 % | 3.1 % |
| 0.25 | 35.3 % | 6.2 % | 19.5 % | 76.1 % | 8.9 % | 3.1 % |
| 0.50 | 35.2 % | 4.0 % | 28.3 % | 67.2 % | 8.5 % | 3.1 % |
| 0.75 | 31.5 % | 2.7 % | 47.8 % | 48.1 % | 7.8 % | 2.7 % |
| 1.00 | 16.8 % | 0.0 % | 95.2 % | 0.0 % | 0.0 % | 2.7 % |

## Apprentissage continu (20 faits nouveaux)

| Mesure | Valeur |
|---|---|
| Rappel juste après un seul exemple (avant sommeil) | 100.0 % |
| Rappel après sommeil (607 s) | 100.0 % |
| Ancien savoir avant / après | 100.0 % → 100.0 % |
| Oubli (baisse sur l'ancien savoir) | +0.0 points |

## Conscience fonctionnelle : désactivée (v3)

| Mesure | Valeur |
|---|---|
| Métacognition : AUROC de la confiance (0,5 = hasard, 1 = parfait) | 0.957 |
| ECE toutes sources (0 = confiance parfaitement calibrée) | 0.098 |
| Réponses données (toutes sources) | 1059 |

### Courbe d'apprentissage (naissance)

| Cycle de sommeil | Consolidés | Jetons rejoués (cumul) |
|---|---|---|
| 1 | 2098/2100 (99.9 %) | 200184 |
| 2 | 2098/2100 (99.9 %) | 401040 |

## Calibration du cortex

Erreur de calibration attendue (ECE) : **0.083** (0 = parfaitement calibré).

| Confiance moyenne | Exactitude | N |
|---|---|---|
| 0.48 | 0.0 % | 1 |
| 0.68 | 0.0 % | 1 |
| 0.89 | 100.0 % | 22 |
| 0.92 | 100.0 % | 577 |

## Efficacité (moyenne par réponse, jeu de mémorisation)

| Mesure | Valeur |
|---|---|
| Latence moyenne / p95 (1 cœur par question) | 100 ms / 188 ms |
| Pas de simulation | 89 |
| Impulsions | 106454 (3.97 % des neurones par pas) |
| Événements synaptiques (additions) | 5.323e7 |
| Multiplications de lecture (codes creux) | 1.651e7 |
| Équivalent dense (même réseau, calcul classique) | 2.658e9 multiplications |
| Énergie théorique SNN / dense (45 nm) | 123.8 µJ / 12225.8 µJ (×99 moins) |

*Énergie : estimation théorique d'après Horowitz (ISSCC 2014), 0,9 pJ par addition et 4,6 pJ par multiplication-addition. Sur CPU, le gain réel est bien plus faible : seule une puce neuromorphique en profiterait pleinement.*

Durée totale du banc : 1022 s.
