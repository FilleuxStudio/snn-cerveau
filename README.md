# 🧠 snn-cerveau v5.1 — « Leffy » : un cerveau à impulsions qui comprend, raisonne, converse et dort intelligemment

Un cerveau artificiel **à impulsions** (SNN) écrit en Rust **sans aucune dépendance** :
**100 000 neurones et 30 millions de synapses** par défaut (réglage économe : **≤ 8 Go de RAM**,
réponse visée **< 155 ms** sur un CPU récent), environ **38 000 fiches** (culture générale, informatique
et cloud, moteurs, dictionnaire, Wikidata, conversation), **12 extraits de romans du domaine public**
en mémoire de lecture, un persona (Leffy), une **conscience fonctionnelle** (v4) et un **banc d'essai** complet.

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

### Nouveau en v4 : conscience fonctionnelle et réflexion

La v4 n'a **pas** de conscience au sens d'une expérience vécue (personne ne sait la créer ni la
mesurer). Elle imite quatre **mécanismes** que les neurosciences associent à la conscience, et le banc
d'essai mesure s'ils améliorent l'apprentissage et le raisonnement (voir § 5 bis). Code : `src/conscience.rs`.

| Mécanisme | Théorie | Ce que fait Leffy |
|---|---|---|
| **Espace de travail global** | Baars, Dehaene | cortex, hippocampe, lecture et supposition proposent chacun une réponse ; elles entrent en compétition (softmax), et une seule « s'allume » (*ignition*) si elle est fiable **et** dominante. Deux pistes fortes qui se contredisent : pas d'ignition, il doute. |
| **Modèle de soi / métacognition** | théories d'ordre supérieur | pour chaque module, une régression logistique estime « ai-je raison ? » à partir de son état interne (confiance brute, accord entre modules, vérification, substitution d'un mot rare, compétence dans la catégorie…). Elle remplace les seuils fixes de la v3 et apprend **pendant le sommeil** en s'auto-évaluant, et grâce à `/bien` et `/corriger`. |
| **Attention → apprentissage** | neuromodulation (acétylcholine, dopamine) | pendant le sommeil, à budget de calcul **égal**, les souvenirs surprenants (que le cortex prédit mal) sont rejoués davantage ; un fait nouveau et surprenant laisse une trace plus forte. |
| **Réflexion** | parole intérieure | sans ignition, jusqu'à 3 cycles internes : il se **reformule** la question (sans politesses ni tics), cherche par **mots-clés**, fait **vérifier** chaque piste par le cortex, puis relance la compétition. Pendant le sommeil, il cherche aussi ses **contradictions**. |

Équations principales :

$$\hat p_m = \sigma(W_m \cdot x), \qquad w_i = \frac{e^{\beta\,\mathrm{logit}\,\hat p_i}}{\sum_j e^{\beta\,\mathrm{logit}\,\hat p_j}}, \qquad \text{ignition} \iff \hat p_{g} \ge \theta \ \text{et}\ w_{g} > \tfrac12$$

avec θ = 0,35 + 0,3 × prudence et β = 2. La métacognition apprend par descente de gradient sur
la log-vraisemblance, la surprise sur soi est ε = |y − p̂|, et la saillance d'un souvenir vaut
1 − min p(bon mot) selon le cortex.

