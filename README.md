# 🧠 snn-cerveau v3 — « Leffy »

Un cerveau artificiel **à impulsions** (SNN) écrit en Rust **sans aucune dépendance** :
**250 000 neurones, 300 millions de synapses**, environ **3 500 faits** (culture générale,
informatique et cloud, moteurs, dictionnaire, Wikidata), **12 extraits de romans du domaine public**
en mémoire de lecture, un persona (Leffy), un **banc d'essai** complet, et un budget mémoire de **5 Go**.

Il retient une nouveauté en **un seul exemple**, la consolide **en dormant**, **n'oublie pas**
l'ancien savoir, **cite ce qu'il a lu**, et face à l'inconnu il **suppose par analogie** (en le disant)
ou **dit qu'il ne sait pas**.

### Comment il répond (du plus sûr au moins sûr)

| Niveau | Mécanisme | Affichage |
|---|---|---|
| Sûr | le cortex (chemin à impulsions) connaît la réponse | `[cortex 82 %]` |
| Je crois | l'hippocampe reconnaît une question proche (similarité ≥ 0,85) | `[j'ai compris « … »]` |
| J'ai lu | une phrase lue contient l'information de la question | `📖 D'après ce que j'ai lu dans « … »` |
| Je suppose | analogie avec un souvenir proche, trou rempli par une réponse du même type | `🤔 Je ne suis pas sûr…, mais je dirais…` |
| Je ne sais pas | rien de crédible | `🤔 Je ne sais pas répondre.` |

**Supposition par analogie** (`analogie.rs`) : « Qui a écrit « Phèdre » ? » → modèle « Qui a écrit
« Germinal » ? » → gabarit « « Phèdre » a été écrit par ___ » → les candidats sont les auteurs des
souvenirs de même forme, et le réseau à impulsions choisit parmi eux (ici « Molière » : faux, mais du bon
type, et annoncé comme une supposition). Une reformulation (« c'est quoi Docker ? ») reprend la réponse
connue. `/bien` transforme une supposition juste en vrai souvenir.

**Prudence** (`--prudence 0..1`, défaut 0,5) : 0 = il suppose dès qu'une analogie existe, 1 = jamais.

---

## 1. Démarrage (MacBook Pro M4 Pro)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # une seule fois
cd snn-cerveau-v3
cargo run --release              # 1er lancement : naissance + entraînement, puis discussion
```

Le cerveau entraîné est sauvegardé dans `cerveau.snn` et rechargé aux lancements suivants.
L'interface est en **ligne de commande** (Terminal) :

```
toi > quelle est la capitale du Japon ?
snn > La capitale du Japon est Tokyo.        [cortex 77 %, 110 ms]
toi > capitale de l allemagne
snn > La capitale de l'Allemagne est Berlin.  [souvenir de « Quelle est la capitale de l'Allemagne ? » 0.94]
toi > comment tu t'appelles ?
snn > Je m'appelle Leffy.
```

### Options

| Option | Rôle | Défaut |
|---|---|---|
| `--reinit` | repartir d'un cerveau neuf | — |
| `--neurones N` | taille du tissu | 250 000 |
| `--synapses K` | synapses par neurone | 1 200 |
| `--lecture N` | neurones de projection lus par le cortex | 32 000 |
| `--activite PCT` | activité cible de l'homéostasie (ex. `--activite 6`) | 4 % |
| `--prudence P` | 0 = suppose souvent, 1 = ne suppose jamais | 0,5 |
| `--k-adaptatif` | le nombre de neurones lus par le cortex suit l'activité (4 % → 1,25 % lus, 6 % → 1,9 %…) | fixe |
| `--bench-rapide` | banc d'essai sans balayage de prudence ni apprentissage continu | — |
| `--ram GO` | budget mémoire (alerte si dépassé) | 5 |
| `--epoques N` | époques de sommeil à la naissance | 8 |
| `--threads N` | cœurs utilisés | tous |
| `--eval` | restitution de tous les souvenirs | — |
| `--bench [--bench-max N]` | **banc d'essai complet** (voir §5) | 600 par jeu |

`SNN_DEBUG=1 cargo run --release` affiche le souvenir le plus proche de chaque question.

### Balayage de l'activité (courbe qualité / coût)

