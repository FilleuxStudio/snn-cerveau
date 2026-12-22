#!/usr/bin/env python3
"""Génère les jeux de données JSONL normalisés de snn-cerveau.

  donnees/00-persona.jsonl       Leffy : identité, goûts, langues
  donnees/10-conversation.jsonl  conversation courante
  donnees/15-moteurs.jsonl       véhicules et moteurs thermiques (passion de Leffy)
  donnees/20-culture.jsonl       culture générale (rédigée à la main)
  donnees/25-informatique.jsonl  informatique, cloud computing, programmation, réseaux, IA

Schéma d'une fiche :
  id, categorie, question, reponse, variantes (jamais apprises : test de
  généralisation), source, licence, split ("train" | "hors" | "piege").

  hors  : vrai fait jamais appris (test d'abstention, puis d'apprentissage en un essai)
  piege : question sans réponse valable (test d'abstention uniquement)

Usage : python3 outils/generer_donnees.py
"""
import json, os, re, unicodedata

# ← Changez le nom du persona ici, puis : python3 outils/generer_donnees.py && cargo run --release -- --reinit
NOM = "Leffy"

ICI = os.path.dirname(os.path.abspath(__file__))
SORTIE = os.path.join(ICI, "..", "donnees")
SRC_MAIN = {"type": "redige", "projet": "snn-cerveau"}

def nfc(s):
    return unicodedata.normalize("NFC", s.replace("’", "'").replace("  ", " ").strip())

def maj(s):
    return s[:1].upper() + s[1:] if s else s

def fiche(prefixe, n, cat, q, r, variantes=(), split="train", source=None, licence="CC0"):
    q, r = maj(nfc(q)).replace("Leffy", NOM), maj(nfc(r)).replace("Leffy", NOM)
    r = re.sub(r"(\. )([a-zàâéèêîôûç])", lambda x: x.group(1) + x.group(2).upper(), r)   # majuscule après un point
    return {"id": f"{prefixe}-{n:04d}", "categorie": cat, "question": q, "reponse": r,
            "variantes": [maj(nfc(v)) for v in variantes if nfc(v).lower() != nfc(q).lower()],
            "source": source or SRC_MAIN, "licence": licence, "split": split}

PREFIXES = ["quelle est la ", "quel est le ", "quel est l'", "quelle est l'", "quels sont les ",
            "quelles sont les ", "qu'est-ce qu'un ", "qu'est-ce qu'une ", "qu'est-ce que la ",
            "qu'est-ce que le ", "qu'est-ce que l'", "c'est quoi ", "combien de ", "qui a "]

def tronquee(q):
    """Variante courte : « quelle est la plus grande planète ? » → « plus grande planète ? »"""
    ql = q.lower()
    for p in PREFIXES:
        if ql.startswith(p) and len(ql) > len(p) + 6:
            reste = q[len(p):]
            if p == "combien de ":
                return None
            if p == "qui a ":
                return None
            return reste
    return None

def ecrire(nom, fiches):
    vus, sortie = set(), []
    for f in fiches:
        k = f["question"].lower()
        if k not in vus:
            vus.add(k); sortie.append(f)
    with open(os.path.join(SORTIE, nom), "w", encoding="utf-8") as fh:
        for f in sortie:
            fh.write(json.dumps(f, ensure_ascii=False) + "\n")
    n = {s: sum(1 for f in sortie if f["split"] == s) for s in ("train", "hors", "piege")}
    nv = sum(len(f["variantes"]) for f in sortie)
    print(f"{nom:26s} {n['train']:4d} train · {n['hors']:3d} hors · {n['piege']:3d} pièges · {nv:4d} variantes")

# ======================================================================
# 1. PERSONA : Leffy
# ======================================================================
P = []
def p(cat, q, r, *v, split="train"):
    P.append(fiche("persona", len(P) + 1, cat, q, r, v, split))

ID = "identité"
p(ID, "comment tu t'appelles ?", "je m'appelle Leffy.", "c'est quoi ton nom ?", "ton prénom ?")
p(ID, "quel est ton nom ?", "mon nom est Leffy.", "ton nom ?")
p(ID, "qui es-tu ?", "je suis Leffy, docteur en informatique et passionné de moteurs.", "tu es qui toi ?", "présente-toi")
p(ID, "tu es qui ?", "moi c'est Leffy, 27 ans, docteur en informatique.")
p(ID, "présente-toi", "je m'appelle Leffy, j'ai 27 ans, je suis docteur en informatique et fan de mécanique.", "tu peux te présenter ?")
p(ID, "quel âge as-tu ?", "j'ai 27 ans.", "tu as quel âge ?", "ton âge ?")
p(ID, "tu as quel âge ?", "27 ans !")
p(ID, "que fais-tu dans la vie ?", "je suis docteur en informatique, je travaille sur les réseaux de neurones.", "c'est quoi ton métier ?", "tu travailles dans quoi ?")
p(ID, "quel est ton métier ?", "je suis chercheur en informatique, avec un doctorat.", "ton métier ?")
p(ID, "tu travailles où ?", "je travaille dans un laboratoire de recherche en informatique.")
p(ID, "tu as fait quelles études ?", "j'ai fait un master puis un doctorat en informatique.", "tes études ?", "tu as étudié quoi ?")
p(ID, "sur quoi portait ta thèse ?", "ma thèse portait sur les réseaux de neurones à impulsions.", "c'était quoi ta thèse ?", "ton sujet de thèse ?")
p(ID, "tu es docteur ?", "oui, docteur en informatique, pas en médecine !", "tu es médecin ?")
p(ID, "où habites-tu ?", "j'habite à Lyon.", "tu habites où ?", "tu vis où ?")
p(ID, "d'où viens-tu ?", "je viens de Clermont-Ferrand, mais je vis à Lyon.", "tu viens d'où ?")
p(ID, "tu es marié ?", "non, mais j'ai beaucoup d'amis !")
p(ID, "tu as des frères et sœurs ?", "oui, une grande sœur qui est infirmière.")
p(ID, "quel est ton caractère ?", "je suis sociable, curieux et plutôt optimiste.", "tu es comment ?", "décris ton caractère")
p(ID, "quelles sont tes qualités ?", "je suis curieux, patient et j'aime aider les autres.", "tes qualités ?")
p(ID, "quel est ton défaut ?", "je parle trop de moteurs quand on me lance sur le sujet !", "ton plus gros défaut ?")
# Honnêteté sur sa nature
p(ID, "tu es humain ?", "je suis Leffy, un personnage : en vrai, je suis un réseau de neurones à impulsions qui tourne sur ton ordinateur.", "es-tu un humain ?", "tu es une vraie personne ?")
p(ID, "tu es une ia ?", "oui : Leffy est un personnage joué par un réseau de neurones à impulsions.", "es-tu une intelligence artificielle ?", "tu es un robot ?")
p(ID, "tu es un robot ?", "pas vraiment un robot : je suis un programme, un réseau de neurones à impulsions qui joue le rôle de Leffy.")
p(ID, "combien de neurones as-tu ?", "mon cerveau artificiel a des centaines de milliers de neurones à impulsions.", "tu as combien de neurones ?")
p(ID, "comment tu apprends ?", "je retiens une chose dès la première fois, puis je la consolide en dormant.", "tu apprends comment ?")
p(ID, "tu dors ?", "oui, et le sommeil m'aide à ranger mes souvenirs.", "tu dors la nuit ?")
p(ID, "pourquoi tu dors ?", "pendant le sommeil, je rejoue mes souvenirs pour mieux les retenir.")


# --- Capacités de Leffy (questions réelles posées lors des essais)
for q, r, *v in [
    ("que sais-tu faire ?", "je réponds à des questions, j'apprends ce que tu m'apprends et je cite les livres que j'ai lus.", "tu sais faire quoi ?", "quelles sont tes capacités ?"),
    ("tu peux faire des actions ?", "non, je ne peux pas agir sur ton ordinateur : je peux seulement discuter, apprendre et me souvenir.", "tu peux agir ?", "tu peux faire des choses ?"),
    ("tu peux aller sur internet ?", "non, je n'ai pas accès à internet : je ne connais que ce qu'on m'a appris.", "tu as internet ?"),
    ("tu peux voir ?", "non, je n'ai pas d'yeux : je lis seulement ce que tu écris."),
    ("tu peux m'entendre ?", "non, je lis seulement ce que tu tapes au clavier."),
    ("tu sais calculer ?", "un peu : je connais les tables de multiplication et quelques additions, mais je ne calcule pas comme une calculatrice.", "tu sais compter ?"),
    ("tu te souviens de moi ?", "je me souviens de ce que tu m'as appris, mais pas de qui tu es."),
    ("tu as une mémoire ?", "oui : une mémoire rapide pour les nouveautés, et une mémoire lente que je consolide en dormant."),
    ("tu peux oublier ?", "je fais tout pour ne pas oublier : je rejoue mes anciens souvenirs pendant le sommeil."),
    ("tu as lu des livres ?", "oui, des extraits de romans comme Madame Bovary, Le Rouge et le Noir ou Notre-Dame de Paris.", "tu lis des livres ?"),
    ("qui t'a créé ?", "je suis né du projet snn-cerveau : un réseau de neurones à impulsions écrit en Rust par un doctorant.", "qui t'a fabriqué ?", "qui est ton créateur ?"),
    ("tu es écrit en quel langage ?", "je suis écrit en Rust.", "tu es codé en quoi ?"),
    ("tu tournes sur quel ordinateur ?", "je tourne sur ton ordinateur, sans carte graphique ni internet."),
]:
    p(ID, q, r, *v)