**Auto-évaluation (sommeil)** : Leffy se pose trois sortes de questions sur ses propres souvenirs :
exactes, abîmées ou dites « à l'oral » (« dis-moi, … », un mot fréquent en moins), et des **faux voisins**
(le mot rare remplacé par celui d'un autre souvenir : « Quelle est la capitale du Japon ? » posée
à partir du souvenir sur l'Espagne, où répondre « Madrid » serait faux). Il observe ce que proposent
ses modules et apprend **quand se fier à chacun**.

Commandes : `/pourquoi` (ou « pourquoi ? ») décrit l'état interne **réel** de la dernière réponse,
`/conscience` affiche le modèle de soi, `/contradictions` liste les contradictions trouvées.
Option `--sans-conscience` pour revenir au comportement de la v3, `--reflexion K` pour le nombre de cycles.


## Historique des versions : ce que chaque version a amélioré

| Version | Problème de la version précédente | Amélioration |
|---|---|---|
| **v1** | — | Premier cerveau à impulsions en Rust : neurones LIF (seuil adaptatif, période réfractaire, loi de Dale 80/20), réservoir fixe à propagation événementielle, **cortex** de lecture (règle locale), **hippocampe** qui retient en un exemple, **sommeil** (rejeu) pour consolider, discussion en terminal. Quelques centaines de questions simples. |
| **v2** | Trop petit, trop peu de savoir | Architecture refondue pour **100 000 neurones / 100 M synapses**, normalisation 1/√K et homéostasie, codes creux k-WTA (traces rapide, lente, contexte), ~900 faits de culture générale, README scientifique. |
| **v3** | Mémoire trop gourmande, pas de mesure, pas de personnalité | Synapses compactes (**5 octets** : cible + poids u8 avec table), population de lecture, **250 000 neurones / 300 M synapses dans 4–5 Go**. Persona **Leffy**. Format **JSONL normalisé** et sourcé, scripts **Wikidata** (CC0), dictionnaire, textes du domaine public. **Banc d'essai** (exactitude, macro, F1, abstention, calibration, un essai, oubli, énergie). **Supposition par analogie**, prudence, **mémoire de lecture** (citations), sieste rapide, `/kill`, `/stop`, `/genSentance`. Ensuite : jeu de données porté à **2 Mo par fichier** (reformulations, sans mention d'IA externe), **ajustement automatique au budget RAM**, barre de progression des états du tissu. |
| **v4** | Seuils de décision fixés à la main ; aucune idée de sa propre fiabilité ; aucun moyen d'expliquer ses réponses ; naissance silencieuse pendant des heures sur un gros cerveau | **Conscience fonctionnelle** (`src/conscience.rs`) : espace de travail global (compétition et *ignition*), **modèle de soi** qui apprend quand se fier à chaque module (auto-évaluation pendant le sommeil, `/bien`, `/corriger`), attention qui module le rejeu, **réflexion** en plusieurs cycles (reformulation, mots-clés, vérification), distinction **familiarité / souvenir précis**. Introspection : `/pourquoi`, `/conscience`, `/contradictions`. **Mesuré** : généralisation 35 % → 55 %, erreurs affirmées 3,1 % → 2,4 %, calibration ×4 (§ 5 bis). Progression **en %** pendant les époques et l'auto-test, auto-test **par échantillon** (≈ 12× plus rapide sur un gros cerveau). Nouveaux réglages par défaut **économes** : 100 000 neurones, 30 M synapses, lecture 12 000, budget 8 Go. |
| **v4.5** | Chaque question était traitée seule : « elle », « sa capitale », « et de l'Espagne ? » ou « comment je m'appelle ? » n'avaient aucun sens pour lui | **Mémoire de discours** (`src/discours.rs`) : repère les groupes nominaux (noms propres, noms, **genre et nombre**, **adjectifs** rattachés au bon nom) grâce à un lexique de 32 000 formes (lexèmes Wikidata) ; mémoire de travail à **saillance qui fuit** (comme un neurone LIF) ; **résolution** des pronoms sujets et compléments (il, elle, l'), de l'inversion (« est-elle sortie »), des possessifs (« sa capitale »), de « ça » et des **questions elliptiques** (« Et de l'Espagne ? ») ; **modèle de l'interlocuteur** (prénom, ville, âge, ce qu'il possède et ses couleurs, ses préférences, le nom de son chien…), gardé dans la sauvegarde. Commandes `/contexte`, `/oublie` ; `/pourquoi` explique aussi la résolution. Dialogues de test dans le banc d'essai. **Auto-test du sommeil exact et rapide** : il lit le cache des états du tissu au lieu de re-simuler le tissu (quelques minutes au lieu d'heures, sur tous les souvenirs). |
| **v5** | Aucun sens des mots (« fabrique » ≠ « produit »), aucune déduction (« le pays du constructeur de la Clio »), pas de oui/non ni de négation ; naissance gourmande | **Sémantique** (`src/semantique.rs`) : **vecteurs de sens** appris en une passe par indexation aléatoire (vecteurs creux ±1, sans rétropropagation) + morphologie + synonymes ; **rappel par le sens** dans l'espace de travail ; **graphe de 9 900 faits** (sujet → relation → objet) extrait des données, **raisonnement en chaîne**, **vérification oui/non** et **négation** ; nouveau module « raisonnement » dans la conscience. **Naissance optimisée** : cache des états **compact** (4 octets au lieu de 8 : −50 % de RAM pour le cache), rejeu échantillonné des souvenirs déjà consolidés, **arrêt anticipé** des époques. **Mesures en Python** (`outils/mesures.py`) : courbes d'apprentissage, compréhension, raisonnement, coûts (§ 5 ter). |
| **v5.1** | Sieste automatique tous les 5 souvenirs, en pleine conversation, et chaque sommeil rejouait toute la mémoire | **Sommeil intelligent** : **pression de sommeil** (homéostasie, monte avec la surprise de chaque fait appris) ; Leffy dit qu'il est fatigué et **dort à la fin de la conversation** (au revoir, `/quitter`, `/dormir`) ; il ne rejoue que les **nouveaux souvenirs, leurs voisins** (proches par les mots ou le sens, risque d'interférence) et un petit échantillon d'anciens ; il vérifie que rien n'a été oublié et renforce un voisin bousculé. Ce qui reste à ranger est sauvegardé. `/dormir complet` pour tout rejouer. |