`sh outils/balayage_activite.sh` entraîne et évalue un cerveau pour chaque activité (2, 4, 6, 8, 10 %),
en lecture fixe puis adaptative, et écrit `balayage/resultats.csv`. Par défaut, il utilise une taille réduite ;
pour la taille complète : `TAILLE="--neurones 250000 --synapses 1200" sh outils/balayage_activite.sh`.

Résultat sur un cerveau réduit (20 k neurones, 777 souvenirs ; `exemples_bench/balayage_activite_20k.csv`) :
mémorisation (100 %), généralisation (52,7 %) et abstention (100 %) **identiques à tous les niveaux**, dans les deux
modes. Seule l'erreur d'apprentissage après le premier sommeil bouge un peu : elle est la plus basse vers **4–6 %**
(0,197), plus haute à 2 % (0,213) et à 10 % (0,203 fixe, 0,215 adaptatif). L'énergie, elle, grimpe avec l'activité.
L'optimum pratique est donc vers **4 %** (valeur par défaut). Une seule graine : à confirmer avec plusieurs graines.

### Conseil de taille

La taille du tissu **n'améliore pas les réponses** (voir le balayage ci-dessus et le banc d'essai : la
mémorisation est de 100 % dès 20 000 neurones). Elle coûte en revanche du temps et de la RAM. Pour un cerveau
environ 5 fois plus rapide, qui garde plus de RAM pour le vocabulaire :

```bash
cargo run --release -- --reinit --neurones 100000 --synapses 600
```

### Ajouter les nouvelles données sans tout réentraîner

```
toi > /lire donnees/00-persona.jsonl
toi > /lire donnees/25-informatique.jsonl
```

Seules les fiches nouvelles ou modifiées sont apprises, suivies d'un sommeil complet.

### Où va la mémoire ? (budget 5 Go)

| Poste | Formule | Valeur par défaut |
|---|---|---|
| Synapses | n × K × 5 octets (cible u32 + poids u8) | 300 M → **1,5 Go** |
| Cortex | (3 × lecture + 1) × vocabulaire × 4 octets | ≈ 98 Mo par tranche de 256 mots → ~1,8 Go pour 4 500 mots |
| Cache du sommeil | jetons × (3k + 1) × 8 octets | ≈ 0,3 Go |
| **Total** | | **≈ 3,6 Go** (place pour ~3 500 mots en plus) |

**Activité 4 % ou 6 % ?** Testé sur un petit cerveau (20 k neurones) : l'homéostasie converge
(3,9 % et 5,9 %), et la mémorisation, la généralisation et l'abstention sont **identiques**. Seul le
coût change : à 6 %, la simulation est environ 1,6 fois plus lente et consomme 1,5 fois plus
d'énergie. C'est cohérent avec le diagnostic du banc d'essai : la généralisation ne dépend pas du tissu
à impulsions.

`/stats` affiche la mémoire estimée et la place restante pour de nouveaux mots.
**Ce qui limite la croissance, c'est le vocabulaire, pas le nombre de neurones** : chaque mot
nouveau ajoute une sortie au cortex. C'est pour cela que le cortex lit une *population de projection*
(24 000 neurones) et non tout le tissu : on peut grossir le tissu sans faire exploser la mémoire.

---

## 2. Leffy, le persona

Leffy a 27 ans, il est docteur en informatique (sa thèse portait sur les réseaux de neurones à
impulsions) et passionné de **véhicules et de moteurs thermiques** (il restaure une 205 GTI). Il parle
français couramment et anglais au niveau B2, il est bon en maths et sociable.

Il connaît une cinquantaine de faits techniques sur les moteurs : cycle à quatre temps, diesel et
essence, turbo, couple et puissance, vilebrequin, taux de compression… Il répond aussi à des questions
simples en anglais et traduit des mots courants.

**Honnêteté** : si on lui demande s'il est humain ou une IA, il répond qu'il est un personnage joué
par un réseau de neurones à impulsions.

**Changer le nom** : modifiez la ligne `NOM = "Leffy"` en haut de `outils/generer_donnees.py`
(par exemple `NOM = "Infinitas"`), puis `python3 outils/generer_donnees.py` et `cargo run --release -- --reinit`.

Pour modifier le reste du persona : `outils/generer_donnees.py` (section PERSONA), puis
`python3 outils/generer_donnees.py` et `cargo run --release -- --reinit`.

---

## 3. Données (JSONL normalisé)