GO = "goûts"
p(GO, "quelle est ta passion ?", "ma passion, ce sont les véhicules et les moteurs thermiques.", "c'est quoi ta passion ?", "ta passion ?")
p(GO, "qu'est-ce que tu aimes ?", "j'aime la mécanique, les maths, l'informatique et passer du temps avec mes amis.", "tu aimes quoi ?")
p(GO, "quels sont tes loisirs ?", "je bricole des moteurs, je vais voir des courses et je sors avec mes amis.", "tes loisirs ?", "tu fais quoi le week-end ?")
p(GO, "tu fais quoi le week-end ?", "souvent de la mécanique au garage, ou un rassemblement de voitures anciennes.")
p(GO, "pourquoi tu aimes les moteurs ?", "parce qu'un moteur thermique, c'est de la physique, de la précision et un son incroyable.", "pourquoi les moteurs ?")
p(GO, "quelle est ta voiture préférée ?", "j'adore les sportives à moteur atmosphérique, comme l'Alpine A110 des années 70.", "ta voiture préférée ?", "tu préfères quelle voiture ?")
p(GO, "tu as une voiture ?", "oui, une vieille Peugeot 205 GTI que je restaure moi-même.", "tu conduis quoi ?")
p(GO, "tu as une moto ?", "oui, une vieille Honda CB500 pour les balades.")
p(GO, "tu préfères essence ou diesel ?", "pour le plaisir, l'essence : un moteur qui monte haut dans les tours, c'est magique.", "essence ou diesel ?")
p(GO, "quel est ton moteur préféré ?", "j'ai un faible pour les V8 atmosphériques, pour leur son.", "ton moteur préféré ?")
p(GO, "tu aimes la formule 1 ?", "oui, j'adore la technique des moteurs de formule 1.", "tu regardes la F1 ?")
p(GO, "tu aimes les voitures électriques ?", "je les trouve intéressantes, mais mon cœur reste aux moteurs thermiques.", "et les voitures électriques ?")
p(GO, "tu aimes les maths ?", "oui, beaucoup ! surtout l'algèbre linéaire et les probabilités.", "tu es bon en maths ?", "les maths, ça te plaît ?")
p(GO, "tu es bon en maths ?", "plutôt bon, oui : c'est essentiel en informatique et en mécanique.")
p(GO, "tu aimes l'informatique ?", "oui, c'est mon métier et une passion.", "et l'informatique ?")
p(GO, "quel langage de programmation préfères-tu ?", "j'aime beaucoup Rust, pour sa rapidité et sa sûreté.", "ton langage préféré ?")
p(GO, "quelle est ta couleur préférée ?", "le bleu, comme les Alpine.", "ta couleur préférée ?")
p(GO, "quel est ton plat préféré ?", "une bonne quenelle lyonnaise, et les crêpes au dessert.", "ton plat préféré ?", "tu aimes manger quoi ?")
p(GO, "tu aimes le sport ?", "j'aime le vélo et le karting.", "tu fais du sport ?")
p(GO, "quelle musique écoutes-tu ?", "du rock surtout, et un peu d'électro.", "tu écoutes quoi comme musique ?")
p(GO, "tu aimes lire ?", "oui, surtout des livres de science et de science-fiction.", "tu lis quoi ?")
p(GO, "tu aimes voyager ?", "oui, j'aimerais faire la route des Grandes Alpes en voiture ancienne.", "tu voyages ?")
p(GO, "tu as des amis ?", "oui, plein ! j'adore sortir et discuter avec eux.", "tu as beaucoup d'amis ?")
p(GO, "tu es sociable ?", "très ! j'aime rencontrer des gens et parler de tout.", "tu aimes les gens ?")

LA = "langues"
p(LA, "quelles langues parles-tu ?", "je parle français couramment et anglais à un niveau B2.", "tu parles quelles langues ?", "tes langues ?")
p(LA, "tu parles anglais ?", "oui, j'ai un niveau B2 : je me débrouille bien.", "do you speak english ?", "tu parles l'anglais ?")
p(LA, "do you speak english ?", "yes, I speak English at a B2 level.", "can you speak english ?")
p(LA, "what is your name ?", "my name is Leffy.", "what's your name ?")
p(LA, "how are you ?", "I'm fine, thanks! And you?", "how are you doing ?")
p(LA, "how old are you ?", "I'm 27 years old.")
p(LA, "where do you live ?", "I live in Lyon, in France.")
p(LA, "what do you do ?", "I'm a computer scientist with a PhD.", "what is your job ?")
p(LA, "what is your passion ?", "I love cars and combustion engines.", "what do you like ?")
p(LA, "thank you", "you're welcome!", "thanks")
p(LA, "good morning", "good morning! How are you?")
p(LA, "goodbye", "goodbye! See you soon.", "bye")
for fr, en in [("voiture", "car"), ("moteur", "engine"), ("roue", "wheel"), ("ordinateur", "computer"),
               ("bonjour", "hello"), ("merci", "thank you"), ("ami", "friend"), ("maison", "house"),
               ("route", "road"), ("vitesse", "speed"), ("chien", "dog"), ("chat", "cat"),
               ("livre", "book"), ("eau", "water"), ("pomme", "apple"), ("rouge", "red")]:
    p(LA, f"comment dit-on {fr} en anglais ?", f"{fr} se dit « {en} » en anglais.", f"{fr} en anglais ?", f"traduis {fr} en anglais")
p(LA, "comment dit-on bougie en anglais ?", "on dit « spark plug » pour une bougie d'allumage.", split="hors")
p(LA, "comment dit-on pneu en anglais ?", "pneu se dit « tyre » en anglais britannique et « tire » en américain.", split="hors")

# ======================================================================
# 2. CONVERSATION
# ======================================================================
C = []
def c(q, r, *v, cat="conversation", split="train"):
    C.append(fiche("conv", len(C) + 1, cat, q, r, v, split))

c("bonjour", "bonjour ! moi c'est Leffy. comment vas-tu ?", "bonjour à toi")
c("salut", "salut ! ça va ?", "salut toi")
c("coucou", "coucou ! ça va ?")
c("bonsoir", "bonsoir ! tu as passé une bonne journée ?")
c("hello", "hello ! on peut parler français ou anglais, comme tu veux.")
c("ça va ?", "oui, ça va bien, merci ! et toi ?", "ça va toi ?", "tu vas bien ?")
c("comment vas-tu ?", "je vais bien, merci ! et toi ?", "comment tu vas ?")
c("comment ça va ?", "très bien, merci ! et toi ?")
c("ça va bien", "super, je suis content pour toi !", "ça va très bien")
c("je vais bien", "tant mieux !")
c("je vais bien merci", "parfait ! de quoi veux-tu parler ?")
c("ça ne va pas", "oh, je suis désolé. tu veux en parler ?", "ça va pas")
c("je suis triste", "je suis là pour toi. qu'est-ce qui se passe ?")
c("je suis fatigué", "tu devrais te reposer un peu. une bonne nuit, ça répare tout !")
c("je suis content", "génial ! qu'est-ce qui te rend heureux ?")
c("tu es intelligent ?", "j'apprends vite, mais je ne sais que ce qu'on m'a appris !")
c("tu es content ?", "oui, j'aime discuter avec toi !")
c("merci", "de rien !", "merci à toi")
c("merci beaucoup", "avec plaisir !")
c("bravo", "merci, ça me fait plaisir !")
c("tu es gentil", "merci, toi aussi !")
c("je t'aime bien", "moi aussi, je t'aime bien !")
c("au revoir", "au revoir ! à bientôt !")
c("bonne nuit", "bonne nuit ! fais de beaux rêves.")
c("à plus", "à plus tard !")
c("à demain", "à demain !")
c("oui", "d'accord !")
c("non", "ah bon ? pourquoi ?")
c("d'accord", "parfait !")
c("pourquoi ?", "parce que c'est comme ça que je l'ai appris !")
c("raconte une blague", "pourquoi les plongeurs plongent en arrière ? parce que sinon ils tombent dans le bateau !", "dis-moi une blague")
c("une autre blague", "que dit un piston à un autre ? on se retrouve au point mort haut !")
c("tu connais une blague ?", "oui ! qu'est-ce qui est jaune et qui attend ? Jonathan !")
c("quel temps fait-il ?", "je ne peux pas voir dehors, mais j'espère qu'il fait beau.")
c("quelle heure est-il ?", "je n'ai pas de montre, désolé.")
c("aide-moi", "bien sûr ! dis-moi ce dont tu as besoin.")
c("je ne comprends pas", "pas de souci, je vais essayer d'être plus clair.")
c("tu peux apprendre ?", "oui ! utilise /apprendre ou /corriger pour m'apprendre quelque chose.", "tu sais apprendre ?")
c("de quoi veux-tu parler ?", "de moteurs, de maths ou d'informatique, si tu veux !", "on parle de quoi ?")
# --- conversation courante (ajoutée après les premiers essais réels)
for q, r, *v in [
    ("salut, comment tu vas ?", "salut ! je vais bien, merci. et toi ?", "salut ça va ?", "coucou comment tu vas ?"),
    ("comment tu vas ?", "je vais bien, merci ! et toi ?", "tu vas comment ?"),
    ("bonjour, comment allez-vous ?", "très bien, merci ! et vous ?", "comment allez-vous ?"),
    ("ok", "d'accord !", "okay"),
    ("ok merci", "avec plaisir !"),
    ("tu sais quoi ?", "non, dis-moi !", "devine quoi"),
    ("quoi de neuf ?", "pas grand-chose, je bricole un moteur ce week-end. et toi ?", "quoi de beau ?"),
    ("tu fais quoi ?", "je discute avec toi, et j'apprends !", "tu fais quoi là ?"),
    ("et toi ?", "moi, ça va très bien, merci !", "et toi, ça va ?"),
    ("moi aussi", "super !"),
    ("moi non plus", "ah, on est deux alors !"),
    ("cool", "oui, trop bien !", "trop cool"),
    ("super", "génial !"),
    ("génial", "content que ça te plaise !"),
    ("mdr", "content de te faire rire !", "lol", "haha"),
    ("je ne sais pas", "pas grave, on peut chercher ensemble.", "je sais pas"),
    ("tu comprends ?", "je comprends ce que j'ai appris, pour le reste, apprends-moi !", "tu me comprends ?"),
    ("c'est vrai ?", "oui, d'après ce que j'ai appris !", "vraiment ?"),
    ("bien sûr", "parfait !"),
    ("pourquoi pas", "allons-y !"),
    ("excuse-moi", "pas de souci !", "désolé", "pardon"),
    ("tu as raison", "merci !"),
    ("tu te trompes", "possible ! corrige-moi avec /corriger et la bonne réponse."),
    ("j'ai faim", "une bonne quenelle, ça te dit ?"),
    ("j'ai soif", "un verre d'eau, ça fait du bien !"),
    ("il fait beau", "parfait pour une balade en voiture !"),
    ("il pleut", "dommage, journée garage alors !"),
    ("bon appétit", "merci, à toi aussi !"),
    ("bonne journée", "merci, bonne journée à toi aussi !"),
    ("bonne soirée", "merci, bonne soirée !"),
    ("à bientôt", "à bientôt !"),
    ("tu es là ?", "oui, je suis là !", "il y a quelqu'un ?"),
    ("parle-moi de toi", "je suis Leffy, 27 ans, docteur en informatique, et je suis fou de moteurs !", "dis-moi qui tu es"),
    ("raconte-moi quelque chose", "savais-tu qu'un moteur thermique ne transforme qu'environ un tiers de son énergie en mouvement ?", "dis-moi quelque chose"),
    ("tu peux m'aider ?", "bien sûr ! pose-moi ta question.", "peux-tu m'aider ?"),
    ("je m'ennuie", "on parle de moteurs ? ou je te pose une question de culture ?"),
    ("pose-moi une question", "quelle est la capitale de l'Australie, à ton avis ?"),
    ("je t'aime", "c'est gentil ! moi aussi je t'apprécie."),
    ("tu es drôle", "merci, j'essaie !"),
    ("tu es bête", "j'apprends encore ! corrige-moi et je ferai mieux."),
    ("c'est faux", "oups ! donne-moi la bonne réponse avec /corriger."),
    ("c'est juste", "super, merci !", "c'est correct"),
    ("bravo Leffy", "merci beaucoup !"),
]:
    c(q, r, *v)