### Nouveau en v5.1 : un sommeil intelligent

Avant, Leffy faisait une sieste automatique tous les 5 nouveaux souvenirs, en pleine conversation. Maintenant
il dort **comme un être vivant** : à la fin de la discussion, et seulement s'il a appris quelque chose.

```
toi > /apprendre Quelle est la couleur de la Ferrari de Dimitri ? = La Ferrari de Dimitri est rouge.
toi > /apprendre Quel est le moteur de la 205 de Dimitri ? = La 205 de Dimitri a un moteur de 1,9 litre.
toi > Tu es fatigué ?
snn > Un peu. J'ai 2 nouveaux souvenirs à ranger (fatigue 65 %) : je dormirai à la fin de notre discussion.
toi > Au revoir !
snn > 😴 J'ai appris 2 choses pendant notre discussion, je suis un peu fatigué… je vais dormir un peu pour bien les retenir.
snn > 😊 Bien dormi ! J'ai retenu 2/2 nouvelles choses. (… s, … voisins vérifiés, sans tout réapprendre)
💾 sauvegardé
```

**Pression de sommeil (homéostasie).** Comme l'adénosine qui s'accumule dans le cerveau pendant l'éveil, une
pression monte à chaque fait appris : `1 + surprise`, où la surprise est ce que le cortex ne savait pas encore
prédire. Une correction ajoute ½. La fatigue (`pression / 2 × seuil`) devient un trait de la métacognition ;
« tu es fatigué ? » reçoit une réponse vraie, tirée de cet état. Si la pression devient très forte en pleine
conversation, Leffy le dit, mais il ne s'endort pas au milieu de la discussion.

**Quand il dort.** À un au revoir (« au revoir », « bonne nuit », « à demain », « je dois y aller »…), à `/quitter`
ou à `/dormir`, s'il a appris quelque chose depuis son dernier sommeil. Ce qui reste à ranger est sauvegardé :
après un arrêt brutal, il s'en souvient au démarrage suivant.

**Ce qu'il rejoue : pas tout.**
1. les **nouveaux souvenirs** (3 fois tant qu'ils ne sont pas rangés dans le cortex) ;
2. leurs **voisins**, proches par les mots ou par le sens. Ce sont eux que le nouvel apprentissage risque de
   bousculer (interférence) ;
3. un petit **échantillon d'anciens souvenirs** (répétition entrelacée, contre l'oubli) ;
4. au passage, jusqu'à 500 anciens souvenirs encore mal consolidés.

Il **vérifie** ensuite, de façon exacte et sans re-simuler le tissu, que les nouveaux sont rangés et que les voisins
n'ont rien perdu. Un voisin bousculé est rejoué deux fois plus au cycle suivant (4 cycles au plus, avec arrêt
anticipé des époques). Le tissu de neurones n'est simulé que pour les nouveaux souvenirs ; tout le reste est déjà
en cache. `/dormir complet` rejoue toute la mémoire, comme avant.

**Mesuré** (même cerveau de test, 1 050 souvenirs, 20 faits nouveaux appris en un exemple, puis sommeil) :

| | v5 : sommeil complet | v5.1 : sommeil intelligent |
|---|---|---|
| Durée du sommeil | 235 s | **73 s** (3,2× plus court) |
| Travail (jetons rejoués) | 101 464 | **15 714** (6× moins) |
| Nouveaux faits rangés dans le cortex | 20/20 | 20/20, en 1 cycle |
| Rappel des nouveaux faits après le sommeil | 100 % | 100 % |
| Ancien savoir avant → après (oubli) | 100 % → 100 % | 100 % → 100 % (27 voisins vérifiés, 0 bousculé) |

L'économie grandit avec la mémoire : avec les 38 000 souvenirs du jeu complet, un sommeil complet rejoue environ
3,6 millions de jetons, alors qu'un sommeil intelligent après une conversation n'en rejoue que quelques dizaines
de milliers. Le temps restant est surtout l'auto-évaluation de la conscience (`--auto-eval`, un tiers des
questions pour un sommeil intelligent).

### Nouveau en v5 : comprendre le sens et raisonner

```
toi > Quelle marque produit la Renault Clio ?           (« marque », « produit » : jamais vus dans cette question)
      → le sens de la question rappelle « Quel constructeur fabrique la Renault Clio ? »
toi > De quel pays vient le constructeur de la Fiat Barchetta ?
snn > 🧩 Italie : la Fiat Barchetta est fabriquée par Fiat, et Fiat vient d'Italie.   [j'ai déduit de mes faits (2 étapes)]
toi > Est-ce que Paris n'est pas la capitale de l'Italie ?
snn > 🧩 Oui, Paris n'est pas la capitale de l'Italie : La capitale de l'Italie est Rome.
toi > /proches voiture
🧭 Mots proches de « voiture » par le sens : automobile, véhicule, auto, bagnole, …
```