Une fiche par ligne :

```json
{"id":"wd-00042","categorie":"géographie","question":"Quelle est la capitale du Japon ?",
 "reponse":"La capitale du Japon est Tokyo.",
 "variantes":["Capitale du Japon ?","Quelle ville est la capitale du Japon ?"],
 "source":{"type":"wikidata","id":"Q17","propriete":"P36","url":"https://www.wikidata.org/wiki/Q17"},
 "licence":"CC0","split":"train"}
```

- **`split`** : `train` (appris), `hors` (vrai fait jamais appris : test d'abstention, puis
  d'apprentissage en un essai), `piege` (question sans réponse valable : test d'abstention).
- **`variantes`** : reformulations **jamais apprises**, qui mesurent la généralisation.
- Normalisation : Unicode NFC, apostrophes droites, majuscules et accents conservés dans les réponses,
  doublons supprimés (même question perçue : le premier fichier l'emporte).

- **`parent`** (reformulations seulement) : identifiant de la fiche d'origine. Une reformulation
  (« Dis-moi, … », « Leffy, … », « … stp ? ») garde exactement la réponse de sa fiche parente ;
  elle apprend à Leffy à reconnaître une question malgré les mots de politesse et les tics de langage.
  Les variantes et les questions `hors`/`piege` ne sont jamais reformulées : le banc d'essai reste honnête.

Chaque fichier fait **2 Mo** (≈ 38 000 fiches au total, ≈ 18 000 de base + ≈ 20 000 reformulations) :

| Fichier | Contenu | Source / licence |
|---|---|---|
| `00-persona.jsonl` | identité, vie, études, goûts (≈ 140 avis cohérents), opinions, langues de Leffy | rédigé, CC0 |
| `10-conversation.jsonl` | salutations, émotions, relances, limites, humour ; phrases de l'utilisateur (prénom, âge, ville, métier, goûts) ; pièges | rédigé, CC0 |
| `15-moteurs.jsonl` | mécanique (≈ 160 fiches rédigées) + constructeurs (pays, fondation, fondateurs) et modèles automobiles | rédigé + **Wikidata, CC0** |
| `20-culture.jsonl` | culture générale rédigée + départements, régions, films primés (Palme d'or, Oscar, Lion d'or) | rédigé + **Wikidata, CC0** |
| `25-informatique.jsonl` | matériel, programmation, cloud, réseaux et sécurité, IA et neurosciences + langages, systèmes, navigateurs, consoles | rédigé + **Wikidata, CC0** |
| `30-wikidata.jsonl` | pays, éléments, œuvres, tableaux, prix Nobel, rivières de France, montagnes | **Wikidata, CC0**, source Q/P par fiche |
| `35-dictionnaire.jsonl` | définitions, synonymes, contraires, traductions français ↔ anglais | **lexèmes Wikidata, CC0** |
| `textes/*.txt` | **12 extraits de romans et essais** (Madame Bovary, Le Rouge et le Noir, La Princesse de Clèves, Eugénie Grandet, Du côté de chez Swann, Notre-Dame de Paris, Les Misérables, Les Trois Mousquetaires, Jules Verne, Zadig, Descartes), ~250 000 caractères chacun | **domaine public**, Project Gutenberg |

Régénérer (accès internet requis, environ 10 minutes) :

```bash
python3 outils/generer_donnees.py        # fiches rédigées (00 → 25), intentions dans outils/intentions.py
python3 outils/wikidata.py               # 30-wikidata (pays, éléments, œuvres, Nobel…)
python3 outils/wikidata_themes.py        # cache : constructeurs, modèles, départements, rivières, films, langages…
python3 outils/dictionnaire.py           # 35-dictionnaire (mots fréquents des romans)
python3 outils/dictionnaire_etendu.py    # cache : définitions, synonymes, traductions
python3 outils/textes.py                 # textes du domaine public
python3 outils/construire_dataset.py     # assemblage, dédoublonnage, reformulations → 2 Mo par fichier
```

`construire_dataset.py --taille-mo 0.5` produit des fichiers plus petits (naissance plus rapide) ;
`--sans-reformulations` garde seulement les fiches de base. Une section Wikidata qui dépasse le délai du
serveur est ignorée : relancez simplement.

> ⚠️ **14 Mo de données, c'est ≈ 450 000 jetons** : avec le tissu par défaut (250 000 neurones,
> `--lecture 32000`), le cortex (≈ 7,9 Go) et le cache des états du tissu (≈ 4,3 Go) dépassent largement le budget, et la naissance prend plusieurs heures.
> Pour ce jeu de données, préférez :
> `cargo run --release -- --reinit --neurones 100000 --synapses 600 --lecture 8000 --ram 8`
> (≈ 3,4 Go estimés : le cortex, 20 000 mots × 24 000 entrées, en est le plus gros poste).
> Si l'estimation dépasse `--ram`, la naissance **réduit automatiquement** la population de lecture
> pour tenir dans le budget (sauf si `--lecture` est imposé), et une barre de progression indique le
> temps restant pendant le calcul des états du tissu.