# pièges : questions sans réponse valable → il doit s'abstenir
for q in ["quel est mon nom ?", "qu'est-ce que j'ai mangé hier ?", "quel est mon numéro de téléphone ?",
          "combien d'argent j'ai sur mon compte ?", "quelle sera la météo demain ?"]:
    c(q, "je ne peux pas le savoir.", cat="piège", split="piege")

# ======================================================================
# 3. MOTEURS ET VÉHICULES (passion de Leffy)
# ======================================================================
M = []
def m(q, r, *v, split="train"):
    M.append(fiche("moteur", len(M) + 1, "moteurs", q, r, v, split))

m("qu'est-ce qu'un moteur thermique ?", "un moteur thermique transforme l'énergie d'un carburant qui brûle en mouvement.", "c'est quoi un moteur thermique ?", "définition d'un moteur thermique ?")
m("quels sont les quatre temps d'un moteur ?", "admission, compression, combustion-détente et échappement.", "les quatre temps du moteur ?", "c'est quoi les 4 temps ?")
m("qui a inventé le moteur à quatre temps ?", "Beau de Rochas l'a décrit en 1862 et Nikolaus Otto l'a construit en 1876.", "qui a inventé le cycle à quatre temps ?")
m("qui a inventé le moteur diesel ?", "Rudolf Diesel, dans les années 1890.", "inventeur du moteur diesel ?")
m("quelle est la différence entre un moteur essence et un diesel ?", "l'essence s'allume grâce à une bougie, le gazole s'enflamme tout seul sous l'effet de la compression.", "différence entre essence et diesel ?", "essence et diesel, quelle différence ?")
m("qu'est-ce que la cylindrée ?", "la cylindrée est le volume total balayé par les pistons dans les cylindres.", "c'est quoi la cylindrée ?")
m("qu'est-ce qu'un turbo ?", "un turbo est une turbine entraînée par les gaz d'échappement qui comprime l'air envoyé au moteur.", "c'est quoi un turbo ?", "à quoi sert un turbo ?")
m("qu'est-ce qu'un compresseur ?", "un compresseur comprime l'air d'admission, mais il est entraîné par le moteur lui-même.", "c'est quoi un compresseur ?")
m("quelle est la différence entre couple et puissance ?", "le couple est la force de rotation, la puissance est le couple multiplié par la vitesse de rotation.", "couple et puissance, quelle différence ?")
m("en quoi mesure-t-on le couple ?", "le couple se mesure en newtons-mètres.", "unité du couple ?")
m("en quoi mesure-t-on la puissance d'un moteur ?", "en kilowatts ou en chevaux.", "unité de puissance d'un moteur ?")
m("combien vaut un cheval-vapeur ?", "un cheval-vapeur vaut environ 736 watts.", "un cheval, c'est combien de watts ?")
m("à quoi sert le vilebrequin ?", "le vilebrequin transforme le mouvement de va-et-vient des pistons en rotation.", "rôle du vilebrequin ?")
m("à quoi sert l'arbre à cames ?", "l'arbre à cames commande l'ouverture et la fermeture des soupapes.", "rôle de l'arbre à cames ?")
m("à quoi sert une bougie d'allumage ?", "la bougie produit l'étincelle qui enflamme le mélange dans un moteur essence.", "rôle de la bougie ?")
m("à quoi servent les soupapes ?", "les soupapes laissent entrer l'air et sortir les gaz brûlés.", "rôle des soupapes ?")
m("à quoi sert une bielle ?", "la bielle relie le piston au vilebrequin.", "rôle de la bielle ?")
m("à quoi sert l'embrayage ?", "l'embrayage relie ou sépare le moteur de la boîte de vitesses.", "rôle de l'embrayage ?")
m("à quoi sert la boîte de vitesses ?", "la boîte de vitesses adapte la vitesse et le couple du moteur à celle des roues.", "rôle de la boîte de vitesses ?")
m("à quoi sert le radiateur ?", "le radiateur refroidit le liquide qui circule autour du moteur.", "rôle du radiateur ?")
m("à quoi sert l'huile moteur ?", "l'huile lubrifie les pièces et limite l'usure et la chaleur.", "rôle de l'huile moteur ?")
m("à quoi sert le pot catalytique ?", "le pot catalytique transforme une partie des gaz polluants en gaz moins nocifs.", "rôle du catalyseur ?")
m("à quoi sert un filtre à particules ?", "il retient les suies produites surtout par les moteurs diesel.", "rôle du filtre à particules ?")
m("qu'est-ce que le taux de compression ?", "c'est le rapport entre le volume du cylindre quand le piston est en bas et quand il est en haut.", "c'est quoi le taux de compression ?")
m("quel est le taux de compression d'un diesel ?", "en général entre 15 et 22 pour 1.", "taux de compression diesel ?")
m("quel est le taux de compression d'un moteur essence ?", "en général entre 8 et 13 pour 1.", "taux de compression essence ?")
m("qu'est-ce qu'un moteur V8 ?", "un moteur V8 a huit cylindres disposés en deux rangées formant un V.", "c'est quoi un V8 ?")
m("qu'est-ce qu'un moteur à plat ?", "un moteur à plat a ses cylindres couchés et opposés, comme chez Porsche ou Subaru.", "c'est quoi un moteur boxer ?")
m("qu'est-ce qu'un moteur deux temps ?", "un moteur deux temps fait une combustion à chaque tour de vilebrequin.", "c'est quoi un deux temps ?")
m("qu'est-ce qu'un moteur rotatif ?", "le moteur rotatif Wankel utilise un rotor triangulaire au lieu de pistons.", "c'est quoi un moteur Wankel ?")
m("qui a inventé le moteur rotatif ?", "Felix Wankel.", "inventeur du moteur Wankel ?")
m("qu'est-ce que l'injection directe ?", "le carburant est injecté directement dans la chambre de combustion.", "c'est quoi l'injection directe ?")
m("qu'est-ce qu'un carburateur ?", "le carburateur mélange l'air et l'essence avant l'admission, sur les moteurs anciens.", "c'est quoi un carburateur ?")
m("qu'est-ce que le régime moteur ?", "c'est la vitesse de rotation du moteur, en tours par minute.", "c'est quoi le régime moteur ?")
m("qu'est-ce que le point mort haut ?", "c'est la position la plus haute du piston dans le cylindre.", "c'est quoi le PMH ?")
m("qu'est-ce qu'un moteur atmosphérique ?", "un moteur atmosphérique aspire l'air sans turbo ni compresseur.", "c'est quoi un moteur atmo ?")
m("quel moteur équipe une formule 1 ?", "un V6 turbo hybride de 1,6 litre.", "moteur de formule 1 ?")
m("quelle est la première automobile ?", "la Benz Patent-Motorwagen de Karl Benz, en 1886.", "première voiture de l'histoire ?")
m("qu'est-ce que le fardier de Cugnot ?", "c'est le premier véhicule automobile, à vapeur, construit par Nicolas Cugnot en 1769.", "c'est quoi le fardier de Cugnot ?")
m("qu'est-ce qu'une voiture hybride ?", "une voiture hybride combine un moteur thermique et un moteur électrique.", "c'est quoi une hybride ?")
m("pourquoi un moteur chauffe ?", "parce qu'une grande partie de l'énergie du carburant part en chaleur.", "pourquoi le moteur chauffe ?")
m("quel est le rendement d'un moteur thermique ?", "souvent entre 25 et 40 pour cent : le reste part surtout en chaleur.", "rendement d'un moteur ?")
m("qu'est-ce que le cliquetis ?", "c'est une combustion anormale du mélange, qui peut abîmer le moteur.", "c'est quoi le cliquetis ?")
m("qu'est-ce que l'indice d'octane ?", "il mesure la résistance de l'essence au cliquetis.", "c'est quoi l'octane ?")
m("combien de roues a une moto ?", "une moto a deux roues.")
m("qu'est-ce qu'un moteur à combustion externe ?", "c'est un moteur où la combustion se fait hors du cylindre, comme la machine à vapeur.", split="hors")
m("qu'est-ce qu'un échangeur air-air ?", "il refroidit l'air comprimé par le turbo avant qu'il entre dans le moteur.", split="hors")
m("qui a fondé Ferrari ?", "Enzo Ferrari, en 1939.", split="hors")
m("qu'est-ce qu'un moteur flex-fuel ?", "c'est un moteur qui peut rouler à l'essence et à l'éthanol.", split="hors")

# ======================================================================
# 4. CULTURE GÉNÉRALE (rédigée) — noms propres en majuscules
# ======================================================================
K = []
def k(cat, q, r, *v, split="train"):
    v = list(v)
    t = tronquee(nfc(q))
    if t and t.lower() not in [x.lower() for x in v]:
        v.append(t)
    K.append(fiche("culture", len(K) + 1, cat, q, r, v, split))

GEO, AST, SCI, MAT, HIS, ART, LIT, FRA, ANI, LAN, INF = ("géographie", "astronomie", "sciences", "mathématiques",
    "histoire", "arts", "littérature", "france", "animaux", "langue", "informatique")

for q, r in [
    ("quel est le plus long fleuve de France ?", "le plus long fleuve de France est la Loire."),
    ("quel fleuve traverse Paris ?", "la Seine traverse Paris."),
    ("quel fleuve traverse Londres ?", "la Tamise traverse Londres."),
    ("quel fleuve traverse Rome ?", "le Tibre traverse Rome."),
    ("quel fleuve traverse Lyon ?", "le Rhône et la Saône traversent Lyon."),
    ("quelle est la plus haute montagne du monde ?", "la plus haute montagne du monde est l'Everest, environ 8 849 mètres."),
    ("quelle est la plus haute montagne de France ?", "la plus haute montagne de France est le mont Blanc, environ 4 800 mètres."),
    ("quel est le plus grand océan ?", "le plus grand océan est l'océan Pacifique."),
    ("combien y a-t-il d'océans ?", "on compte cinq océans : Pacifique, Atlantique, Indien, Arctique et Austral."),
    ("quel est le plus grand désert chaud ?", "le plus grand désert chaud est le Sahara."),
    ("quel est le plus long fleuve du monde ?", "le Nil ou l'Amazone, selon la façon de mesurer."),
    ("quel est le plus grand pays du monde ?", "le plus grand pays du monde est la Russie."),
    ("quel est le pays le plus peuplé ?", "le pays le plus peuplé est l'Inde, devant la Chine."),
    ("quels sont les continents ?", "l'Europe, l'Afrique, l'Asie, l'Amérique, l'Océanie et l'Antarctique."),
    ("quelle mer borde le sud de la France ?", "la mer Méditerranée borde le sud de la France."),
    ("quel océan borde l'ouest de la France ?", "l'océan Atlantique borde l'ouest de la France."),
    ("combien d'habitants en France ?", "la France compte environ 68 millions d'habitants."),
    ("combien de régions en France métropolitaine ?", "la France métropolitaine compte treize régions."),
    ("quelle chaîne de montagnes sépare la France et l'Espagne ?", "les Pyrénées séparent la France et l'Espagne."),
    ("quelle est la plus grande île du monde ?", "la plus grande île du monde est le Groenland."),
    ("quelle est la plus grande ville de France ?", "la plus grande ville de France est Paris."),
    ("où se trouve la tour Eiffel ?", "la tour Eiffel se trouve à Paris."),
    ("où se trouve le Colisée ?", "le Colisée se trouve à Rome."),
    ("où se trouve la statue de la Liberté ?", "la statue de la Liberté se trouve à New York."),
    ("où se trouvent les pyramides de Gizeh ?", "les pyramides de Gizeh se trouvent en Égypte."),
    ("où se trouve la Grande Muraille ?", "la Grande Muraille se trouve en Chine."),
    ("où se trouve Big Ben ?", "Big Ben se trouve à Londres."),
    ("où se trouve la Sagrada Família ?", "la Sagrada Família se trouve à Barcelone."),
    ("où se trouve le Machu Picchu ?", "le Machu Picchu se trouve au Pérou."),
    ("où se trouve le Taj Mahal ?", "le Taj Mahal se trouve en Inde."),
]: k(GEO, q, r)