**1. Vecteurs de sens (sémantique distributionnelle).** Un mot se définit par ses voisins. Chaque mot reçoit
un *index* fixe : 8 composantes ±1 parmi 512, un vecteur creux qui ressemble à un motif d'impulsions. Son
**vecteur de sens** est la somme des index des mots qui l'entourent dans les souvenirs et les romans lus
(fenêtre ±3, mots fréquents atténués) : c'est l'**indexation aléatoire** (Kanerva, Sahlgren). On y ajoute la
morphologie (« fondé » ≈ « fondateur ») et des synonymes (`donnees/synonymes.tsv`). Il n'y a ni rétropropagation
ni GPU : une seule passe de quelques secondes, refaite à chaque démarrage. Le sens d'une phrase est la somme
des sens de ses mots, pondérée par leur rareté :

$$\vec{m} = \mathrm{norm}\Big(\sum_{u \in \text{voisins}(m)} \frac{\vec{i}_u}{d \cdot \ln(2 + f_u)}\Big), \qquad \vec{q} = \mathrm{norm}\Big(\sum_{m \in q} \mathrm{idf}(m)\,\vec{m}\Big)$$

L'espace de travail reçoit alors une nouvelle piste, le **rappel par le sens** : le souvenir dont la question
est la plus proche en cosinus, même sans mot en commun. La métacognition apprend, pendant le sommeil, quand s'y
fier. Elle s'auto-évalue aussi avec des questions où un mot est remplacé par un synonyme.

**2. Graphe de faits et raisonnement.** `outils/graphe.py` extrait **9 900 triplets** *sujet → relation → objet*
des fiches d'**entraînement** (constructeurs, pays, capitales, préfectures, régions, films, œuvres, langages…).
La question est analysée en une **entité** (le plus long nom connu) et une **chaîne de relations** (par des mots
déclencheurs : « pays », « vient », « constructeur », « fabrique », « capitale »…), appliquée de l'intérieur vers
l'extérieur :

$$\text{« le pays du constructeur de la Clio »} \;=\; \text{pays}\big(\text{constructeur}(\text{Clio})\big)$$

Le **raisonnement** devient le 5e module de l'espace de travail ; sa réponse donne les étapes de la déduction.
**Vérification** : « Est-ce que Y est la capitale de X ? » donne oui ou non, avec la preuve. **Négation** :
« … n'est pas … » inverse la conclusion.

Limites honnêtes : le graphe ne contient que les faits **appris**, avec des relations simples. La compréhension
d'un texte libre (construire le graphe d'un roman) et une logique plus riche (« si… alors », quantificateurs)
restent à faire. Les vecteurs de sens rapprochent des mots employés de la même façon, ce qui inclut parfois des
contraires (« chaud » / « froid »). `--sans-semantique` désactive la brique.

### Optimisations de la naissance (v5)

Pendant les cycles de sommeil, **les neurones et les synapses du tissu ne sont pas re-simulés** : leurs états
sont calculés une seule fois par souvenir (étape « états du tissu »), puis seul le cortex apprend. Les gains
portent donc sur ce cache et sur le sommeil :

| Optimisation | Effet |
|---|---|
| **Cache compact** : indice sur 17 bits + valeur en bfloat16 sur 15 bits, soit 4 octets au lieu de 8 | −50 % de RAM pour le cache (≈ 1,6 → 0,8 Go avec les données complètes), sommeil plus rapide car il y a moins de mémoire à parcourir |
| **Rejeu échantillonné** : après le 1er cycle, un souvenir déjà consolidé n'est rejoué qu'environ 1 fois sur 3 | cycles suivants environ 2 fois plus courts ; l'auto-test vérifie qu'il n'y a pas d'oubli |
| **Arrêt anticipé des époques** dès que la surprise baisse de moins de 3 % d'une époque à l'autre | évite des époques inutiles |
| **Auto-test exact par le cache** (depuis la v4.5) | quelques minutes au lieu de plusieurs heures sur un gros cerveau |

Tout reste en Rust standard, sans dépendance : même code sur **Mac (ARM, puces Apple M)** et **PC (x86, Intel/AMD)**,
Windows ou Linux. La sémantique ajoute environ 100 à 150 Mo de RAM avec les données complètes.

### Nouveau en v4.5 : mémoire de la conversation

```
toi > J'ai une vieille Peugeot 205 rouge.
toi > Elle a quel moteur ?
      🔗 je comprends : « Ma Peugeot 205 a quel moteur ? »
toi > De quelle couleur est ma voiture ?
snn > Si tu parles de ta Peugeot 205 : elle est rouge.   [mémoire de la conversation]
toi > Quelle est la capitale de l'Italie ?
toi > Et de l'Espagne ?
      🔗 je comprends : « Quelle est la capitale de l'Espagne ? »
toi > Parlons de Porsche.
toi > Qui l'a fondée ?
      🔗 je comprends : « Qui a fondé Porsche ? »
```