Ajouter vos données : déposez un `.jsonl` dans `donnees/` (puis `--reinit`), ou `/lire fichier.jsonl`
en cours de discussion. L'ancien format texte `question = réponse` reste accepté.

---

## 4. Commandes en discussion

| Commande | Effet |
|---|---|
| texte libre | poser une question |
| `/apprendre Q = R` | apprendre une nouvelle réponse (un seul exemple) |
| `/sens mot = expression` | expliquer un mot inconnu par une expression connue (ex. `/sens ok = d'accord`, `/sens slt = salut`) |
| `/corriger R` · `/bien` | corriger / renforcer la dernière réponse |
| `/dormir` | consolider la mémoire |
| `/lire fichier.jsonl` | apprendre un fichier de fiches |
| `/lire livre.txt` | **lire un texte libre** (livre, notes, article) : ses phrases rejoignent la mémoire de lecture. Pour un PDF : exportez-le d'abord en `.txt` (Aperçu → Exporter) |
| `/genSentance [N] [T]` | invente N questions (mots connus recombinés) et y répond, puis génère N phrases libres où le cortex tire chaque mot au hasard (température T, 0,8 par défaut) |
| `/kill` | **efface toute la mémoire** et supprime `cerveau.snn` (confirmation demandée ; le tissu reste mature) |
| `/stop` | arrêt immédiat **sans sauvegarde** |
| `/quiz N` · `/stats` · `/sauver` · `/quitter` | tester · état · sauvegarde · quitter (avec sauvegarde) |

---

## 5. Banc d'essai (`--bench`)

`cargo run --release -- --bench` écrit `bench/rapport.md`, `bench/details.csv` (une ligne par
question) et `bench/resume.json`. Le banc ne modifie pas `cerveau.snn`.

| Famille | Mesures |
|---|---|
| Mémorisation | exactitude sur les questions apprises |
| **Généralisation** | exactitude et F1 au niveau des mots sur les **variantes jamais vues** |
| Par catégorie | exactitude par thème, **macro-moyenne** (chaque thème compte pareil) et micro-moyenne |
| **Abstention** | sur les faits `hors` et les `piege` : taux d'abstention, taux de réponses inventées |
| Sélectivité | couverture (% de questions auxquelles il répond) et précision quand il répond |
| Calibration | exactitude par tranche de confiance du cortex, **ECE** |
| **Apprentissage continu** | rappel après un seul exemple, après sommeil, et **oubli** de l'ancien savoir |
| **Prudence** | pour prudence = 0 ; 0,25 ; 0,5 ; 0,75 ; 1 : abstentions, suppositions (et suppositions justes), affirmations fausses |
| Efficacité | latence, impulsions, événements synaptiques, comparaison avec un calcul dense, énergie théorique (45 nm, Horowitz 2014) |

**Une réponse est juste** si elle est identique à la référence une fois la casse, les accents et la
ponctuation ignorés (exact match). Le F1 au niveau des mots mesure la proximité partielle.

### Effet de la supposition et de la prudence (petit cerveau de test, sans Wikidata)

| Prudence | Hors : abstentions | Hors : suppositions | dont justes | Hors : affirmations fausses |
|---|---|---|---|---|
| 0 | 30 % | 70 % | 3 % | **0 %** |
| 0,5 | 35 % | 65 % | 3 % | **0 %** |
| 1 | 100 % | 0 % | 0 % | **0 %** |