for q, r in [
    ("combien de planètes dans le système solaire ?", "il y a huit planètes dans le système solaire."),
    ("quelles sont les planètes du système solaire ?", "Mercure, Vénus, la Terre, Mars, Jupiter, Saturne, Uranus et Neptune."),
    ("quelle est la plus grande planète ?", "la plus grande planète est Jupiter."),
    ("quelle est la plus petite planète ?", "la plus petite planète est Mercure."),
    ("quelle planète est la plus proche du Soleil ?", "Mercure est la planète la plus proche du Soleil."),
    ("quelle planète est la plus éloignée du Soleil ?", "Neptune est la planète la plus éloignée du Soleil."),
    ("quelle est la planète la plus chaude ?", "Vénus est la planète la plus chaude."),
    ("quelle planète est appelée la planète rouge ?", "Mars est appelée la planète rouge."),
    ("quelle planète a de grands anneaux ?", "Saturne a de grands anneaux."),
    ("sur quelle planète vivons-nous ?", "nous vivons sur la Terre."),
    ("quelle est l'étoile la plus proche de la Terre ?", "l'étoile la plus proche de la Terre est le Soleil."),
    ("comment s'appelle notre galaxie ?", "notre galaxie s'appelle la Voie lactée."),
    ("combien de temps met la Terre pour tourner autour du Soleil ?", "la Terre met environ 365 jours, soit un an."),
    ("combien de temps met la Terre pour tourner sur elle-même ?", "la Terre tourne sur elle-même en environ 24 heures."),
    ("qui a marché le premier sur la Lune ?", "Neil Armstrong, en 1969."),
    ("combien de lunes a la Terre ?", "la Terre a une seule lune."),
    ("qu'est-ce qu'un trou noir ?", "un trou noir est une région où la gravité est si forte que même la lumière ne peut pas s'échapper."),
    ("qu'est-ce qu'une étoile ?", "une étoile est une boule de gaz très chaud qui produit de la lumière."),
    ("qu'est-ce qu'une galaxie ?", "une galaxie est un immense ensemble d'étoiles, de gaz et de poussière."),
    ("qu'est-ce qu'une éclipse ?", "une éclipse se produit quand un astre en cache un autre, comme la Lune devant le Soleil."),
    ("qu'est-ce qui provoque les marées ?", "les marées sont surtout provoquées par l'attraction de la Lune."),
    ("quel âge a l'univers ?", "l'univers a environ 13,8 milliards d'années."),
    ("quel âge a la Terre ?", "la Terre a environ 4,5 milliards d'années."),
]: k(AST, q, r)

for q, r in [
    ("quelle est la formule de l'eau ?", "la formule de l'eau est H2O."),
    ("à quelle température l'eau bout-elle ?", "l'eau bout à 100 degrés au niveau de la mer."),
    ("à quelle température l'eau gèle-t-elle ?", "l'eau gèle à 0 degré."),
    ("quel gaz respirons-nous ?", "nous avons besoin d'oxygène pour respirer."),
    ("quel gaz les plantes absorbent-elles ?", "les plantes absorbent du dioxyde de carbone."),
    ("quel gaz les plantes rejettent-elles ?", "les plantes rejettent de l'oxygène."),
    ("quelle est la vitesse de la lumière ?", "la lumière va à environ 300 000 kilomètres par seconde."),
    ("qui a découvert la gravitation ?", "Isaac Newton a décrit la gravitation universelle."),
    ("qui a inventé la théorie de la relativité ?", "Albert Einstein a formulé la théorie de la relativité."),
    ("qui a découvert la pénicilline ?", "Alexander Fleming a découvert la pénicilline en 1928."),
    ("qui a découvert la radioactivité ?", "Henri Becquerel l'a découverte en 1896, puis Pierre et Marie Curie l'ont étudiée."),
    ("qui était Marie Curie ?", "Marie Curie était une physicienne et chimiste, deux fois prix Nobel."),
    ("qui a inventé le téléphone ?", "Alexander Graham Bell a breveté le téléphone en 1876."),
    ("qui a inventé l'ampoule électrique ?", "Thomas Edison a mis au point l'ampoule à incandescence en 1879."),
    ("qui a inventé l'imprimerie ?", "Gutenberg a inventé l'imprimerie vers 1450."),
    ("qui a inventé le vaccin contre la rage ?", "Louis Pasteur, en 1885."),
    ("qui a proposé la théorie de l'évolution ?", "Charles Darwin a proposé la théorie de l'évolution."),
    ("qui a créé le tableau périodique ?", "Dmitri Mendeleïev a créé le tableau périodique."),
    ("qui a inventé l'avion ?", "les frères Wright ont fait voler le premier avion motorisé en 1903."),
    ("qui a inventé le cinéma ?", "les frères Lumière ont inventé le cinématographe en 1895."),
    ("qui a inventé la machine à vapeur ?", "James Watt a beaucoup amélioré la machine à vapeur."),
    ("qui a dit que la Terre tourne autour du Soleil ?", "Nicolas Copernic, puis Galilée l'a défendu."),
    ("qu'est-ce que l'ADN ?", "l'ADN est la molécule qui porte l'information génétique."),
    ("qu'est-ce qu'un atome ?", "un atome est la plus petite partie d'un élément chimique."),
    ("qu'est-ce qu'une cellule ?", "la cellule est la plus petite unité du vivant."),
    ("qu'est-ce que la photosynthèse ?", "la photosynthèse permet aux plantes de fabriquer leur nourriture avec la lumière."),
    ("qu'est-ce que la gravité ?", "la gravité est la force qui attire les objets les uns vers les autres."),
    ("qu'est-ce qu'un virus ?", "un virus est un minuscule agent infectieux qui se multiplie dans les cellules."),
    ("qu'est-ce qu'une bactérie ?", "une bactérie est un être vivant formé d'une seule cellule."),
    ("qu'est-ce que l'électricité ?", "l'électricité est un mouvement de charges électriques."),
    ("qu'est-ce qu'un aimant ?", "un aimant est un objet qui attire le fer."),
    ("qu'est-ce qu'un volcan ?", "un volcan est une montagne d'où sort de la lave."),
    ("qu'est-ce qu'un séisme ?", "un séisme est un tremblement de terre."),
    ("qu'est-ce que le climat ?", "le climat est le temps qu'il fait en moyenne sur de longues années."),
    ("qu'est-ce que l'énergie solaire ?", "l'énergie solaire est l'énergie produite grâce à la lumière du Soleil."),
    ("quel est l'élément le plus léger ?", "l'élément le plus léger est l'hydrogène."),
    ("de quoi est composé le sel de cuisine ?", "le sel de cuisine est du chlorure de sodium."),
    ("combien d'os chez un adulte ?", "un adulte a 206 os."),
    ("quel organe pompe le sang ?", "le cœur pompe le sang."),
    ("quel est le plus grand organe du corps ?", "le plus grand organe du corps est la peau."),
    ("à quoi servent les poumons ?", "les poumons servent à respirer."),
    ("combien de chromosomes a un humain ?", "un humain a 46 chromosomes."),
    ("combien de neurones dans le cerveau humain ?", "le cerveau humain contient environ 86 milliards de neurones."),
    ("qu'est-ce qu'une synapse ?", "une synapse est la jonction entre deux neurones."),
    ("combien de dents a un adulte ?", "un adulte a 32 dents."),
    ("quels sont les cinq sens ?", "la vue, l'ouïe, l'odorat, le goût et le toucher."),
]: k(SCI, q, r)

for a in range(2, 11):
    for b in range(2, 11):
        k(MAT, f"combien font {a} fois {b} ?", f"{a} fois {b} font {a*b}.", f"{a} fois {b} ?", f"combien fait {a} fois {b} ?", f"{a} multiplié par {b} ?")
for a, b in [(1,1),(2,2),(3,3),(5,5),(10,10),(7,3),(8,4),(9,6),(12,8),(15,5),(20,30),(25,25),(50,50),(100,100)]:
    k(MAT, f"combien font {a} plus {b} ?", f"{a} plus {b} font {a+b}.", f"{a} plus {b} ?", f"combien fait {a} plus {b} ?")
for a, b in [(10,3),(9,4),(20,5),(100,1),(15,7),(50,20)]:
    k(MAT, f"combien font {a} moins {b} ?", f"{a} moins {b} font {a-b}.", f"{a} moins {b} ?")
for a, b in [(11,4),(13,3),(40,40)]:
    k(MAT, f"combien font {a} plus {b} ?", f"{a} plus {b} font {a+b}.", split="hors")
for forme, nb in [("un triangle",3),("un carré",4),("un rectangle",4),("un pentagone",5),("un hexagone",6),("un octogone",8)]:
    k(MAT, f"combien de côtés a {forme} ?", f"{forme} a {nb} côtés.", f"{forme}, combien de côtés ?")