Fonctionnement (`src/discours.rs`) :

1. **Analyse** : chaque phrase est découpée en groupes nominaux (déterminant, noms ou noms propres,
   adjectifs). Le genre et le nombre viennent du déterminant (« une », « la », « les »…) ou du
   **lexique grammatical** `donnees/lexique.tsv` (32 000 formes de noms et d'adjectifs, lexèmes Wikidata,
   CC0, régénéré par `python3 outils/lexique.py`). Les adjectifs sont rattachés au nom du groupe
   (« une vieille 205 rouge ») ou au sujet après « est » (« ma voiture est rouge »).
2. **Mémoire de travail** : chaque entité a une saillance qui monte de 1 quand on en parle (½ pour un nom
   commun générique ou une réponse de Leffy) et **fuit** de 40 % à chaque tour, comme le potentiel d'un
   neurone LIF. La plus saillante est le sujet en cours (`/contexte`).
3. **Résolution** : le pronom est remplacé par l'entité la plus saillante dont le **genre et le nombre
   s'accordent**, puis la question réécrite est envoyée au cerveau. Tout le reste (hippocampe, cortex,
   conscience) en profite sans changement.
4. **Interlocuteur** : ce que la personne dit d'elle est gardé à part (et sauvegardé), pour répondre aux
   questions sur elle-même au lieu de « je ne peux pas le savoir ». `/oublie` l'efface.

**Mesuré** (banc d'essai, même petit cerveau de test que la v4, 210 dialogues générés par
`outils/dialogues.py`) :

| Type | Dialogues | Références bien résolues | Bonnes réponses SANS mémoire | Bonnes réponses AVEC mémoire |
|---|---|---|---|---|
| complement | 40 | 100.0 % (40/40) | 2.5 % | 100.0 % |
| ellipse | 40 | 100.0 % (40/40) | 97.5 % | 100.0 % |
| interlocuteur | 100 | — | 0.0 % | 100.0 % |
| possessif | 30 | 100.0 % (30/30) | 0.0 % | 100.0 % |
| **Total** | 210 | | 19.0 % | 100.0 % |