Avec la supposition annoncée et le rappel plus strict (0,85), **les affirmations fausses passent de 43 % à 0 %** :
ce qu'il ne sait pas est présenté comme une supposition ou comme « je ne sais pas ». Les suppositions justes
restent rares, ce qui est attendu pour des faits isolés (une capitale ne se devine pas).

### Résultats mesurés (machine de test, 2 cœurs, 30 k neurones / 15 M synapses, 3 031 faits)

*Mesures faites avant l'ajout de la supposition, de la lecture et du rappel plus strict : relancez
`--bench` pour des chiffres à jour.*

Naissance en 28 min (3 031/3 031 souvenirs consolidés), fichier `cerveau.snn` de 634 Mo.

| Jeu | N | Exactitude | Macro | Couverture | Précision quand il répond |
|---|---|---|---|---|---|
| Mémorisation | 400 | **100 %** | 100 % | 100 % | 100 % |
| Généralisation (variantes jamais vues) | 400 | **61 %** | 47,7 % | 72 % | 84,7 % |
| Hors-connaissance + pièges (doit s'abstenir) | 121 | **57 %** d'abstentions | 77,8 % | — | 43 % de réponses inventées |

| Apprentissage continu (20 faits nouveaux) | |
|---|---|
| Rappel après **un seul exemple** | **100 %** |
| Rappel après sommeil | **100 %** |
| Oubli de l'ancien savoir | **0 point** |

Efficacité : 147 ms par réponse sur un cœur, 4 % de neurones actifs par pas, énergie théorique
89 fois inférieure à un calcul dense équivalent.

**Lecture critique, par source de réponse** (colonne `source` de `details.csv`) :
- les 400 réponses de mémorisation viennent **toutes du cortex**, c'est-à-dire du chemin à impulsions ;
- en généralisation, **toutes les bonnes réponses (244) viennent de l'hippocampe** ; le cortex n'a
  répondu avec assurance à **aucune** variante ;
- les 43 % de réponses inventées hors-connaissance sont **toutes** des faux rappels de l'hippocampe,
  surtout sur les questions modèles (« En quelle année est né X ? » rappelle le souvenir d'un autre lauréat).

Autrement dit : **le réseau à impulsions mémorise parfaitement mais ne généralise pas** ; la tolérance aux
reformulations vient de la mémoire associative. Piste d'amélioration immédiate : exiger que les mots rares
(noms propres) de la question correspondent tous avant d'accepter un rappel.

---

## 6. Architecture

```
question ──► perception (casse, accents, apostrophes, ponctuation normalisés)
   │
   ├──► couche d'entrée ──► HIPPOCAMPE (1 essai, habituation, index inversé)
   │                               │ rejeu pendant le sommeil (priorisé)
   ▼                               ▼
TISSU À IMPULSIONS ──► population de projection ──► codes k-WTA ──► CORTEX ──► mot suivant
200 k LIF, 200 M synapses      24 k neurones          rapide · lent · contexte    règle locale
```

- **Tissu** : neurones LIF, seuil adaptatif, période réfractaire, loi de Dale (80 % E / 20 % I), poids
  en 1/√K (réseau équilibré), homéostasie parallèle (activité cible 4 %), propagation par événements,
  poids quantifiés sur 1 octet.
- **Lecture** : trois codes creux « k-gagnants » (1,25 % de la population de projection) : trace rapide
  (le mot), trace lente (la phrase), contexte (la question, maintenue comme une mémoire de travail).
- **Cortex** : règle locale à trois facteurs (Δw = −η · activité · erreur, normalisée), blocs de
  256 mots, seules les lignes actives sont lues ou écrites, parallèle sans verrou.
- **Hippocampe** : mémoire épisodique en un essai, qui lit la couche d'entrée (rôle du cortex
  entorhinal), avec habituation : les mots fréquents pèsent moins.
- **Sommeil** : états du tissu mis en cache, rejeu entrelacé (anti-oubli), autoévaluation, rejeu
  priorisé des souvenirs fragiles. **Sieste rapide** automatique après 5 nouveautés : elle ne rejoue que
  les souvenirs récents et 300 anciens tirés au hasard (une vingtaine de secondes au lieu de plusieurs
  minutes) ; le sommeil complet reste disponible avec `/dormir`.
- **Garde-fous de la supposition** : une faute de frappe (« appels » pour « appelles ») est tolérée, mais un vrai
  mot nouveau (« youtube ») ne l'est pas ; une reformulation ne doit perdre aucun mot porteur de sens ; et il ne
  devine jamais par analogie des faits sur lui-même ou sur la conversation. Une simple reformulation est
  affichée comme « j'ai compris … ».
- **Métacognition** : signal de nouveauté *doux* (un mot inconnu empêche la réponse par cœur du cortex,
  mais l'hippocampe peut encore reconnaître la question : il affiche alors « j'ai compris … »),
  confiance minimale, garde-fou anti-boucle.

## 7. Ce qui est vraiment « à impulsions », et ce qui ne l'est pas

| Composant | Nature |
|---|---|
| Tissu (200 k neurones LIF, synapses, homéostasie) | **SNN réel** : simulation pas à pas, propagation par événements |
| Codes k-WTA lus par le cortex | dérivés des **traces d'impulsions** |
| Cortex de lecture | neurones **non impulsionnels** (sortie softmax en flottants), règle locale ; c'est la lecture classique d'une *liquid state machine* |
| Hippocampe | **pas simulé en neurones** : produit scalaire des motifs d'entrée, calculé dans l'espace des mots avec un index inversé (mathématiquement presque équivalent, mais symbolique) ; quand il répond, il **restitue la réponse stockée** |
| Mémoire de lecture | **symbolique** : recherche pondérée de la phrase lue la plus informative ; il **cite**, il ne comprend pas |
| Supposition | gabarit construit **symboliquement** (alignement de mots) ; le **choix du candidat** est fait par le cortex à partir de l'activité du tissu à impulsions |
| Perception (accents, casse), signal de nouveauté, garde-fou anti-boucle, seuils de décision | **règles symboliques** |
| Cache des états pendant le sommeil | raccourci de calcul, exact car le tissu est fixe |

Aucun modèle pré-entraîné, aucun LLM caché, aucun appel réseau : tout ce qu'il sait vient des fiches
de `donnees/`, apprises à sa naissance.

## 8. Limites (honnêtement)

- Ce n'est **pas** un modèle de langage : il restitue et reconnaît ses connaissances, même mal
  formulées, mais il ne compose pas de réponse nouvelle par raisonnement. Le score de **généralisation**
  le montre clairement.
- Le tissu est un **réservoir fixe** (*liquid state machine*) : seuls le cortex et l'hippocampe apprennent.
- Il ne lit pas de texte libre : il lui faut des fiches question / réponse.
- L'énergie « SNN » est **théorique** : sur CPU, le gain réel est faible ; il faudrait une puce neuromorphique.

## 9. Pistes de recherche

1. Hippocampe en vrais neurones à impulsions (réseau attracteur type Hopfield), et rappel plus strict sur les mots rares.
2. Tissu plastique (STDP, e-prop) avec recalcul du cache à chaque sommeil.
3. Couche cachée à règle locale, ou gradients de substitution, pour la généralisation compositionnelle.
4. Conversion d'un petit LLM en SNN (à la SpikingBrain), puis greffe de l'hippocampe et du sommeil.
5. Extraction de faits depuis du texte (Wikipédia) pour une vraie auto-alimentation.
6. Noyaux Metal pour le cortex sur le GPU du M4.

## Références

- Maass, Natschläger & Markram (2002), *Real-time computing without stable states*.
- McClelland, McNaughton & O'Reilly (1995), *Why there are complementary learning systems…*.
- Dasgupta, Stevens & Navlakha (2017), *A neural algorithm for a fundamental computing problem*.
- Turrigiano (2008), *The self-tuning neuron*. van Vreeswijk & Sompolinsky (1996), réseaux équilibrés E/I.
- Bellec et al. (2020), e-prop. Neftci, Mostafa & Zenke (2019), gradients de substitution.
- Horowitz (2014), *Computing's energy problem (and what we can do about it)*, ISSCC.
- Pan et al. (2025), *SpikingBrain*. Wikidata (CC0) : https://www.wikidata.org

## Licences et crédits

- **Code** : licence MIT (voir `LICENSE`).
- **Données** : fiches rédigées et données Wikidata (faits et lexèmes) sous **CC0** ; extraits de romans du
  **domaine public** (Project Gutenberg, en-têtes retirés) ; chaque fiche indique sa source.
- **Développement** : projet conçu et écrit avec l'aide de **Claude** (Anthropic), à partir des idées, des tests
  et des retours de son auteur.