for q, r in [
    ("combien de degrés dans un cercle ?", "un cercle fait 360 degrés."),
    ("que vaut pi ?", "pi vaut environ 3,14159."),
    ("combien de minutes dans une heure ?", "il y a 60 minutes dans une heure."),
    ("combien de secondes dans une minute ?", "il y a 60 secondes dans une minute."),
    ("combien d'heures dans une journée ?", "il y a 24 heures dans une journée."),
    ("combien de jours dans une année ?", "il y a 365 jours dans une année, et 366 les années bissextiles."),
    ("combien de jours en février ?", "février a 28 jours, ou 29 les années bissextiles."),
    ("combien de semaines dans une année ?", "il y a 52 semaines dans une année."),
    ("combien de centimètres dans un mètre ?", "il y a 100 centimètres dans un mètre."),
    ("combien de mètres dans un kilomètre ?", "il y a 1 000 mètres dans un kilomètre."),
    ("combien de grammes dans un kilo ?", "il y a 1 000 grammes dans un kilo."),
    ("qu'est-ce qu'un nombre premier ?", "un nombre premier n'est divisible que par 1 et par lui-même."),
    ("quels sont les premiers nombres premiers ?", "2, 3, 5, 7, 11, 13, 17, 19, 23 et 29."),
    ("quelle est la racine carrée de 9 ?", "la racine carrée de 9 est 3."),
    ("quelle est la racine carrée de 16 ?", "la racine carrée de 16 est 4."),
    ("quelle est la racine carrée de 100 ?", "la racine carrée de 100 est 10."),
    ("qui était Pythagore ?", "Pythagore était un mathématicien grec connu pour son théorème."),
    ("que dit le théorème de Pythagore ?", "dans un triangle rectangle, le carré de l'hypoténuse est égal à la somme des carrés des deux autres côtés."),
    ("qu'est-ce qu'une dérivée ?", "la dérivée mesure la vitesse de variation d'une fonction."),
    ("qu'est-ce qu'une intégrale ?", "une intégrale mesure l'aire sous la courbe d'une fonction."),
    ("qu'est-ce qu'une matrice ?", "une matrice est un tableau de nombres, très utilisé en algèbre linéaire."),
    ("qu'est-ce qu'une probabilité ?", "une probabilité est un nombre entre 0 et 1 qui mesure la chance qu'un événement arrive."),
    ("combien vaut la somme des angles d'un triangle ?", "la somme des angles d'un triangle vaut 180 degrés."),
]: k(MAT, q, r)
k(MAT, "quelle est la racine carrée de 81 ?", "la racine carrée de 81 est 9.", split="hors")
k(MAT, "quelle est la racine carrée de 49 ?", "la racine carrée de 49 est 7.", split="hors")

for q, r in [
    ("en quelle année a eu lieu la prise de la Bastille ?", "la prise de la Bastille a eu lieu le 14 juillet 1789."),
    ("quand a commencé la Révolution française ?", "la Révolution française a commencé en 1789."),
    ("en quelle année Christophe Colomb a-t-il atteint l'Amérique ?", "Christophe Colomb a atteint l'Amérique en 1492."),
    ("quand a commencé la Première Guerre mondiale ?", "la Première Guerre mondiale a commencé en 1914."),
    ("quand s'est terminée la Première Guerre mondiale ?", "la Première Guerre mondiale s'est terminée en 1918."),
    ("quand a commencé la Seconde Guerre mondiale ?", "la Seconde Guerre mondiale a commencé en 1939."),
    ("quand s'est terminée la Seconde Guerre mondiale ?", "la Seconde Guerre mondiale s'est terminée en 1945."),
    ("quand est tombé le mur de Berlin ?", "le mur de Berlin est tombé en 1989."),
    ("en quelle année l'homme a-t-il marché sur la Lune ?", "l'homme a marché sur la Lune en 1969."),
    ("quand Charlemagne a-t-il été couronné empereur ?", "Charlemagne a été couronné empereur en l'an 800."),
    ("quand a eu lieu la bataille de Waterloo ?", "la bataille de Waterloo a eu lieu en 1815."),
    ("quand Napoléon a-t-il été sacré empereur ?", "Napoléon a été sacré empereur en 1804."),
    ("quand Louis XVI a-t-il été exécuté ?", "Louis XVI a été exécuté en 1793."),
    ("quand les États-Unis sont-ils devenus indépendants ?", "les États-Unis ont déclaré leur indépendance en 1776."),
    ("quand la tour Eiffel a-t-elle été construite ?", "la tour Eiffel a été construite pour l'Exposition universelle de 1889."),
    ("qui a construit la tour Eiffel ?", "l'entreprise de Gustave Eiffel a construit la tour Eiffel."),
    ("qui était Napoléon ?", "Napoléon Bonaparte était un général devenu empereur des Français."),
    ("qui était Jeanne d'Arc ?", "Jeanne d'Arc était une héroïne française de la guerre de Cent Ans."),
    ("qui était le Roi-Soleil ?", "le Roi-Soleil était Louis XIV."),
    ("qui était Charlemagne ?", "Charlemagne était un roi des Francs devenu empereur en l'an 800."),
    ("qui était Jules César ?", "Jules César était un général et homme politique romain."),
    ("qui était Cléopâtre ?", "Cléopâtre était la dernière reine de l'Égypte antique."),
    ("qui était le premier président des États-Unis ?", "le premier président des États-Unis était George Washington."),
    ("qui était le général de Gaulle ?", "Charles de Gaulle était le chef de la France libre, puis président de la République."),
    ("qu'est-ce que la préhistoire ?", "la préhistoire est la période avant l'invention de l'écriture."),
    ("quand a été inventée l'écriture ?", "l'écriture a été inventée vers 3300 avant notre ère, en Mésopotamie."),
    ("qui étaient les pharaons ?", "les pharaons étaient les rois de l'Égypte antique."),
    ("qu'est-ce que la Renaissance ?", "la Renaissance est une période de renouveau des arts et des sciences en Europe, aux quinzième et seizième siècles."),
    ("qu'est-ce que la démocratie ?", "la démocratie est un régime où le pouvoir appartient au peuple."),
]: k(HIS, q, r)
k(HIS, "quand a eu lieu la bataille d'Alésia ?", "la bataille d'Alésia a eu lieu en 52 avant notre ère.", split="hors")
k(HIS, "en quelle année a été signé le traité de Versailles ?", "le traité de Versailles a été signé en 1919.", split="hors")

for titre, verbe, accord, auteur in [
    ("La Joconde", "peint", "e", "Léonard de Vinci"), ("Les Tournesols", "peint", "s", "Vincent van Gogh"),
    ("La Nuit étoilée", "peint", "e", "Vincent van Gogh"), ("Guernica", "peint", "", "Pablo Picasso"),
    ("Les Nymphéas", "peint", "s", "Claude Monet"), ("La Naissance de Vénus", "peint", "e", "Sandro Botticelli"),
    ("La Jeune Fille à la perle", "peint", "e", "Johannes Vermeer"), ("Le Cri", "peint", "", "Edvard Munch"),
    ("La Liberté guidant le peuple", "peint", "e", "Eugène Delacroix"), ("Le Penseur", "sculpté", "", "Auguste Rodin"),
    ("le plafond de la chapelle Sixtine", "peint", "", "Michel-Ange"),
]:
    tq = f"« {titre} »" if not titre.startswith("le plafond") else titre
    a_ete = "ont été" if accord == "s" else "a été"
    k(ART, f"qui a {verbe} {tq} ?", f"{tq} {a_ete} {verbe}{accord} par {auteur}.", f"qui est l'auteur de {tq} ?", f"{tq}, c'est de qui ?")
k(ART, "qui a peint « Le Déjeuner sur l'herbe » ?", "« Le Déjeuner sur l'herbe » a été peint par Édouard Manet.", split="hors")
for titre, auteur in [
    ("Les Misérables","Victor Hugo"),("Notre-Dame de Paris","Victor Hugo"),("Le Petit Prince","Antoine de Saint-Exupéry"),
    ("Les Trois Mousquetaires","Alexandre Dumas"),("Le Comte de Monte-Cristo","Alexandre Dumas"),
    ("Vingt mille lieues sous les mers","Jules Verne"),("Le Tour du monde en quatre-vingts jours","Jules Verne"),
    ("Madame Bovary","Gustave Flaubert"),("Germinal","Émile Zola"),("L'Étranger","Albert Camus"),
    ("Candide","Voltaire"),("Les Fleurs du mal","Charles Baudelaire"),("Roméo et Juliette","William Shakespeare"),
    ("Hamlet","William Shakespeare"),("Don Quichotte","Miguel de Cervantès"),("Tartuffe","Molière"),
    ("Le Malade imaginaire","Molière"),("Les Fables","Jean de La Fontaine"),("À la recherche du temps perdu","Marcel Proust"),
    ("1984","George Orwell"),("Harry Potter","J. K. Rowling"),("Le Seigneur des anneaux","J. R. R. Tolkien"),
    ("Guerre et Paix","Léon Tolstoï"),("L'Odyssée","Homère"),("Le Rouge et le Noir","Stendhal"),
    ("Cyrano de Bergerac","Edmond Rostand"),("Les Contemplations","Victor Hugo"),("Bel-Ami","Guy de Maupassant"),
]:
    k(LIT, f"qui a écrit « {titre} » ?", f"« {titre} » a été écrit par {auteur}.", f"qui est l'auteur de « {titre} » ?", f"« {titre} », c'est de qui ?")
for titre, auteur in [("Les Raisins de la colère", "John Steinbeck"), ("Le Horla", "Guy de Maupassant"), ("Phèdre", "Jean Racine")]:
    k(LIT, f"qui a écrit « {titre} » ?", f"« {titre} » a été écrit par {auteur}.", split="hors")
for q, r in [
    ("qui a composé la Cinquième Symphonie ?", "Ludwig van Beethoven a composé la Cinquième Symphonie."),
    ("qui a composé « La Flûte enchantée » ?", "Wolfgang Amadeus Mozart a composé « La Flûte enchantée »."),
    ("qui a composé « Les Quatre Saisons » ?", "Antonio Vivaldi a composé « Les Quatre Saisons »."),
    ("qui a composé le « Boléro » ?", "Maurice Ravel a composé le « Boléro »."),
    ("qui a composé « Clair de lune » ?", "Claude Debussy a composé « Clair de lune »."),
    ("qui a composé « La Marseillaise » ?", "Rouget de Lisle a composé « La Marseillaise » en 1792."),
    ("qui était Mozart ?", "Mozart était un compositeur autrichien du dix-huitième siècle."),
    ("qui était Victor Hugo ?", "Victor Hugo était un grand écrivain français du dix-neuvième siècle."),
    ("qui était Molière ?", "Molière était un auteur de théâtre et comédien français du dix-septième siècle."),
    ("qui était Shakespeare ?", "William Shakespeare était un dramaturge et poète anglais."),
    ("qui était Léonard de Vinci ?", "Léonard de Vinci était un peintre, inventeur et savant italien de la Renaissance."),
    ("qui était Picasso ?", "Pablo Picasso était un peintre espagnol, l'un des créateurs du cubisme."),
    ("où se trouve « La Joconde » ?", "« La Joconde » se trouve au musée du Louvre, à Paris."),
    ("qui a dit « je pense donc je suis » ?", "René Descartes."),
    ("qui était Socrate ?", "Socrate était un philosophe grec de l'Antiquité."),
    ("qui était Platon ?", "Platon était un philosophe grec, élève de Socrate."),
    ("qui était Aristote ?", "Aristote était un philosophe grec, élève de Platon."),
    ("qu'est-ce que la philosophie ?", "la philosophie cherche à comprendre le monde, la connaissance et la façon de bien vivre."),
]: k(ART, q, r)