Sans mémoire, la seconde question (« Quelle est sa capitale ? », « Qui l'a fondé ? ») n'a pas de sens
pour lui ; avec, la référence est retrouvée et la bonne réponse suit. Les ellipses marchaient déjà
presque toutes sans mémoire : le titre ou le nom propre suffit à l'hippocampe. **Prudence** : ces dialogues
sont construits sur des modèles de phrases que les règles connaissent. Une vraie conversation est plus
variée, et le taux réel sera plus bas. Vérifiez sans cerveau avec `cargo run --release -- --test-discours`.

Limites : les règles couvrent les formes les plus courantes du français parlé (pronoms sujets et
compléments, inversion, possessifs, ellipses). Les références plus subtiles (« le premier », « l'autre »,
les antécédents dans une phrase longue) ne sont pas encore traitées. `--sans-discours` désactive la brique.

---

## 1. Démarrage (MacBook Pro M4 Pro, PC Windows ou Linux)

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh   # une seule fois
cd snn-cerveau-v5.1
cargo run --release              # 1er lancement : naissance + entraînement, puis discussion
```

Le cerveau entraîné est sauvegardé dans `cerveau.snn` et rechargé aux lancements suivants (quelques
secondes) : les tailles choisies à la naissance y sont enregistrées.

**Durée de la première naissance** avec les réglages par défaut et les 14 Mo de données (estimation pour un
MacBook Pro M4 Pro, à partir des temps mesurés en v3 sur la même machine) : environ **10 à 20 min** de calcul des
états du tissu, puis **environ 1 h à 1 h 15 par cycle de sommeil** (8 époques ; en général 2 à 3 cycles), puis
quelques minutes d'auto-évaluation. Comptez **2 h 30 à 4 h** en tout, une seule fois ; la progression
s'affiche en %. Pour aller plus vite : `--epoques 4` (≈ deux fois moins de temps de sommeil), ou
`--lecture 8000` (cortex plus léger).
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
| `--neurones N` | taille du tissu | 100 000 |
| `--synapses K` | synapses **par neurone** (total = neurones × K) | 300 (→ 30 M) |
| `--lecture N` | neurones de projection lus par le cortex (réduit automatiquement si `--ram` est dépassé) | 12 000 |
| `--activite PCT` | activité cible de l'homéostasie (ex. `--activite 6`) | 4 % |
| `--prudence P` | 0 = suppose souvent, 1 = ne suppose jamais | 0,5 |
| `--k-adaptatif` | le nombre de neurones lus par le cortex suit l'activité (4 % → 1,25 % lus, 6 % → 1,9 %…) | fixe |
| `--bench-rapide` | banc d'essai sans balayage de prudence ni apprentissage continu | — |
| `--ram GO` | budget mémoire | 8 |
| `--sans-conscience` | comportement de la v3 (règles fixes) | — |
| `--reflexion K` | cycles de réflexion maximum | 3 |
| `--auto-eval N` | questions d'auto-évaluation par sommeil | 300 |
| `--sans-discours` | désactive la mémoire de conversation (v4.5) | — |
| `--sans-semantique` | désactive les vecteurs de sens et le raisonnement (v5) | — |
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

### Conseil de taille : le compromis mémoire / CPU

La taille du tissu **n'améliore pas les réponses** (voir le balayage ci-dessus et le banc d'essai : la
mémorisation est de 100 % dès 20 000 neurones). Elle coûte en revanche du temps : **le temps de réponse est
proportionnel au nombre de synapses**, car le tissu est simulé pour chaque mot. La mémoire, elle, part surtout
dans le **cortex** (neurones de lecture × vocabulaire).

| Réglage | Synapses | RAM estimée (14 Mo de données) | Réponse (M4 Pro, estimation) |
|---|---|---|---|
| **Défaut v4** : `--neurones 100000 --synapses 300 --lecture 12000` | 30 M | ≈ 4,7 Go | ≈ 50–120 ms |
| Plus léger (CPU modeste) : `--synapses 200 --lecture 8000` | 20 M | ≈ 3,2 Go | plus rapide |
| Ancien défaut v3 : `--neurones 250000 --synapses 1200` | 300 M | ≈ 4,7 Go (lecture réduite à 8 500) | 0,4–1,7 s |

Vérifiez sur votre machine avec `cargo run --release -- --bench-rapide` (ligne « Latence moyenne / p95 »).
Si elle dépasse 155 ms : `--reinit --synapses 200`, ou `--reflexion 2` sans tout réentraîner.

### Ajouter les nouvelles données sans tout réentraîner

```
toi > /lire donnees/00-persona.jsonl
toi > /lire donnees/25-informatique.jsonl
```

Seules les fiches nouvelles ou modifiées sont apprises, suivies d'un sommeil complet.

### Où va la mémoire ? (budget 8 Go)

| Poste | Formule | Valeur par défaut (14 Mo de données) |
|---|---|---|
| Synapses | n × K × 5 octets (cible u32 + poids u8) | 30 M → **0,15 Go** |
| Cortex | (3 × lecture + 1) × vocabulaire × 4 octets | 36 001 × 20 250 mots → **≈ 2,9 Go** |
| Cache du sommeil | jetons × (3k + 1) × 8 octets, k = lecture / 80 | 453 000 × 451 → **≈ 1,6 Go** |
| **Total** | | **≈ 4,7 Go** |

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
python3 outils/lexique.py                # lexique grammatical (v4.5)
python3 outils/synonymes.py              # paires de synonymes (v5)
python3 outils/graphe.py                 # graphe de faits + tests sémantiques (v5)
python3 outils/dialogues.py              # dialogues de test (v4.5)
```

`construire_dataset.py --taille-mo 0.5` produit des fichiers plus petits (naissance plus rapide) ;
`--sans-reformulations` garde seulement les fiches de base. Une section Wikidata qui dépasse le délai du
serveur est ignorée : relancez simplement.

> ⚠️ **14 Mo de données, c'est ≈ 450 000 jetons** : avec l'ancien tissu de la v3 (250 000 neurones,
> `--lecture 32000`), le cortex (≈ 7,9 Go) et le cache des états du tissu (≈ 4,3 Go) dépassent largement le budget, et la naissance prend plusieurs heures.
> Les réglages par défaut de la v4 (100 000 neurones, 30 M synapses, lecture 12 000, 8 Go) sont
> calibrés pour ce jeu de données (≈ 4,7 Go estimés ; le cortex, 20 000 mots × 36 000 entrées, en est
> le plus gros poste).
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

## 5 bis. La conscience améliore-t-elle l'apprentissage et le raisonnement ? (mesuré)

Expérience : `outils/comparer_conscience.sh 300 --neurones 30000 --synapses 500 --lecture 8000`.
Même graine, même tissu, mêmes 2 393 fiches (300 par fichier + questions hors-connaissance),
banc d'essai complet, une fois avec `--sans-conscience` (règles fixes de la v3), une fois avec la conscience.
Machine de test à 2 cœurs.

Cerveau : 30000 neurones, 15000000 synapses, lecture 8000, 2120 souvenirs, vocabulaire 4590 mots.

| Mesure | Sans conscience (v3) | Avec conscience (v4) | |
|---|---|---|---|
| Mémorisation | 100.0 % | 99.8 % | = |
| Généralisation (questions jamais vues) | 35.2 % | 55.3 % | ✅ |
| Généralisation : précision quand il répond | 84.7 % | 98.5 % | ✅ |
| Généralisation : F1 mots | 0.378 | 0.555 | ✅ |
| Hors-connaissance : affirmations fausses | 3.1 % | 2.4 % | ✅ |
| Apprentissage en un essai | 100.0 % | 100.0 % | = |
| Rappel après sommeil | 100.0 % | 100.0 % | = |
| Oubli de l'ancien savoir (points) | 0.0 % | 0.0 % | = |
| Calibration : ECE toutes sources | 0.098 | 0.023 | ✅ |
| Métacognition : AUROC | 0.958 | 0.883 | |
| Latence moyenne (ms) | 100 | 136 | ⚠️ |

**Réflexion (v4)** : 35.5 % des questions ont demandé réflexion (1.70 cycles en moyenne) ; 15 résolues par la réflexion, dont 9 justes. Généralisation sans réflexion 53.8 % → avec 55.3 % ; affirmations fausses hors-connaissance 2.4 % → 2.4 %.

Courbe d'apprentissage (sans conscience), consolidés par cycle de sommeil : 100 % → 100 % (401040 jetons rejoués)

Courbe d'apprentissage (avec conscience), consolidés par cycle de sommeil : 100 % → 100 % (401608 jetons rejoués)


**Lecture honnête des résultats**

- **Raisonnement face aux questions jamais vues : nettement meilleur.** 55 % de bonnes réponses contre 35 %,
  avec 98,5 % de précision quand il répond. Mais sur ces 55 %, environ 37 points sont des réponses
  données comme **hypothèses** (« je ne suis pas sûr, mais je dirais… ») : il les propose sans les affirmer.
  Il affirme donc moins souvent que la v3, et il affirme mieux.
- **Moins d'erreurs présentées comme sûres** sur l'inconnu (2,4 % contre 3,1 %) et une **confiance bien mieux
  calibrée** (ECE divisée par 4) : quand il annonce 80 %, il a raison environ 80 % du temps.
- **Métacognition (AUROC) un peu plus basse** (0,88 contre 0,96). La v4 répond à beaucoup plus de questions
  difficiles, et trier le vrai du faux y est plus dur ; la v3 ne répondait qu'aux cas faciles.
- **Réflexion : petit gain** (+1,5 point de généralisation, sans erreur affirmée en plus) ; 35 % des questions
  la déclenchent.
- **Apprentissage en un essai, consolidation et oubli : identiques** (100 %, 100 %, 0). Sur ce petit jeu,
  les deux versions consolident tout dès le premier sommeil : l'avantage de l'attention (rejouer ce qui surprend)
  n'a pas pu se voir. Il faudrait un jeu où la consolidation est difficile (moins d'époques, plus de faits).
