# Banc d'essai — snn-cerveau

Cerveau : 30000 neurones, 15000000 synapses, lecture sur 24000 neurones (k-WTA 300), vocabulaire 4538 mots, 3051 souvenirs. Mémoire estimée 1.63 Go.

## Résultats principaux

| Jeu | N | Exactitude (micro) | Macro (par catégorie) | Couverture | Précision quand il répond | F1 mots |
|---|---|---|---|---|---|---|
| Mémorisation | 400 | 100.0 % | 100.0 % | 100.0 % | 100.0 % | 1.000 |
| Généralisation (variantes jamais vues) | 400 | 61.0 % | 47.7 % | 72.0 % | 84.7 % | 0.653 |
| Hors-connaissance (bonne réponse = s'abstenir) | 121 | 57.0 % d'abstentions | 77.8 % | 43.0 % de réponses inventées | — | — |

## Par catégorie

| Catégorie | Mémorisation | Généralisation | Hors (abstention) |
|---|---|---|---|
| animaux | 100.0 % (6/6) | 40.0 % (2/5) | 100.0 % (3/3) |
| arts | 100.0 % (45/45) | 70.0 % (35/50) | 100.0 % (12/12) |
| astronomie | 100.0 % (3/3) | 0.0 % (0/1) | — |
| conversation | 100.0 % (5/5) | 0.0 % (0/1) | — |
| france | 100.0 % (2/2) | 100.0 % (1/1) | — |
| goûts | 100.0 % (3/3) | 0.0 % (0/2) | — |
| géographie | 100.0 % (98/98) | 53.0 % (61/115) | 35.0 % (7/20) |
| histoire | 100.0 % (4/4) | — | 100.0 % (2/2) |
| identité | 100.0 % (4/4) | 0.0 % (0/3) | — |
| informatique | 100.0 % (2/2) | 100.0 % (1/1) | 100.0 % (2/2) |
| langue | 100.0 % (9/9) | 62.5 % (5/8) | 60.0 % (3/5) |
| langues | 100.0 % (4/4) | 66.7 % (2/3) | 100.0 % (2/2) |
| littérature | 100.0 % (51/51) | 69.8 % (44/63) | 100.0 % (14/14) |
| mathématiques | 100.0 % (17/17) | 16.7 % (4/24) | 100.0 % (5/5) |
| moteurs | 100.0 % (6/6) | 25.0 % (1/4) | 100.0 % (4/4) |
| personnalités | 100.0 % (90/90) | 64.6 % (53/82) | 8.3 % (2/24) |
| piège | — | — | 80.0 % (8/10) |
| sciences | 100.0 % (51/51) | 94.6 % (35/37) | 27.8 % (5/18) |

## Apprentissage continu (20 faits nouveaux)

| Mesure | Valeur |
|---|---|
| Rappel juste après un seul exemple (avant sommeil) | 100.0 % |
| Rappel après sommeil (858 s) | 100.0 % |
| Ancien savoir avant / après | 100.0 % → 100.0 % |
| Oubli (baisse sur l'ancien savoir) | +0.0 points |

## Calibration du cortex

Erreur de calibration attendue (ECE) : **0.075** (0 = parfaitement calibré).

| Confiance moyenne | Exactitude | N |
|---|---|---|
| 0.92 | 100.0 % | 400 |

## Efficacité (moyenne par réponse, jeu de mémorisation)

| Mesure | Valeur |
|---|---|
| Latence moyenne / p95 (1 cœur par question) | 147 ms / 257 ms |
| Pas de simulation | 83 |
| Impulsions | 100184 (4.04 % des neurones par pas) |
| Événements synaptiques (additions) | 5.009e7 |
| Multiplications de lecture (codes creux) | 4.219e7 |
| Équivalent dense (même réseau, calcul classique) | 4.612e9 multiplications |
| Énergie théorique SNN / dense (45 nm) | 239.1 µJ / 21214.4 µJ (×89 moins) |

*Énergie : estimation théorique d'après Horowitz (ISSCC 2014), 0,9 pJ par addition et 4,6 pJ par multiplication-addition. Sur CPU, le gain réel est bien plus faible : seule une puce neuromorphique en profiterait pleinement.*

Durée totale du banc : 1122 s.