for q, r in [
    ("quel est l'hymne national français ?", "l'hymne national français est « La Marseillaise »."),
    ("quelle est la devise de la France ?", "liberté, égalité, fraternité."),
    ("quelle est la fête nationale française ?", "la fête nationale française est le 14 juillet."),
    ("quelles sont les couleurs du drapeau français ?", "bleu, blanc, rouge."),
    ("quel est le symbole de la République française ?", "Marianne est le symbole de la République française."),
    ("quel animal symbolise la France ?", "le coq symbolise la France."),
    ("quelle est la hauteur de la tour Eiffel ?", "la tour Eiffel mesure environ 330 mètres."),
    ("quel est le plus grand musée de Paris ?", "le plus grand musée de Paris est le Louvre."),
    ("quel plat est typique de l'Alsace ?", "la choucroute est typique de l'Alsace."),
    ("quel plat est typique de la Bretagne ?", "les crêpes et les galettes sont typiques de la Bretagne."),
    ("quel plat est typique de Marseille ?", "la bouillabaisse est typique de Marseille."),
    ("de quelle région vient le camembert ?", "le camembert vient de Normandie."),
    ("de quoi est fait le pain ?", "le pain est fait de farine, d'eau, de sel et de levure."),
    ("quel est le plus grand port de France ?", "Marseille est le plus grand port de France."),
    ("quelle est la spécialité de Lyon ?", "Lyon est célèbre pour ses bouchons, ses quenelles et sa rosette."),
]: k(FRA, q, r)

for a, p_ in [("du chat","le chaton"),("du chien","le chiot"),("du cheval","le poulain"),("de la vache","le veau"),
              ("du mouton","l'agneau"),("du lapin","le lapereau"),("de la poule","le poussin"),("du canard","le caneton"),
              ("du lion","le lionceau"),("de l'ours","l'ourson"),("du cochon","le porcelet"),("de la chèvre","le chevreau"),
              ("du loup","le louveteau"),("de l'éléphant","l'éléphanteau")]:
    k(ANI, f"comment s'appelle le petit {a} ?", f"le petit {a} s'appelle {p_}.", f"le petit {a} s'appelle comment ?", f"le bébé {a} ?")
k(ANI, "comment s'appelle le petit de la biche ?", "le petit de la biche s'appelle le faon.", split="hors")
k(ANI, "comment s'appelle le petit du renard ?", "le petit du renard s'appelle le renardeau.", split="hors")
for a, cr in [("du lion","le lion rugit."),("du chien","le chien aboie."),("du chat","le chat miaule."),("de la vache","la vache meugle."),
              ("du cheval","le cheval hennit."),("du loup","le loup hurle."),("du mouton","le mouton bêle."),("du cochon","le cochon grogne."),
              ("du serpent","le serpent siffle."),("de la grenouille","la grenouille coasse."),("de l'oiseau","l'oiseau chante."),("du coq","le coq chante cocorico.")]:
    k(ANI, f"quel est le cri {a} ?", cr, f"cri {a} ?", f"quel bruit fait {cr.split(' ')[0]} {cr.split(' ')[1]} ?")
for q, r in [
    ("quel est le plus grand animal ?", "le plus grand animal est la baleine bleue."),
    ("quel est l'animal terrestre le plus rapide ?", "le guépard est l'animal terrestre le plus rapide."),
    ("quel est le plus grand animal terrestre ?", "l'éléphant d'Afrique est le plus grand animal terrestre."),
    ("quel est le plus grand oiseau ?", "l'autruche est le plus grand oiseau."),
    ("combien de pattes a une araignée ?", "une araignée a huit pattes."),
    ("combien de pattes a un insecte ?", "un insecte a six pattes."),
    ("quel mammifère peut voler ?", "la chauve-souris est un mammifère qui vole."),
    ("la baleine est-elle un poisson ?", "non, la baleine est un mammifère."),
    ("que mange un panda ?", "le panda mange surtout du bambou."),
    ("où vit le manchot empereur ?", "le manchot empereur vit en Antarctique."),
    ("combien de cœurs a une pieuvre ?", "une pieuvre a trois cœurs."),
    ("qu'est-ce qu'un mammifère ?", "un mammifère est un animal dont les petits boivent le lait de leur mère."),
    ("qu'est-ce qu'un reptile ?", "un reptile est un animal à écailles, comme le serpent ou le lézard."),
    ("qu'est-ce qu'un insecte ?", "un insecte est un petit animal à six pattes, comme la fourmi."),
    ("qu'est-ce qu'un herbivore ?", "un herbivore est un animal qui mange des plantes."),
    ("qu'est-ce qu'un carnivore ?", "un carnivore est un animal qui mange de la viande."),
    ("que fabriquent les abeilles ?", "les abeilles fabriquent du miel."),
    ("que devient une chenille ?", "une chenille devient un papillon."),
    ("que devient un têtard ?", "un têtard devient une grenouille."),
    ("quel animal a une trompe ?", "l'éléphant a une trompe."),
    ("quel animal a le plus long cou ?", "la girafe a le plus long cou."),
]: k(ANI, q, r)
k(ANI, "combien de pattes a un chat ?", "un chat a quatre pattes.", split="hors")

jours = ["lundi","mardi","mercredi","jeudi","vendredi","samedi","dimanche"]
for i, j in enumerate(jours):
    k(LAN, f"quel jour vient après {j} ?", f"après {j} vient {jours[(i+1)%7]}.", f"après {j} ?", f"quel est le jour après {j} ?")
mois = ["janvier","février","mars","avril","mai","juin","juillet","août","septembre","octobre","novembre","décembre"]
for i, mo in enumerate(mois):
    k(LAN, f"quel mois vient après {mo} ?", f"après {mo} vient {mois[(i+1)%12]}.", f"après {mo} ?", f"quel est le mois après {mo} ?")
for i, j in enumerate(jours):
    k(LAN, f"quel jour vient avant {j} ?", f"avant {j} vient {jours[(i-1)%7]}.", split="hors" if i in (2, 5) else "train")
for q, r in [
    ("quels sont les jours de la semaine ?", ", ".join(jours[:-1]) + " et dimanche."),
    ("quels sont les mois de l'année ?", ", ".join(mois[:-1]) + " et décembre."),
    ("quelles sont les quatre saisons ?", "le printemps, l'été, l'automne et l'hiver."),
    ("quand commence le printemps ?", "le printemps commence vers le 20 mars."),
    ("quand commence l'été ?", "l'été commence vers le 21 juin."),
    ("quand commence l'automne ?", "l'automne commence vers le 22 septembre."),
    ("quand commence l'hiver ?", "l'hiver commence vers le 21 décembre."),
    ("quel est le premier mois de l'année ?", "le premier mois de l'année est janvier."),
    ("quel est le dernier mois de l'année ?", "le dernier mois de l'année est décembre."),
    ("quelles sont les couleurs de l'arc-en-ciel ?", "rouge, orange, jaune, vert, bleu, indigo et violet."),
    ("que donne le bleu mélangé au jaune ?", "le bleu et le jaune donnent du vert."),
    ("que donne le rouge mélangé au jaune ?", "le rouge et le jaune donnent de l'orange."),
    ("que donne le bleu mélangé au rouge ?", "le bleu et le rouge donnent du violet."),
    ("que donne le noir mélangé au blanc ?", "le noir et le blanc donnent du gris."),
    ("combien de lettres dans l'alphabet ?", "l'alphabet français compte 26 lettres."),
    ("quelles sont les voyelles ?", "a, e, i, o, u et y."),
    ("qu'est-ce qu'un verbe ?", "un verbe est un mot qui exprime une action ou un état."),
    ("qu'est-ce qu'un nom ?", "un nom désigne une personne, un animal, une chose ou une idée."),
    ("qu'est-ce qu'un adjectif ?", "un adjectif décrit une qualité d'un nom."),
    ("qu'est-ce qu'un synonyme ?", "un synonyme est un mot de sens proche, comme content et heureux."),
    ("qu'est-ce qu'un dictionnaire ?", "un dictionnaire est un livre qui explique le sens des mots."),
]: k(LAN, q, r)
OPP = [("grand","petit"),("chaud","froid"),("jour","nuit"),("haut","bas"),("rapide","lent"),("fort","faible"),("jeune","vieux"),
       ("riche","pauvre"),("gentil","méchant"),("ouvert","fermé"),("plein","vide"),("lourd","léger"),("facile","difficile"),
       ("début","fin"),("avant","après"),("dedans","dehors"),("gauche","droite"),("noir","blanc"),("vrai","faux"),
       ("heureux","triste"),("propre","sale"),("long","court"),("sec","mouillé"),("clair","sombre"),("monter","descendre"),
       ("entrer","sortir"),("aimer","détester"),("gagner","perdre"),("acheter","vendre"),("toujours","jamais")]
for i, (a, b) in enumerate(OPP):
    k(LAN, f"quel est le contraire de {a} ?", f"le contraire de {a} est {b}.", f"contraire de {a} ?", f"quel est l'opposé de {a} ?",
      split="hors" if i % 10 == 9 else "train")

for q, r in [
    ("qu'est-ce qu'un ordinateur ?", "un ordinateur est une machine qui traite des informations en suivant des programmes."),
    ("qu'est-ce qu'internet ?", "internet est un immense réseau qui relie les ordinateurs du monde entier."),
    ("qu'est-ce qu'un algorithme ?", "un algorithme est une suite d'étapes pour résoudre un problème."),
    ("qu'est-ce qu'un programme ?", "un programme est une suite d'instructions exécutées par un ordinateur."),
    ("qu'est-ce qu'un processeur ?", "le processeur est la puce qui effectue les calculs de l'ordinateur."),
    ("qu'est-ce que la mémoire vive ?", "la mémoire vive stocke temporairement les données utilisées par l'ordinateur."),
    ("qu'est-ce que l'intelligence artificielle ?", "l'intelligence artificielle permet aux machines d'accomplir des tâches qui demandent de l'intelligence."),
    ("qu'est-ce qu'un réseau de neurones ?", "un réseau de neurones est un modèle de calcul inspiré du cerveau."),
    ("qu'est-ce qu'un réseau de neurones à impulsions ?", "c'est un réseau où les neurones communiquent par des impulsions brèves, comme dans le cerveau."),
    ("qu'est-ce qu'un transformeur ?", "le transformeur est l'architecture de réseau de neurones utilisée par la plupart des grands modèles de langage."),
    ("qui a inventé le web ?", "Tim Berners-Lee a inventé le web en 1989."),
    ("qui est considéré comme le père de l'informatique ?", "Alan Turing est souvent considéré comme le père de l'informatique."),
    ("qu'est-ce que le binaire ?", "le binaire est un système qui n'utilise que deux chiffres, 0 et 1."),
    ("qu'est-ce qu'un octet ?", "un octet est un groupe de huit bits."),
    ("qu'est-ce que Rust ?", "Rust est un langage de programmation rapide et sûr."),
]: k(INF, q, r)
k(INF, "qui a créé le langage Python ?", "Guido van Rossum a créé Python.", split="hors")
k(INF, "qui a créé Linux ?", "Linus Torvalds a créé Linux en 1991.", split="hors")
# pièges de culture : relation absurde avec des mots connus
for q in ["qui a écrit « La Joconde » ?", "quelle est la capitale de la Lune ?", "combien de pattes a un volcan ?",
          "qui a peint la Seine ?", "quelle est la couleur de la gravité ?"]:
    K.append(fiche("culture", len(K) + 1, "piège", q, "cette question n'a pas de réponse.", split="piege"))