- **Coût** : réponses environ 35 % plus lentes (la réflexion), et une auto-évaluation à chaque sommeil
  (`--auto-eval N`, 300 questions par défaut).

**Ce qui a dû être corrigé pendant l'expérience (utile pour une thèse).** Une première version de la v4 affirmait
14 à 35 % de réponses fausses sur l'inconnu. Elle avait appris, en s'auto-évaluant, qu'un souvenir « à 75 %
ressemblant » est souvent juste. C'est vrai pour une reformulation, mais faux pour une question sur le
**même sujet avec une autre relation** (« Qui a réalisé ce film ? » contre « Quel prix a reçu ce film ? »).
Ses exercices ne contenaient pas assez de ces pièges : c'est un problème de **distribution des
auto-évaluations**. La solution retenue reprend la distinction **familiarité / souvenir précis** des
neurosciences : un souvenir seulement familier qui gagne la compétition est proposé comme hypothèse,
pas affirmé.

## 5 ter. Mesures de la v5 : apprentissage, compréhension, raisonnement, coûts

### v4.5 → v5, à réglages strictement identiques

Même graine, même tissu (`--neurones 30000 --synapses 500 --lecture 8000`), mêmes 2 393 fiches (300 par fichier),
banc d'essai `--bench-rapide --bench-max 600`, machine de test à 2 cœurs :

