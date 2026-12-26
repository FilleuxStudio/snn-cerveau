# Mesures de Leffy v5

Options : `--neurones 30000 --synapses 500 --lecture 8000`

| Souvenirs | Mémorisation | Généralisation (sans → avec sémantique) | Synonymes (sans → avec) | Raisonnement (sans → avec) | Conversation | Affirmations fausses | Naissance | RAM max | Réponse | Énergie / réponse |
|---|---|---|---|---|---|---|---|---|---|---|
| 525 | 100.0 % | 62.3 % → 71.2 % | 67.5 % → 72.5 % | 0.0 % → 100.0 % | 100.0 % | 0.0 % | 291 s | 398 Mo | 196 ms | 84.0 µJ (118× moins qu'un réseau dense) |
| 1050 | 100.0 % | 66.5 % → 71.5 % | 82.5 % → 82.5 % | 0.0 % → 96.9 % | 100.0 % | 0.3 % | 402 s | 500 Mo | 201 ms | 101.0 µJ (109× moins qu'un réseau dense) |
| 2100 | 100.0 % | 67.8 % → 70.8 % | 95.0 % → 100.0 % | 1.3 % → 96.1 % | 100.0 % | 2.4 % | 624 s | 673 Mo | 207 ms | 132.2 µJ (101× moins qu'un réseau dense) |

![Courbe d'apprentissage](courbe_apprentissage.png)

![Sommeil](sommeil.png)

![Sémantique](semantique.png)

![Coûts](couts.png)