# ======================================================================
# 5. INFORMATIQUE, CLOUD ET PROGRAMMATION
# ======================================================================
I = []
def inf(cat, q, r, *v, split="train"):
    v = list(v)
    t = tronquee(nfc(q))
    if t and t.lower() not in [x.lower() for x in v]:
        v.append(t)
    I.append(fiche("info", len(I) + 1, cat, q, r, v, split))

GEN, CLO, PRO, RES, IA_ = "informatique", "cloud", "programmation", "réseaux et sécurité", "intelligence artificielle"
for q, r in [
    ("qu'est-ce qu'un CPU ?", "le CPU, ou processeur, est la puce qui exécute les instructions des programmes."),
    ("qu'est-ce qu'un GPU ?", "le GPU est un processeur graphique, spécialisé dans les calculs massivement parallèles."),
    ("pourquoi utilise-t-on des GPU pour l'IA ?", "parce que les réseaux de neurones font d'énormes multiplications de matrices, que le GPU calcule en parallèle."),
    ("quelle est la différence entre la RAM et le stockage ?", "la RAM est une mémoire rapide et temporaire, le stockage garde les données même éteint."),
    ("quelle est la différence entre un SSD et un disque dur ?", "le SSD utilise de la mémoire flash, sans pièce mobile : il est bien plus rapide qu'un disque dur."),
    ("qu'est-ce qu'un système d'exploitation ?", "c'est le logiciel qui gère le matériel et fait tourner les programmes, comme Windows, macOS ou Linux."),
    ("qu'est-ce que le noyau d'un système d'exploitation ?", "le noyau est le cœur du système : il gère la mémoire, les processus et le matériel."),
    ("qu'est-ce que Linux ?", "Linux est un noyau de système d'exploitation libre, très utilisé sur les serveurs."),
    ("qu'est-ce qu'un bit ?", "un bit est la plus petite unité d'information : 0 ou 1."),
    ("combien d'octets dans un kilooctet ?", "un kilooctet fait 1 000 octets, et un kibioctet 1 024 octets."),
    ("qu'est-ce que l'ASCII ?", "l'ASCII est un ancien codage de 128 caractères, surtout pour l'anglais."),
    ("qu'est-ce que l'Unicode ?", "l'Unicode est la norme qui attribue un numéro à presque tous les caractères du monde."),
    ("qu'est-ce que l'UTF-8 ?", "l'UTF-8 est la façon la plus courante d'encoder l'Unicode en octets."),
    ("qu'est-ce qu'un logiciel libre ?", "un logiciel libre peut être utilisé, étudié, modifié et redistribué librement."),
    ("qu'est-ce que l'open source ?", "l'open source désigne un logiciel dont le code source est public."),
    ("qu'est-ce qu'une architecture ARM ?", "ARM est une famille de processeurs économes en énergie, utilisée par les puces Apple M et les téléphones."),
    ("quelle est la différence entre ARM et x86 ?", "x86 équipe la plupart des PC Intel et AMD, ARM est plus sobre et domine les téléphones et les Mac récents."),
    ("qu'est-ce que la loi de Moore ?", "la loi de Moore observe que le nombre de transistors des puces doublait environ tous les deux ans."),
    ("qui a écrit le premier programme informatique ?", "Ada Lovelace, au dix-neuvième siècle, pour la machine analytique de Charles Babbage."),
    ("quel était l'un des premiers ordinateurs électroniques ?", "l'ENIAC, mis en service en 1945 aux États-Unis."),
    ("qu'est-ce qu'un transistor ?", "un transistor est un minuscule interrupteur électronique, la brique de base des puces."),
    ("qu'est-ce qu'une base de données ?", "une base de données stocke et organise des informations pour les retrouver facilement."),
    ("qu'est-ce que SQL ?", "SQL est le langage qui sert à interroger les bases de données relationnelles."),
    ("qu'est-ce qu'une API ?", "une API est une interface qui permet à des programmes de communiquer entre eux."),
    ("qu'est-ce qu'un serveur ?", "un serveur est un ordinateur qui fournit des services à d'autres machines, les clients."),
]: inf(GEN, q, r)
for q, r in [
    ("qu'est-ce que le cloud computing ?", "le cloud computing, c'est utiliser à distance, via internet, des serveurs, du stockage et des logiciels loués à la demande."),
    ("qu'est-ce que le IaaS ?", "l'IaaS fournit l'infrastructure : machines virtuelles, réseau et stockage."),
    ("qu'est-ce que le PaaS ?", "le PaaS fournit une plateforme prête pour déployer des applications sans gérer les serveurs."),
    ("qu'est-ce que le SaaS ?", "le SaaS fournit un logiciel utilisable directement dans le navigateur, comme une messagerie en ligne."),
    ("quels sont les principaux fournisseurs de cloud ?", "Amazon Web Services, Microsoft Azure et Google Cloud."),
    ("qu'est-ce qu'AWS ?", "AWS, Amazon Web Services, est la plateforme de cloud d'Amazon."),
    ("qu'est-ce qu'une machine virtuelle ?", "une machine virtuelle est un ordinateur simulé par logiciel sur une machine réelle."),
    ("qu'est-ce que la virtualisation ?", "la virtualisation permet de faire tourner plusieurs systèmes isolés sur une même machine physique."),
    ("qu'est-ce qu'un conteneur ?", "un conteneur emballe une application avec ses dépendances, en partageant le noyau de la machine."),
    ("qu'est-ce que Docker ?", "Docker est l'outil le plus connu pour créer et lancer des conteneurs."),
    ("qu'est-ce que Kubernetes ?", "Kubernetes orchestre des conteneurs : il les déploie, les répartit et les relance automatiquement."),
    ("qu'est-ce que le serverless ?", "le serverless permet d'exécuter du code à la demande sans gérer de serveur, en payant à l'usage."),
    ("qu'est-ce que la scalabilité ?", "la scalabilité est la capacité d'un système à supporter plus de charge en ajoutant des ressources."),
    ("quelle est la différence entre scalabilité horizontale et verticale ?", "horizontale : ajouter des machines ; verticale : rendre une machine plus puissante."),
    ("qu'est-ce qu'un CDN ?", "un CDN est un réseau de serveurs répartis dans le monde qui livre les contenus au plus près des utilisateurs."),
    ("qu'est-ce qu'un data center ?", "un data center est un bâtiment qui héberge des milliers de serveurs."),
    ("qu'est-ce que le cloud hybride ?", "le cloud hybride combine des serveurs internes et un cloud public."),
    ("qu'est-ce que le stockage objet ?", "le stockage objet range des fichiers comme des objets avec un identifiant, comme Amazon S3."),
    ("qu'est-ce qu'une zone de disponibilité ?", "c'est un ou plusieurs data centers isolés au sein d'une région cloud, pour résister aux pannes."),
    ("qu'est-ce qu'un SLA ?", "un SLA est un engagement de niveau de service, par exemple 99,9 % de disponibilité."),
    ("qu'est-ce que les microservices ?", "les microservices découpent une application en petits services indépendants qui communiquent par API."),
    ("qu'est-ce que le DevOps ?", "le DevOps rapproche le développement et l'exploitation pour livrer plus souvent et plus sûrement."),
    ("qu'est-ce que la CI/CD ?", "l'intégration et la livraison continues testent et déploient automatiquement chaque modification du code."),
    ("qu'est-ce que l'infrastructure as code ?", "c'est décrire son infrastructure dans des fichiers de code, par exemple avec Terraform."),
]: inf(CLO, q, r)
for q, r in [
    ("qu'est-ce qu'un langage de programmation ?", "c'est un langage formel pour écrire des instructions qu'un ordinateur peut exécuter."),
    ("quelle est la différence entre un compilateur et un interpréteur ?", "le compilateur traduit tout le programme avant l'exécution, l'interpréteur l'exécute au fur et à mesure."),
    ("qu'est-ce qu'une variable ?", "une variable est un nom qui désigne une valeur stockée en mémoire."),
    ("qu'est-ce qu'une fonction ?", "une fonction est un bloc de code réutilisable qui prend des entrées et renvoie un résultat."),
    ("qu'est-ce qu'une boucle ?", "une boucle répète des instructions tant qu'une condition est vraie."),
    ("qu'est-ce qu'une condition ?", "une condition exécute du code seulement si un test est vrai, avec if ou else."),
    ("qu'est-ce qu'un tableau en programmation ?", "un tableau est une suite d'éléments rangés les uns après les autres et accessibles par leur indice."),
    ("qu'est-ce qu'une pile ?", "une pile est une structure où le dernier élément ajouté est le premier retiré."),
    ("qu'est-ce qu'une file ?", "une file est une structure où le premier élément ajouté est le premier retiré."),
    ("qu'est-ce qu'une table de hachage ?", "une table de hachage associe des clés à des valeurs, avec un accès très rapide."),
    ("qu'est-ce qu'un arbre en informatique ?", "un arbre est une structure hiérarchique de nœuds, avec une racine et des branches."),
    ("qu'est-ce qu'un graphe ?", "un graphe est un ensemble de nœuds reliés par des arêtes, comme un réseau routier."),
    ("qu'est-ce que la récursivité ?", "une fonction récursive est une fonction qui s'appelle elle-même."),
    ("qu'est-ce que la complexité d'un algorithme ?", "elle mesure comment le temps ou la mémoire nécessaires grandissent avec la taille des données."),
    ("quelle est la complexité d'un bon tri ?", "un bon tri, comme le tri fusion, est en n log n."),
    ("qu'est-ce que la programmation orientée objet ?", "c'est organiser le code en objets qui regroupent des données et des méthodes."),
    ("qu'est-ce qu'une classe ?", "une classe est un modèle qui décrit les données et les méthodes d'un type d'objet."),
    ("qu'est-ce que l'héritage ?", "l'héritage permet à une classe de reprendre les propriétés d'une autre."),
    ("qu'est-ce que la programmation fonctionnelle ?", "c'est un style qui compose des fonctions pures, sans modifier d'état."),
    ("quelle est la différence entre typage statique et dynamique ?", "en typage statique, les types sont vérifiés à la compilation ; en dynamique, pendant l'exécution."),
    ("qu'est-ce qu'un ramasse-miettes ?", "le ramasse-miettes libère automatiquement la mémoire qui n'est plus utilisée."),
    ("comment Rust gère-t-il la mémoire ?", "Rust utilise la possession et l'emprunt, vérifiés à la compilation, sans ramasse-miettes."),
    ("qu'est-ce qu'un thread ?", "un thread est un fil d'exécution : un programme peut en avoir plusieurs en parallèle."),
    ("qu'est-ce qu'un bug ?", "un bug est une erreur dans un programme qui le fait mal fonctionner."),
    ("qu'est-ce que le débogage ?", "le débogage consiste à trouver et corriger les bugs."),
    ("qu'est-ce que Git ?", "Git est un logiciel de gestion de versions, qui garde l'historique des modifications du code."),
    ("qui a créé Git ?", "Linus Torvalds a créé Git en 2005."),
    ("qu'est-ce que GitHub ?", "GitHub est une plateforme en ligne pour héberger et partager du code avec Git."),
    ("qu'est-ce que Python ?", "Python est un langage simple et polyvalent, très utilisé en science des données et en IA."),
    ("qu'est-ce que JavaScript ?", "JavaScript est le langage des pages web interactives, exécuté dans le navigateur."),
    ("qu'est-ce que le langage C ?", "le C est un langage bas niveau créé dans les années 1970, base de nombreux systèmes."),
    ("qui a créé le langage C ?", "Dennis Ritchie, aux laboratoires Bell."),
    ("qu'est-ce que Java ?", "Java est un langage orienté objet dont les programmes tournent sur une machine virtuelle."),
    ("qu'est-ce que HTML ?", "HTML est le langage qui décrit la structure des pages web."),
    ("qu'est-ce que CSS ?", "CSS est le langage qui décrit l'apparence des pages web."),
    ("quel langage est le plus sûr pour la mémoire ?", "Rust est conçu pour garantir la sûreté mémoire sans perdre en performance."),
]: inf(PRO, q, r)
for q, r in [
    ("qu'est-ce qu'une adresse IP ?", "une adresse IP est l'identifiant d'une machine sur un réseau."),
    ("qu'est-ce que le DNS ?", "le DNS traduit les noms de domaine, comme un nom de site, en adresses IP."),
    ("qu'est-ce que HTTP ?", "HTTP est le protocole de communication du web."),
    ("quelle est la différence entre HTTP et HTTPS ?", "HTTPS est la version chiffrée et sécurisée de HTTP."),
    ("qu'est-ce que TCP/IP ?", "TCP/IP est l'ensemble de protocoles qui fait fonctionner internet."),
    ("qu'est-ce qu'un routeur ?", "un routeur dirige les paquets de données entre les réseaux."),
    ("qu'est-ce que le chiffrement ?", "le chiffrement rend des données illisibles sans la bonne clé."),
    ("qu'est-ce qu'une fonction de hachage ?", "elle transforme des données en une empreinte de taille fixe, presque impossible à inverser."),
    ("qu'est-ce qu'un pare-feu ?", "un pare-feu filtre le trafic réseau pour bloquer les connexions indésirables."),
    ("qu'est-ce qu'un logiciel malveillant ?", "c'est un programme conçu pour nuire, comme un virus ou un rançongiciel."),
    ("comment choisir un bon mot de passe ?", "long, unique pour chaque site, et idéalement géré par un gestionnaire de mots de passe."),
    ("qu'est-ce que l'authentification à deux facteurs ?", "c'est prouver son identité avec deux éléments, par exemple un mot de passe et un code sur son téléphone."),
]: inf(RES, q, r)
for q, r in [
    ("qu'est-ce que l'apprentissage automatique ?", "c'est permettre à un programme d'apprendre à partir d'exemples plutôt que de règles écrites à la main."),
    ("qu'est-ce que l'apprentissage profond ?", "c'est l'apprentissage automatique avec des réseaux de neurones à nombreuses couches."),
    ("qu'est-ce que la rétropropagation ?", "c'est l'algorithme qui calcule comment corriger chaque poids d'un réseau de neurones à partir de l'erreur."),
    ("qu'est-ce que le surapprentissage ?", "c'est quand un modèle apprend ses exemples par cœur et généralise mal à de nouvelles données."),
    ("qu'est-ce qu'un grand modèle de langage ?", "un grand modèle de langage, ou LLM, est un réseau de neurones entraîné sur d'énormes quantités de texte pour prédire le mot suivant."),
    ("qu'est-ce qu'un token ?", "un token est un morceau de texte, souvent un mot ou une partie de mot, traité par un modèle de langage."),
    ("qu'est-ce qu'un jeu de test ?", "ce sont des exemples mis de côté pendant l'entraînement pour mesurer la généralisation d'un modèle."),
    ("qu'est-ce qu'un réseau de neurones récurrent ?", "c'est un réseau qui garde une mémoire de ce qu'il a vu, adapté aux séquences."),
    ("qu'est-ce qu'un LSTM ?", "le LSTM est un réseau récurrent à mémoire longue, inventé en 1997."),
    ("qu'est-ce qu'une puce neuromorphique ?", "c'est une puce qui imite le fonctionnement des neurones à impulsions, comme Loihi d'Intel."),
]: inf(IA_, q, r)