| Mesure | v4.5 | v5 | |
|---|---|---|---|
| Mémorisation | 99,8 % | 99,8 % | = |
| **Généralisation** (questions jamais vues) | 55,3 % | **71,5 %** | ✅ +16 points |
| Précision quand il répond | 98,5 % | 98,4 % | = |
| Affirmations fausses sur l'inconnu | 2,4 % | 2,4 % | = |
| Calibration (ECE, plus bas = mieux) | 0,023 | **0,017** | ✅ |
| **Déduction en 2 étapes** | 5,9 % | **88,2 %** | ✅ |
| **Vérification oui / non** | 0 % | **96,7 %** | ✅ |
| **Négation** | 0 % | **100 %** | ✅ |
| Synonymes (question connue, un mot changé) | 95 % | **100 %** | ✅ |
| Conversation (dialogues sur plusieurs tours) | 100 % | 100 % | = |
| **Naissance complète** | 1 223 s | **728 s** | ✅ −40 % |
|   dont cycle 1 / cycle 2 de sommeil | 217 s / 167 s | 204 s / **60 s** | ✅ |
|   dont auto-évaluation de la conscience | 401 s | **231 s** | ✅ |
| Consolidés après le sommeil | 2 098 / 2 100 | 2 088 / 2 100 | ⚠️ −10 (restent connus par l'hippocampe) |
| Temps de réponse moyen (1 cœur) | 154 ms | 217 ms | ⚠️ +41 % (pistes en plus à vérifier) |

Lecture honnête :
- Le gros gain vient du **raisonnement** (déduction, oui/non, négation : impossibles avant) et de la
  **généralisation** (+16 points, en partie grâce au rappel par le sens, en partie grâce à une auto-évaluation
  plus variée).
- Les réponses trouvées **seulement par le sens** sont proposées comme hypothèses (« je ne suis pas sûr, mais… »)
  sauf si un autre module les confirme. Sans cette règle, les affirmations fausses montaient à 9,6 % : le sens
  rapproche aussi des questions sur le même sujet mais d'une autre relation.
- Le rejeu échantillonné laisse 10 souvenirs sur 2 100 moins bien consolidés dans le cortex (ils restent
  restitués par l'hippocampe).
- Le temps de réponse augmente sur cette petite machine. Sur un CPU récent avec les réglages par défaut, il
  devrait rester sous 155 ms ; sinon, `--reflexion 2`.
- Les tests de déduction, de vérification et de négation sont générés à partir de modèles de phrases :
  `--test-semantique` donne 100 % sur ces modèles (sans cerveau, 194 tests). Une formulation plus libre
  marche souvent (« Le constructeur de la Fiat Barchetta, il vient de quel pays ? ») mais pas toujours
  (« La capitale de l'Italie, c'est bien Rome ? » donne le fait, pas « oui »).

### Courbes d'apprentissage (`outils/mesures.py`)

Le script fait naître des cerveaux sur 525, 1 050 et 2 100 souvenirs, lance le banc d'essai sur chacun et trace
les courbes (Python + matplotlib) :

```bash
python3 outils/mesures.py --tailles 75,150,300 --options "--neurones 30000 --synapses 500 --lecture 8000"
```

| Souvenirs | Mémorisation | Généralisation (sans → avec sémantique) | Synonymes (sans → avec) | Raisonnement (sans → avec) | Conversation | Affirmations fausses | Naissance | RAM max | Réponse | Énergie / réponse |
|---|---|---|---|---|---|---|---|---|---|---|
| 525 | 100.0 % | 62.3 % → 71.2 % | 67.5 % → 72.5 % | 0.0 % → 100.0 % | 100.0 % | 0.0 % | 291 s | 398 Mo | 196 ms | 84.0 µJ (118× moins qu'un réseau dense) |
| 1050 | 100.0 % | 66.5 % → 71.5 % | 82.5 % → 82.5 % | 0.0 % → 96.9 % | 100.0 % | 0.3 % | 402 s | 500 Mo | 201 ms | 101.0 µJ (109× moins qu'un réseau dense) |
| 2100 | 100.0 % | 67.8 % → 70.8 % | 95.0 % → 100.0 % | 1.3 % → 96.1 % | 100.0 % | 2.4 % | 624 s | 673 Mo | 207 ms | 132.2 µJ (101× moins qu'un réseau dense) |

![Courbe d'apprentissage](docs/mesures_v5/courbe_apprentissage.png)

![Compréhension et raisonnement, avec et sans sémantique](docs/mesures_v5/semantique.png)

![Sommeil : surprise par époque et consolidation par cycle](docs/mesures_v5/sommeil.png)

![Coûts : naissance, mémoire, temps de réponse, énergie](docs/mesures_v5/couts.png)

Ce que montrent les courbes : la mémorisation et la conversation restent à 100 %, la compréhension des
synonymes **progresse avec la quantité de savoir** (72 → 100 %, car les vecteurs de sens s'affinent), le
raisonnement reste au-dessus de 96 %, les affirmations fausses restent sous 2,5 %. Pendant le sommeil, la
surprise du cortex est divisée par 20 en 8 époques. Côté coûts, la naissance, la mémoire et l'énergie
augmentent **moins vite** que le savoir : énergie théorique d'environ 100 µJ par réponse, environ 100 fois
moins qu'un réseau dense équivalent.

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
