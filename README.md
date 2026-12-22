# 🧠 snn-cerveau v2

Un cerveau artificiel **à impulsions** de 100 000 neurones et 100 millions de synapses, écrit en
Rust **sans aucune dépendance**. Il apprend une culture générale de base (~960 faits), retient
une nouveauté en **un seul exemple**, la consolide **en dormant**, et **n'oublie pas** les anciennes
connaissances quand il en apprend de nouvelles.

## Lancer sur un MacBook Pro M4 Pro

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # une seule fois
cd snn-cerveau-v2
cargo run --release
```

Au premier lancement, le cerveau « naît » : câblage, maturation, puis apprentissage de tous les
fichiers de `donnees/`. Il est ensuite sauvegardé dans `cerveau.snn` et rechargé en quelques secondes.

### Choisir la taille

| Commande | Neurones | Synapses | RAM (≈) |
|---|---|---|---|
| `cargo run --release -- --reinit --neurones 20000 --synapses 500` | 20 k | 10 M | 0,5 Go |
| `cargo run --release` (défaut) | 100 k | 100 M | 3 Go |
| `cargo run --release -- --reinit --neurones 150000 --synapses 2000` | 150 k | 300 M | 7 Go |
| `cargo run --release -- --reinit --neurones 200000 --synapses 2500` | 200 k | 500 M | 11 Go |

Autres options : `--threads N`, `--epoques N` (8 par défaut), `--graine N`, `--eval`
(teste tous les souvenirs et liste les échecs). Les options de taille ne s'appliquent qu'avec `--reinit`.
`SNN_DEBUG=1 cargo run --release` affiche, pour chaque question, le souvenir le plus proche.

### Mesures (machine de test : 2 cœurs, sans GPU)

| Taille | Naissance | Souvenirs restitués | Temps de réponse |
|---|---|---|---|
| 20 k neurones / 10 M synapses | ~3 min | **962/962** | 30–110 ms |
| 100 k neurones / 100 M synapses | ~16 min (RAM ≈ 2,8 Go, fichier 817 Mo) | **962/962** en un cycle de sommeil | 0,5–0,8 s |

Le M4 Pro a 12 à 14 cœurs, bien plus rapides : comptez plusieurs fois moins de temps.
À grande taille, la sieste automatique après 5 nouveaux souvenirs peut prendre une à deux minutes.

`outils/culture.py` régénère `donnees/culture.txt` : c'est un bon point de départ pour écrire vos propres jeux de données.

## Commandes

| Commande | Effet |
|---|---|
| texte libre | poser une question |
| `/apprendre Q = R` | apprendre une nouvelle réponse |
| `/corriger R` · `/bien` | corriger / renforcer la dernière réponse |
| `/dormir` | consolider la mémoire |
| `/lire fichier.txt` | apprendre un fichier `question = réponse` |
| `/quiz N` | le tester sur N souvenirs |
| `/stats` · `/sauver` · `/quitter` | état · sauvegarde · quitter |

Pour lui donner plus de culture, ajoutez des fichiers `.txt` (lignes `question = réponse`) dans
`donnees/` puis relancez avec `--reinit`, ou utilisez `/lire` sans repartir de zéro.

## Architecture

```
question ──► perception (accents, apostrophes, ponctuation normalisés)
   │
   ├──► couche d'entrée ──► HIPPOCAMPE (mémoire épisodique, 1 essai, habituation)
   │                               │ rejeu pendant le sommeil
   ▼                               ▼