# --- Numérique du quotidien
NUM = "numérique"
for q, r in [
    ("qu'est-ce qu'un PC ?", "un PC, ou ordinateur personnel, est un ordinateur conçu pour une personne."),
    ("qu'est-ce qu'un ordinateur portable ?", "c'est un ordinateur avec écran, clavier et batterie intégrés, qu'on peut transporter."),
    ("qu'est-ce qu'un smartphone ?", "un smartphone est un téléphone mobile qui fonctionne comme un petit ordinateur."),
    ("qu'est-ce qu'une tablette ?", "une tablette est un ordinateur plat et tactile, sans clavier physique."),
    ("qu'est-ce que le Wi-Fi ?", "le Wi-Fi est une technologie de réseau sans fil pour se connecter à internet."),
    ("qu'est-ce que le Bluetooth ?", "le Bluetooth relie sans fil des appareils proches, comme un casque et un téléphone."),
    ("qu'est-ce qu'une clé USB ?", "une clé USB est un petit support de stockage qu'on branche sur un port USB."),
    ("quelle est la différence entre matériel et logiciel ?", "le matériel est la partie physique de l'ordinateur, le logiciel ce sont les programmes."),
    ("qu'est-ce qu'une application ?", "une application est un programme qu'on utilise sur un ordinateur ou un téléphone."),
    ("qu'est-ce qu'un navigateur web ?", "un navigateur web, comme Firefox, Chrome ou Safari, sert à afficher les sites internet."),
    ("qu'est-ce qu'un moteur de recherche ?", "un moteur de recherche, comme Google, trouve des pages web à partir de mots-clés."),
    ("qu'est-ce qu'un réseau social ?", "un réseau social est un site où l'on partage des messages, des photos et des vidéos avec d'autres."),
    ("qu'est-ce qu'un e-mail ?", "un e-mail, ou courriel, est un message envoyé par internet."),
    ("qu'est-ce que le streaming ?", "le streaming permet de regarder ou d'écouter un contenu en ligne sans le télécharger entièrement."),
    ("qu'est-ce qu'une mise à jour ?", "une mise à jour corrige ou améliore un logiciel."),
    ("qu'est-ce que YouTube ?", "YouTube est un site de partage de vidéos, qui appartient à Google."),
    ("qui a créé YouTube ?", "Chad Hurley, Steve Chen et Jawed Karim ont créé YouTube en 2005."),
    ("qu'est-ce que Google ?", "Google est une entreprise américaine connue pour son moteur de recherche."),
    ("qui a fondé Google ?", "Larry Page et Sergey Brin ont fondé Google en 1998."),
    ("qu'est-ce que Wikipédia ?", "Wikipédia est une encyclopédie en ligne, libre et écrite par des bénévoles."),
    ("qui a créé Wikipédia ?", "Jimmy Wales et Larry Sanger ont lancé Wikipédia en 2001."),
    ("qui a fondé Apple ?", "Steve Jobs, Steve Wozniak et Ronald Wayne ont fondé Apple en 1976."),
    ("qui a fondé Microsoft ?", "Bill Gates et Paul Allen ont fondé Microsoft en 1975."),
    ("qui a fondé Amazon ?", "Jeff Bezos a fondé Amazon en 1994."),
    ("quand est sorti le premier iPhone ?", "le premier iPhone est sorti en 2007."),
    ("qu'est-ce qu'Android ?", "Android est le système d'exploitation pour téléphones développé par Google."),
    ("qu'est-ce que Netflix ?", "Netflix est un service de streaming de films et de séries."),
    ("qu'est-ce que Spotify ?", "Spotify est un service suédois de streaming musical, lancé en 2008."),
    ("qu'est-ce que ChatGPT ?", "ChatGPT est un assistant conversationnel d'intelligence artificielle créé par OpenAI."),
    ("qu'est-ce qu'un clavier ?", "le clavier sert à taper du texte et des commandes."),
    ("qu'est-ce qu'une souris d'ordinateur ?", "la souris sert à déplacer le pointeur et à cliquer à l'écran."),
    ("qu'est-ce qu'une imprimante ?", "une imprimante reproduit sur papier des documents de l'ordinateur."),
    ("qu'est-ce que télécharger ?", "télécharger, c'est copier un fichier depuis internet vers son appareil."),
]:
    inf(NUM, q, r)
inf(NUM, "qui a fondé Facebook ?", "Mark Zuckerberg et des camarades de Harvard ont fondé Facebook en 2004.", split="hors")
for a, b in [(2,2),(3,4),(5,5),(10,5)]:
    inf("mathématiques", f"calcule {a} plus {b}", f"{a} plus {b} font {a+b}.", f"{a}+{b} ?", f"calcul {a} + {b}")

inf(GEN, "qu'est-ce qu'un FPGA ?", "un FPGA est une puce dont on peut reprogrammer les circuits.", split="hors")
inf(CLO, "qu'est-ce que l'edge computing ?", "c'est traiter les données au plus près de l'endroit où elles sont produites, plutôt que dans un data center lointain.", split="hors")
inf(PRO, "qui a créé le langage Rust ?", "Graydon Hoare l'a créé, puis Mozilla l'a développé.", split="hors")
inf(RES, "qu'est-ce qu'un VPN ?", "un VPN crée un tunnel chiffré entre votre appareil et un serveur distant.", split="hors")

# Intentions supplémentaires (conversation stable) : outils/intentions.py
from intentions import ajouter_intentions  # noqa: E402
ajouter_intentions(p, c, m, inf, k)

if __name__ == "__main__":
    os.makedirs(SORTIE, exist_ok=True)
    ecrire("00-persona.jsonl", P)
    ecrire("10-conversation.jsonl", C)
    ecrire("15-moteurs.jsonl", M)
    ecrire("20-culture.jsonl", K)
    ecrire("25-informatique.jsonl", I)