TISSU À IMPULSIONS ──► codes creux k-WTA ──► CORTEX (règle locale) ──► mot suivant
100 k LIF, 100 M synapses   rapide · lent · contexte (mémoire de travail)
```

### 1. Tissu à impulsions (`reseau.rs`)
- Neurones LIF avec seuil adaptatif et période réfractaire ; loi de Dale (80 % E / 20 % I).
- **Poids en 1/√K** : l'amplitude des fluctuations reste la même quelle que soit la taille, donc
  le même réglage marche de 10 k à 200 k neurones (réseau équilibré E/I).
- **Homéostasie parallèle** : à chaque tour, des phrases sont simulées sur tous les cœurs, puis chaque
  neurone ajuste son seuil vers 4 % d'activité.
- **Propagation par événements** : le coût suit le nombre d'impulsions, pas le nombre de synapses.
- `Tissu` (structure, partagée en lecture) / `Etat` (activité, une copie par thread) : plusieurs
  pensées sont simulées en parallèle, sans verrou.

### 2. Codes creux k-gagnants (k-WTA)
Trois lectures de 1,25 % des neurones chacune : trace **rapide** (le mot courant), trace **lente**
(la phrase), et **contexte** (empreinte de la question, figée pendant toute la réponse, comme une
mémoire de travail préfrontale). L'inspiration vient des cellules de Kenyon de la drosophile et des
cellules granulaires du cervelet : on projette dans un grand espace, puis on ne garde que les plus actifs.

### 3. Cortex de lecture (`cortex.rs`)
- Règle locale à trois facteurs : Δw = −η · activité · erreur, normalisée (NLMS).
- **Disposition pensée pour la bande passante du M4** : poids en blocs de 256 mots ; la ligne d'un
  neurone fait 1 Ko contigu ; seules les lignes des neurones actifs sont lues ou écrites. Chaque thread
  possède ses blocs, ce qui donne un parallélisme sans verrou ni `unsafe`.
- Un mot nouveau ajoute au pire un bloc, sans rien recopier. Une ligne jamais utilisée ne consomme
  pas de RAM physique (allocation paresseuse).

### 4. Hippocampe (`hippocampe.rs`)
- Mémoire épisodique **en un essai**, qui grandit sans limite fixe.
- Il lit la **couche d'entrée** (rôle du cortex entorhinal) plutôt que le réservoir, trop chaotique :
  une question tronquée ou mal tapée est quand même reconnue (« capitale de l allemagne » → 0,94).
- **Habituation** : un mot fréquent (« quelle », « est ») pèse moins qu'un mot rare (« allemagne »).
- Index inversé : le rappel reste rapide avec des centaines de milliers de souvenirs.

### 5. Sommeil et consolidation (`cerveau.rs`)
- Le tissu étant fixe, ses états pour chaque souvenir sont **calculés une fois et mis en cache**.
  Rejouer un souvenir ne coûte que la lecture corticale.
- Le rejeu mélange anciens et nouveaux souvenirs, ce qui évite l'**oubli catastrophique**.
- Il s'autoévalue et rejoue trois fois plus souvent les souvenirs mal consolidés (**rejeu priorisé**).
- Il s'endort seul après 5 nouveaux souvenirs, et s'arrête de dormir quand il ne progresse plus.

### 6. Métacognition
- **Signal de nouveauté** : un mot jamais vu rend la réponse incertaine.
- **Confiance** = probabilité minimale le long de la réponse ; un garde-fou détecte les boucles.
- En cas de doute : réponse du cortex → sinon rappel de l'hippocampe (≥ 0,75) → sinon « je ne sais pas ».

## Ce que c'est, et ce que ce n'est pas

C'est une démonstration fonctionnelle de **mémoire continue** dans un SNN : apprentissage en un
essai, consolidation, absence d'oubli catastrophique, croissance dynamique, métacognition.

Ce n'est **pas** un modèle de langage : il ne généralise pas comme un LLM. Il restitue et reconnaît
des connaissances apprises, même formulées un peu autrement, mais il ne compose pas de réponses
nouvelles par raisonnement. Le tissu à impulsions est un **réservoir fixe** (liquid state machine) ;
seuls le cortex et l'hippocampe apprennent.

## Pistes de recherche (pour aller plus loin)

1. **Tissu plastique** : STDP ou e-prop (Bellec et al., 2020) pour que le réservoir apprenne lui
   aussi. Le cache des états devra alors être invalidé périodiquement (sommeil = recalcul).
2. **Généralisation compositionnelle** : remplacer la lecture linéaire par une petite couche cachée
   (toujours avec des règles locales), ou entraîner le tissu par gradients de substitution.
3. **Conversion depuis un LLM** (style SpikingBrain) : transférer la culture d'un petit modèle
   existant, puis greffer l'hippocampe et le sommeil pour l'apprentissage continu.
4. **Neurogenèse** : ajouter des neurones au tissu quand le cortex sature.
5. **Metal / GPU du M4** : le cortex (produits creux par blocs) se porte naturellement en noyau Metal.
6. **Contexte conversationnel** : ne pas remettre le tissu au repos entre deux messages.

## Références

- Maass, Natschläger & Markram (2002), *Real-time computing without stable states* : liquid state machines.
- McClelland, McNaughton & O'Reilly (1995), *Why there are complementary learning systems in the hippocampus and neocortex*.
- Dasgupta, Stevens & Navlakha (2017), *A neural algorithm for a fundamental computing problem* : expansion + k-WTA chez la drosophile.
- Turrigiano (2008), *The self-tuning neuron: synaptic scaling of excitatory synapses* : homéostasie.
- van Vreeswijk & Sompolinsky (1996), *Chaos in neuronal networks with balanced excitatory and inhibitory activity*.
- Bellec et al. (2020), *A solution to the learning dilemma for recurrent networks of spiking neurons* (e-prop).
- Zenke & Ganguli (2018), *SuperSpike* ; Neftci, Mostafa & Zenke (2019), *Surrogate gradient learning in SNNs*.
- Pan et al. (2025), *SpikingBrain: Spiking Brain-inspired Large Models*.
