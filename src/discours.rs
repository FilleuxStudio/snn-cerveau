//! Mémoire de discours (v4.5) : de quoi parle-t-on, et à quoi renvoient
//! « il », « elle », « l' », « sa », « ça », « et de l'Espagne ? ».
//!
//! 1. ANALYSE : chaque phrase est découpée en MENTIONS (groupes nominaux) :
//!    déterminant + noms / noms propres + adjectifs. Le genre et le nombre
//!    viennent du déterminant (« une », « la », « les »…) ou du lexique
//!    grammatical (lexèmes Wikidata, donnees/lexique.tsv). Les adjectifs sont
//!    rattachés au nom du même groupe, ou au sujet après « est » (« ma voiture
//!    est rouge »).
//! 2. MÉMOIRE DE TRAVAIL : chaque entité a une SAILLANCE qui monte quand on en
//!    parle et fuit à chaque tour (×0,6), comme le potentiel d'un neurone LIF.
//!    La plus saillante est le sujet en cours.
//! 3. RÉSOLUTION : le pronom est remplacé par l'entité la plus saillante dont
//!    le genre et le nombre s'accordent ; la question est RÉÉCRITE avant
//!    d'arriver au cerveau (« Elle a quel moteur ? » → « La 205 GTI a quel
//!    moteur ? »). Une question elliptique (« Et de l'Espagne ? ») reprend la
//!    question précédente en changeant l'entité.
//! 4. INTERLOCUTEUR : ce que la personne dit d'elle (« je m'appelle… »,
//!    « j'ai une 205 rouge », « ma couleur préférée est le vert ») est gardé
//!    à part, pour répondre à « comment je m'appelle ? », « de quelle couleur
//!    est ma voiture ? ».

use std::collections::{HashMap, HashSet};

use crate::tokeniseur::{decouper, percevoir_phrase, recoller};

// ---------------------------------------------------------------- lexique

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nature {
    Nom,
    Adj,
}

#[derive(Default)]
pub struct Lexique {
    /// forme (minuscules) → [(nature, genre, nombre)]
    formes: HashMap<String, Vec<(Nature, char, char)>>,
}

impl Lexique {
    pub fn charger(chemin: &str) -> Self {
        let mut l = Lexique::default();
        if let Ok(t) = std::fs::read_to_string(chemin) {
            for ligne in t.lines().filter(|x| !x.starts_with('#')) {
                let c: Vec<&str> = ligne.split('\t').collect();
                if c.len() >= 4 {
                    let nature = if c[1] == "adj" {
                        Nature::Adj
                    } else {
                        Nature::Nom
                    };
                    let g = c[2].chars().next().unwrap_or('?');
                    let n = c[3].chars().next().unwrap_or('?');
                    l.formes
                        .entry(c[0].to_string())
                        .or_default()
                        .push((nature, g, n));
                }
            }
        }
        l
    }
    fn info(&self, mot: &str, nature: Nature) -> Option<(char, char)> {
        self.formes
            .get(&mot.to_lowercase())?
            .iter()
            .find(|e| e.0 == nature)
            .map(|e| (e.1, e.2))
    }
    fn est(&self, mot: &str, nature: Nature) -> bool {
        self.info(mot, nature).is_some()
    }
}

// ---------------------------------------------------------------- mots outils

const FONCTION: &[&str] = &[
    "je",
    "j'",
    "tu",
    "il",
    "elle",
    "on",
    "nous",
    "vous",
    "ils",
    "elles",
    "me",
    "m'",
    "te",
    "t'",
    "se",
    "s'",
    "le",
    "la",
    "les",
    "l'",
    "un",
    "une",
    "des",
    "du",
    "de",
    "d'",
    "au",
    "aux",
    "à",
    "et",
    "ou",
    "mais",
    "donc",
    "que",
    "qu'",
    "qui",
    "quoi",
    "quel",
    "quelle",
    "quels",
    "quelles",
    "comment",
    "où",
    "quand",
    "combien",
    "pourquoi",
    "est",
    "sont",
    "a",
    "ai",
    "as",
    "ont",
    "suis",
    "es",
    "était",
    "c'",
    "ce",
    "cet",
    "cette",
    "ces",
    "mon",
    "ma",
    "mes",
    "ton",
    "ta",
    "tes",
    "son",
    "sa",
    "ses",
    "notre",
    "votre",
    "leur",
    "leurs",
    "en",
    "y",
    "ne",
    "n'",
    "pas",
    "plus",
    "très",
    "dans",
    "pour",
    "par",
    "sur",
    "avec",
    "sans",
    "chez",
    "oui",
    "non",
    "bonjour",
    "salut",
    "merci",
    "ok",
    "parle-moi",
    "dis-moi",
    "parlons",
    "est-ce",
    "qu'est-ce",
    "leffy",
    "ça",
    "cela",
    "ceci",
    "moi",
    "toi",
    "lui",
    "eux",
    "aussi",
    "bien",
    "tout",
    "tous",
    "toute",
    "toutes",
    "si",
    "alors",
    "voilà",
    "là",
    "ici",
];

fn fonction(m: &str) -> bool {
    FONCTION.contains(&m.to_lowercase().as_str())
}

/// Déterminant → (genre, nombre, préposition incluse, possesseur).
fn determinant(m: &str) -> Option<(char, char, bool, Personne)> {
    use Personne::*;
    Some(match m.to_lowercase().as_str() {
        "le" | "un" | "ce" | "cet" => ('m', 's', false, Aucun),
        "la" | "une" | "cette" => ('f', 's', false, Aucun),
        "l'" => ('?', 's', false, Aucun),
        "les" | "des" | "ces" => ('?', 'p', false, Aucun),
        "du" | "au" => ('m', 's', true, Aucun),
        "aux" => ('?', 'p', true, Aucun),
        "mon" => ('m', 's', false, Moi),
        "ma" => ('f', 's', false, Moi),
        "mes" => ('?', 'p', false, Moi),
        "ton" => ('m', 's', false, Toi),
        "ta" => ('f', 's', false, Toi),
        "tes" => ('?', 'p', false, Toi),
        "son" | "sa" | "ses" | "leur" | "leurs" => return None, // possessifs de 3e personne : référence à résoudre
        _ => return None,
    })
}

const PREPOSITIONS: &[&str] = &[
    "de", "d'", "du", "des", "à", "au", "aux", "en", "dans", "pour", "sur", "avec", "chez", "par",
];
const COULEURS: &[&str] = &[
    "rouge", "bleu", "bleue", "vert", "verte", "jaune", "noir", "noire", "blanc", "blanche",
    "gris", "grise", "orange", "rose", "violet", "violette", "marron", "beige", "argent", "doré",
    "dorée", "bordeaux",
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Personne {
    Aucun,
    /// appartient à la personne qui parle à Leffy
    Moi,
    /// appartient à Leffy
    Toi,
}

/// Un groupe nominal repéré dans une phrase.
#[derive(Clone, Debug)]
pub struct Mention {
    /// indices des jetons [debut, fin) du groupe, déterminant compris
    pub debut: usize,
    pub fin: usize,
    /// indice de la préposition qui précède (« de l'Italie »), s'il y en a une
    pub prep: Option<usize>,
    pub det: Option<String>,
    /// noms et noms propres du groupe, sans adjectifs (« 205 GTI »)
    pub noyau: String,
    /// nom commun principal (« voiture »), en minuscules
    pub tete: Option<String>,
    pub genre: char,
    pub nombre: char,
    pub adjectifs: Vec<String>,
    pub propre: bool,
    pub possesseur: Personne,
}

/// Une entité du discours (mémoire de travail).
#[derive(Clone, Debug)]
pub struct Entite {
    pub noyau: String,
    pub tete: Option<String>,
    /// article défini à utiliser pour la nommer (« la », « l' », « les », « ma »…), vide pour un nom propre
    pub article: String,
    pub genre: char,
    pub nombre: char,
    pub adjectifs: Vec<String>,
    pub propre: bool,
    pub possesseur: Personne,
    pub saillance: f32,
    pub dernier_tour: usize,
}

impl Entite {
    /// « la 205 GTI », « l'Italie », « Porsche », « ma voiture », « « Impitoyable » »
    pub fn forme(&self) -> String {
        if self.article.is_empty() {
            self.noyau.clone()
        } else if self.article.ends_with('\'') {
            format!("{}{}", self.article, self.noyau)
        } else {
            format!("{} {}", self.article, self.noyau)
        }
    }
    /// « du Japon », « de la 205 », « de l'Italie », « des États-Unis », « de Porsche »
    pub fn forme_de(&self) -> String {
        match self.article.as_str() {
            "le" => format!("du {}", self.noyau),
            "les" => format!("des {}", self.noyau),
            "" => {
                if commence_par_voyelle(&self.noyau) {
                    format!("d'{}", self.noyau)
                } else {
                    format!("de {}", self.noyau)
                }
            }
            _ => format!("de {}", self.forme()),
        }
    }
    fn accorde(&self, genre: char, nombre: char) -> bool {
        (genre == '?' || self.genre == '?' || self.genre == genre)
            && (nombre == '?' || self.nombre == '?' || self.nombre == nombre)
    }
}

fn commence_par_voyelle(s: &str) -> bool {
    s.trim_start_matches(['"', '«', ' '])
        .chars()
        .next()
        .is_some_and(|c| "aeiouyàâäéèêëîïôöùûüAEIOUYÀÂÉÈÊÎÔÙÛ".contains(c)) // h : aspiré par défaut (« la Hongrie »)
}

fn majuscule(m: &str) -> bool {
    m.chars().next().is_some_and(|c| c.is_uppercase())
}

fn chiffre(m: &str) -> bool {
    m.chars().any(|c| c.is_ascii_digit())
}

/// Adjectif ? (lexique, ou forme fléchie simple d'un adjectif connu)
fn adjectif(lex: &Lexique, m: &str) -> bool {
    let b = m.to_lowercase();
    if fonction(&b) {
        return false;
    }
    if lex.est(&b, Nature::Adj) {
        return true;
    }
    for (suf, rep) in [
        ("es", ""),
        ("s", ""),
        ("e", ""),
        ("euse", "eux"),
        ("ive", "if"),
        ("elle", "el"),
        ("enne", "en"),
        ("ère", "er"),
    ] {
        if let Some(r) = b.strip_suffix(suf) {
            if r.len() > 2 && lex.est(&format!("{r}{rep}"), Nature::Adj) {
                return true;
            }
        }
    }
    false
}

/// Repère les groupes nominaux d'une phrase.
pub fn analyser(jetons: &[String], lex: &Lexique, propres: &HashSet<String>) -> Vec<Mention> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < jetons.len() {
        let t = &jetons[i];
        let prep = |k: usize| -> Option<usize> {
            if k == 0 {
                return None;
            }
            let p = jetons[k - 1].to_lowercase();
            if PREPOSITIONS.contains(&p.as_str()) {
                Some(k - 1)
            } else {
                None
            }
        };
        // Titre entre guillemets : « Impitoyable »
        if t == "\"" {
            if let Some(f) = (i + 1..jetons.len()).find(|&k| jetons[k] == "\"") {
                let refs: Vec<&str> = jetons[i..=f].iter().map(|s| s.as_str()).collect();
                let debut = if i > 0 && determinant(&jetons[i - 1]).is_some() {
                    i - 1
                } else {
                    i
                };
                out.push(Mention {
                    debut,
                    fin: f + 1,
                    prep: prep(debut),
                    det: (debut < i).then(|| jetons[debut].to_lowercase()),
                    noyau: recoller(&refs).trim().to_string(),
                    tete: None,
                    genre: '?',
                    nombre: 's',
                    adjectifs: Vec::new(),
                    propre: true,
                    possesseur: Personne::Aucun,
                });
                i = f + 1;
                continue;
            }
        }
        // Déterminant + groupe
        if let Some((g, n, contracte, poss)) = determinant(t) {
            let mut j = i + 1;
            let (mut noms, mut adjs, mut tete, mut propre) = (Vec::new(), Vec::new(), None, false);
            while j < jetons.len() && j < i + 6 {
                let m = &jetons[j];
                if m.len() == 1 && !m.chars().next().unwrap().is_alphanumeric() {
                    break;
                }
                // « Territoire de Belfort », « Corée du Nord », « Royaume des Pays-Bas »
                let liaison = ["de", "du", "des", "d'"].contains(&m.to_lowercase().as_str());
                if liaison
                    && propre
                    && !noms.is_empty()
                    && j + 1 < jetons.len()
                    && majuscule(&jetons[j + 1])
                    && !fonction(&jetons[j + 1])
                {
                    noms.push(m.clone());
                    j += 1;
                    continue;
                }
                if fonction(m) && !(chiffre(m)) {
                    break;
                }
                let suivant_nominal = jetons
                    .get(j + 1)
                    .is_some_and(|x| majuscule(x) || chiffre(x) || lex.est(x, Nature::Nom));
                if majuscule(m) || chiffre(m) {
                    noms.push(m.clone());
                    propre = true;
                } else if !noms.is_empty() && adjectif(lex, m) {
                    adjs.push(m.clone()); // adjectif postposé : « 205 rouge », « voiture rapide »
                } else if noms.is_empty()
                    && adjectif(lex, m)
                    && (!lex.est(m, Nature::Nom) || suivant_nominal)
                {
                    adjs.push(m.clone()); // adjectif antéposé : « vieille 205 »
                } else if lex.est(m, Nature::Nom) && tete.is_none() && !propre {
                    tete = Some(m.to_lowercase());
                    noms.push(m.clone());
                } else {
                    break;
                }
                j += 1;
            }
            if !noms.is_empty() {
                let (mut genre, mut nombre) = (g, n);
                if let Some(tt) = &tete {
                    if let Some((lg, ln)) = lex.info(tt, Nature::Nom) {
                        if genre == '?' {
                            genre = lg;
                        }
                        if nombre == '?' {
                            nombre = ln;
                        }
                    }
                }
                let refs: Vec<&str> = noms.iter().map(|s| s.as_str()).collect();
                let mut noyau = recoller(&refs);
                if !propre {
                    noyau = noyau.to_lowercase();
                }
                out.push(Mention {
                    debut: i,
                    fin: j,
                    prep: if contracte { Some(i) } else { prep(i) },
                    det: Some(t.to_lowercase()),
                    noyau,
                    tete,
                    genre,
                    nombre,
                    adjectifs: adjs,
                    propre,
                    possesseur: poss,
                });
                i = j;
                continue;
            }
        }
        // Nom propre sans déterminant : « Porsche », « Lyon », « Clint Eastwood »
        let initial = i == 0 || ["?", "!", ".", ":"].contains(&jetons[i - 1].as_str());
        if (majuscule(t) && !fonction(t) && (!initial || propres.contains(t.as_str())))
            && t != "Leffy"
        {
            let mut j = i;
            while j < jetons.len()
                && (majuscule(&jetons[j]) || (j > i && chiffre(&jetons[j])))
                && !fonction(&jetons[j])
            {
                j += 1;
            }
            let refs: Vec<&str> = jetons[i..j].iter().map(|s| s.as_str()).collect();
            out.push(Mention {
                debut: i,
                fin: j,
                prep: prep(i),
                det: None,
                noyau: recoller(&refs),
                tete: None,
                genre: '?',
                nombre: 's',
                adjectifs: Vec::new(),
                propre: true,
                possesseur: Personne::Aucun,
            });
            i = j;
            continue;
        }
        i += 1;
    }
    // « ma voiture est rouge » : adjectif attribut rattaché au sujet
    for m in out.iter_mut() {
        if m.fin + 1 < jetons.len()
            && ["est", "sont", "était"].contains(&jetons[m.fin].to_lowercase().as_str())
            && adjectif(lex, &jetons[m.fin + 1])
        {
            let a = jetons[m.fin + 1].clone();
            if !m.adjectifs.contains(&a) {
                m.adjectifs.push(a);
            }
        }
    }
    out
}

// ---------------------------------------------------------------- mémoire

/// Ce que la préparation d'une phrase a produit.
pub struct Preparation {
    /// question réécrite (références résolues)
    pub question: String,
    /// explications (« elle » = « la 205 GTI »)
    pub notes: Vec<String>,
    /// réponse directe tirée de ce que l'interlocuteur a dit de lui
    pub reponse_directe: Option<String>,
}

#[derive(Default)]
pub struct Discours {
    pub lexique: Lexique,
    pub propres: HashSet<String>,
    pub entites: Vec<Entite>,
    pub tour: usize,
    /// dernière question (réécrite) et ses mentions, pour les ellipses
    pub derniere_question: Option<(Vec<String>, Vec<Mention>)>,
    /// faits sur l'interlocuteur : (clé perçue, clé lisible, valeur)
    pub faits: Vec<(String, String, String)>,
    pub actif: bool,
}

const FUITE: f32 = 0.6;

impl Discours {
    /// Noms propres connus du cerveau (mots du vocabulaire qui n'existent qu'avec une majuscule).
    pub fn apprendre_propres(&mut self, mots: &[String]) {
        let minuscules: HashSet<String> = mots.iter().filter(|m| !majuscule(m)).cloned().collect();
        self.propres = mots
            .iter()
            .filter(|m| majuscule(m) && !minuscules.contains(&m.to_lowercase()) && !fonction(m))
            .cloned()
            .collect();
    }

    /// Ajoute les mentions d'une phrase à la mémoire de travail.
    fn retenir(&mut self, mentions: &[Mention], poids: f32, voix_leffy: bool) {
        for m in mentions {
            let mut possesseur = m.possesseur;
            if voix_leffy {
                // « ma 205 » dans la bouche de Leffy = « ta 205 » pour l'interlocuteur
                possesseur = match possesseur {
                    Personne::Moi => Personne::Toi,
                    Personne::Toi => Personne::Moi,
                    p => p,
                };
            }
            let article = match (m.det.as_deref(), possesseur) {
                (_, Personne::Moi) => {
                    if m.nombre == 'p' {
                        "mes"
                    } else if m.genre == 'f' && !commence_par_voyelle(&m.noyau) {
                        "ma"
                    } else {
                        "mon"
                    }
                }
                (_, Personne::Toi) => {
                    if m.nombre == 'p' {
                        "tes"
                    } else if m.genre == 'f' && !commence_par_voyelle(&m.noyau) {
                        "ta"
                    } else {
                        "ton"
                    }
                }
                (None, _) => "",
                (Some("le" | "du" | "au"), _) => "le",
                (Some("la"), _) => "la",
                (Some("l'"), _) => "l'",
                (Some(_), _) if m.nombre == 'p' => "les",
                (Some(_), _) if commence_par_voyelle(&m.noyau) => "l'",
                (Some(_), _) if m.genre == 'f' => "la",
                (Some(_), _) => "le",
            }
            .to_string();
            // Même entité ? même noyau, ou même nom commun repris avec un défini / possessif
            let reprise = |e: &Entite| {
                e.noyau.to_lowercase() == m.noyau.to_lowercase()
                    || (!m.propre
                        && m.tete.is_some()
                        && e.tete == m.tete
                        && !matches!(m.det.as_deref(), Some("un" | "une" | "des")))
            };
            // Un nom commun générique (« la capitale ») compte moins qu'un nom propre ou un objet à soi.
            let poids = if m.propre || possesseur != Personne::Aucun {
                poids
            } else {
                poids * 0.5
            };
            if let Some(e) = self.entites.iter_mut().find(|e| reprise(e)) {
                e.saillance = (e.saillance + poids).min(3.0);
                e.dernier_tour = self.tour;
                for a in &m.adjectifs {
                    if !e.adjectifs.contains(a) {
                        e.adjectifs.push(a.clone());
                    }
                }
                if e.genre == '?' {
                    e.genre = m.genre;
                }
                if possesseur != Personne::Aucun {
                    e.possesseur = possesseur;
                    e.article = article;
                }
            } else {
                self.entites.push(Entite {
                    noyau: m.noyau.clone(),
                    tete: m.tete.clone(),
                    article,
                    genre: m.genre,
                    nombre: m.nombre,
                    adjectifs: m.adjectifs.clone(),
                    propre: m.propre,
                    possesseur,
                    saillance: poids,
                    dernier_tour: self.tour,
                });
            }
        }
    }

    /// L'entité la plus saillante compatible (genre, nombre), hors exclusions.
    fn meilleure(&self, genre: char, nombre: char, exclure_tete: Option<&str>) -> Option<&Entite> {
        self.entites
            .iter()
            .filter(|e| {
                e.saillance >= 0.15 && e.accorde(genre, nombre) && e.possesseur != Personne::Toi
            })
            .filter(|e| exclure_tete.is_none_or(|t| e.tete.as_deref() != Some(t)))
            .max_by(|a, b| {
                (a.saillance + 0.5 * a.propre as u8 as f32)
                    .partial_cmp(&(b.saillance + 0.5 * b.propre as u8 as f32))
                    .unwrap()
            })
    }

    /// Prépare une phrase de l'interlocuteur : résout les références, répond
    /// aux questions sur lui-même, et met à jour la mémoire.
    pub fn preparer(&mut self, phrase: &str) -> Preparation {
        self.tour += 1;
        for e in self.entites.iter_mut() {
            e.saillance *= FUITE;
        }
        self.entites
            .retain(|e| e.saillance >= 0.05 || e.possesseur == Personne::Moi);
        let mut prep = Preparation {
            question: phrase.to_string(),
            notes: Vec::new(),
            reponse_directe: None,
        };
        if !self.actif {
            return prep;
        }
        let jetons = decouper(phrase);
        let interrogative = phrase.trim_end().ends_with('?');
        // 1. faits sur l'interlocuteur
        self.ecouter_faits(phrase, &jetons);
        if interrogative {
            if let Some(r) = self.repondre_sur_lui(phrase, &jetons) {
                prep.reponse_directe = Some(r);
                return prep;
            }
        }
        // 2. ellipse : « Et de l'Espagne ? »
        let sortie = if let Some(r) = self.ellipse(&jetons) {
            prep.notes.push(format!(
                "question incomplète, complétée avec la précédente : « {} »",
                recoller(&r.iter().map(|s| s.as_str()).collect::<Vec<_>>())
            ));
            r
        } else {
            // 3. pronoms et possessifs
            self.resoudre(&jetons, &mut prep.notes)
        };
        let refs: Vec<&str> = sortie.iter().map(|s| s.as_str()).collect();
        let q = recoller(&refs);
        if sortie != jetons {
            prep.question = q;
        }
        // 4. mémoire de travail
        let mentions = analyser(&sortie, &self.lexique, &self.propres);
        self.retenir(&mentions, 1.0, false);
        if interrogative {
            self.derniere_question = Some((sortie, mentions));
        }
        prep
    }

    /// Ce que Leffy vient de répondre entre aussi en mémoire (plus faiblement).
    pub fn apres_reponse(&mut self, reponse: &str, sure: bool) {
        if !self.actif || !sure {
            return;
        }
        let jetons = decouper(reponse);
        let m = analyser(&jetons, &self.lexique, &self.propres);
        self.retenir(&m, 0.5, true);
    }

    fn ellipse(&self, jetons: &[String]) -> Option<Vec<String>> {
        let bas: Vec<String> = jetons.iter().map(|t| t.to_lowercase()).collect();
        if bas.first().map(|s| s.as_str()) != Some("et") {
            return None;
        }
        let reste: Vec<String> = jetons[1..]
            .iter()
            .filter(|t| !["?", "!", ".", ",", "alors"].contains(&t.to_lowercase().as_str()))
            .cloned()
            .collect();
        let titre = reste.first().is_some_and(|t| t == "\"");
        if reste.is_empty()
            || (reste.len() > 6 && !titre)
            || !titre
                && reste.iter().any(|t| {
                    [
                        "toi", "vous", "moi", "lui", "elle", "eux", "après", "ensuite", "sinon",
                    ]
                    .contains(&t.to_lowercase().as_str())
                })
        {
            return None;
        }
        let (ancienne, mentions) = self.derniere_question.as_ref()?;
        let m = mentions.last()?;
        let nouvelle_prep = PREPOSITIONS.contains(&reste[0].to_lowercase().as_str())
            || reste[0].to_lowercase() == "d'";
        let (debut, fin) = if nouvelle_prep {
            (m.prep.unwrap_or(m.debut), m.fin)
        } else {
            (m.debut, m.fin)
        };
        let mut r: Vec<String> = ancienne[..debut].to_vec();
        r.extend(reste.iter().cloned());
        r.extend(ancienne[fin..].iter().cloned());
        Some(r)
    }

    fn resoudre(&self, jetons: &[String], notes: &mut Vec<String>) -> Vec<String> {
        let mut r: Vec<String> = Vec::new();
        let mut i = 0;
        let bas = |k: usize| jetons[k].to_lowercase();
        while i < jetons.len() {
            let t = bas(i);
            let suivant = if i + 1 < jetons.len() {
                bas(i + 1)
            } else {
                String::new()
            };
            // Sujet : « il », « elle », « ils », « elles » (pas « il y a », « il faut »…)
            let sujet = match t.as_str() {
                "il" => Some(('m', 's')),
                "elle" => Some(('f', 's')),
                "ils" => Some(('m', 'p')),
                "elles" => Some(('f', 'p')),
                "celui-ci" | "celui-là" => Some(('m', 's')),
                "celle-ci" | "celle-là" => Some(('f', 's')),
                _ => None,
            };
            if let Some((g, n)) = sujet {
                let impersonnel = t == "il"
                    && ["y", "faut", "fait", "pleut", "neige", "semble", "paraît"]
                        .contains(&suivant.as_str());
                if !impersonnel {
                    if let Some(e) = self.meilleure(g, n, None) {
                        notes.push(format!("« {} » = « {} »", jetons[i], e.forme()));
                        let f = e.forme();
                        if r.last().is_some_and(|p| p.to_lowercase() == "qu'")
                            && !commence_par_voyelle(&f)
                        {
                            *r.last_mut().unwrap() = "que".into();
                        }
                        r.extend(decouper(&f));
                        i += 1;
                        continue;
                    }
                }
            }
            // Inversion : « est-elle », « a-t-il », « se trouve-t-elle »
            if let Some((verbe, pron)) = inversion(&jetons[i]) {
                let (g, n) = match pron.as_str() {
                    "il" => ('m', 's'),
                    "elle" => ('f', 's'),
                    "ils" => ('m', 'p'),
                    _ => ('f', 'p'),
                };
                if let Some(e) = self.meilleure(g, n, None) {
                    notes.push(format!("« {} » = « {} »", pron, e.forme()));
                    r.push(verbe);
                    // le participe qui suit reste avant le sujet : « est sortie la 205 »
                    let mut k = i + 1;
                    while k < jetons.len() && (participe(&bas(k)) || bas(k) == "été") {
                        r.push(jetons[k].clone());
                        k += 1;
                    }
                    r.extend(decouper(&e.forme()));
                    i = k;
                    continue;
                }
            }
            // Complément : « qui l'a fondé ? », « tu la connais ? »
            if ["l'", "le", "la", "les"].contains(&t.as_str()) && verbe_conjugue(&suivant) && i > 0
            {
                let precedent = bas(i - 1);
                if !PREPOSITIONS.contains(&precedent.as_str()) {
                    let (g, n) = match t.as_str() {
                        "le" => ('m', 's'),
                        "la" => ('f', 's'),
                        "les" => ('?', 'p'),
                        _ => ('?', 's'),
                    };
                    if let Some(e) = self.meilleure(g, n, None) {
                        notes.push(format!("« {} » = « {} »", jetons[i], e.forme()));
                        let mut k = i + 1;
                        r.push(jetons[k].clone()); // le verbe
                        k += 1;
                        if ["a", "as", "ont", "avait", "avais", "aurait"]
                            .contains(&bas(i + 1).as_str())
                        {
                            while k < jetons.len() && (participe(&bas(k)) || bas(k) == "été") {
                                r.push(sans_accord(&jetons[k]));
                                k += 1;
                            }
                        }
                        r.extend(decouper(&e.forme()));
                        i = k;
                        continue;
                    }
                }
            }
            // Possessif : « sa capitale » → « la capitale de l'Italie »
            if ["son", "sa", "ses", "leur", "leurs"].contains(&t.as_str())
                && i + 1 < jetons.len()
                && self.lexique.est(&suivant, Nature::Nom)
            {
                let nombre_poss = if t.starts_with("leur") { 'p' } else { '?' };
                if let Some(e) = self.meilleure('?', nombre_poss, Some(&suivant)) {
                    let (g, n) = self
                        .lexique
                        .info(&suivant, Nature::Nom)
                        .unwrap_or(('?', '?'));
                    let pluriel = t == "ses" || t == "leurs" || n == 'p';
                    let art = if pluriel {
                        "les "
                    } else if commence_par_voyelle(&suivant) {
                        "l'"
                    } else if g == 'f' || t == "sa" {
                        "la "
                    } else {
                        "le "
                    };
                    notes.push(format!(
                        "« {} {} » = « {}{} {} »",
                        jetons[i],
                        jetons[i + 1],
                        art,
                        jetons[i + 1],
                        e.forme_de()
                    ));
                    r.extend(decouper(&format!(
                        "{art}{} {}",
                        jetons[i + 1],
                        e.forme_de()
                    )));
                    i += 2;
                    continue;
                }
            }
            // « ça », « cela » : le sujet en cours
            if (t == "ça" || t == "cela") && i > 0 {
                if let Some(e) = self.meilleure('?', '?', None) {
                    notes.push(format!("« {} » = « {} »", jetons[i], e.forme()));
                    r.extend(decouper(&e.forme()));
                    i += 1;
                    continue;
                }
            }
            r.push(jetons[i].clone());
            i += 1;
        }
        r
    }

    // ------------------------------------------------------------ interlocuteur

    fn noter(&mut self, cle: &str, valeur: &str) {
        let k = percevoir_phrase(cle).join(" ");
        self.faits.retain(|f| f.0 != k);
        self.faits.push((
            k,
            cle.to_string(),
            valeur.trim().trim_end_matches(['.', '!']).to_string(),
        ));
    }

    pub fn fait(&self, cle: &str) -> Option<&str> {
        let k = percevoir_phrase(cle).join(" ");
        self.faits.iter().find(|f| f.0 == k).map(|f| f.2.as_str())
    }

    fn ecouter_faits(&mut self, phrase: &str, jetons: &[String]) {
        let bas = phrase.to_lowercase().replace('’', "'");
        let apres = |motif: &str| -> Option<String> {
            let i = bas.find(motif)?;
            let reste = phrase[i + motif.len()..]
                .trim()
                .trim_end_matches(['.', '!', '?'])
                .trim();
            (!reste.is_empty()).then(|| reste.to_string())
        };
        if bas.trim_end().ends_with('?') {
            return;
        }
        for motif in [
            "je m'appelle ",
            "mon prénom est ",
            "mon prénom c'est ",
            "moi c'est ",
        ] {
            if let Some(x) = apres(motif) {
                let nom = x
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_end_matches([',', '.'])
                    .to_string();
                if !nom.is_empty() {
                    self.noter("prénom", &nom);
                }
            }
        }
        for motif in [
            "j'habite à ",
            "j'habite au ",
            "j'habite en ",
            "je vis à ",
            "j'habite ",
            "je vis en ",
        ] {
            if let Some(x) = apres(motif) {
                self.noter("ville", &x);
                break;
            }
        }
        if let Some(x) = apres("j'ai ") {
            if let Some(age) = x.strip_suffix(" ans") {
                if age.parse::<u32>().is_ok() {
                    self.noter("âge", age);
                }
            }
        }
        // « ma couleur préférée est le vert », « mon chien s'appelle Rex »
        let m = analyser(jetons, &self.lexique, &self.propres);
        for x in &m {
            if x.possesseur != Personne::Moi || x.fin >= jetons.len() {
                continue;
            }
            let fin_groupe = fin_cle(jetons, x.debut + 1);
            let cle_refs: Vec<&str> = jetons[x.debut + 1..fin_groupe]
                .iter()
                .map(|s| s.as_str())
                .collect();
            let cle = recoller(&cle_refs).to_lowercase();
            let suite: Vec<&str> = jetons[fin_groupe..].iter().map(|s| s.as_str()).collect();
            let s = suite.join(" ").to_lowercase();
            if let Some(v) = s
                .strip_prefix("s' appelle ")
                .or_else(|| s.strip_prefix("s'appelle "))
            {
                let original = jetons[fin_groupe..]
                    .iter()
                    .skip_while(|t| !t.eq_ignore_ascii_case("appelle"))
                    .skip(1)
                    .map(|s| s.as_str())
                    .collect::<Vec<_>>();
                let _ = v;
                self.noter(&format!("nom de {cle}"), &recoller(&original));
            } else if s.starts_with("est ") || s.starts_with("c' est ") {
                let original: Vec<&str> = jetons[fin_groupe..]
                    .iter()
                    .skip_while(|t| !t.eq_ignore_ascii_case("est"))
                    .skip(1)
                    .map(|s| s.as_str())
                    .collect();
                let v = recoller(&original);
                let v = v.trim_end_matches(['.', '!']).trim();
                if !v.is_empty() {
                    let premier = v
                        .chars()
                        .next()
                        .map(|c| c.to_lowercase().to_string())
                        .unwrap_or_default();
                    self.noter(
                        &cle,
                        &format!(
                            "{premier}{}",
                            &v[v.chars().next().map_or(0, |c| c.len_utf8())..]
                        ),
                    );
                }
            }
        }
        // « j'ai une 205 rouge » : possession (retenue comme entité à moi)
        if bas.starts_with("j'ai ") || bas.contains(" j'ai ") {
            for x in m
                .iter()
                .filter(|x| matches!(x.det.as_deref(), Some("un" | "une" | "des")))
            {
                let mut x = x.clone();
                x.possesseur = Personne::Moi;
                self.retenir(&[x.clone()], 1.0, false);
                let quoi = x.tete.clone().unwrap_or_else(|| x.noyau.to_lowercase());
                let mut v = format!("{} {}", x.det.clone().unwrap_or_default(), x.noyau);
                if !x.adjectifs.is_empty() {
                    v += &format!(" {}", x.adjectifs.join(" "));
                }
                self.noter(&format!("possession {quoi}"), &v);
            }
        }
    }

    fn repondre_sur_lui(&self, phrase: &str, jetons: &[String]) -> Option<String> {
        let k = percevoir_phrase(phrase).join(" ");
        let contient = |m: &str| k.contains(m);
        if contient("je m appelle")
            || contient("mon prenom")
            || contient("mon nom")
            || k == "qui suis je"
        {
            return self.fait("prénom").map(|p| format!("Tu t'appelles {p}."));
        }
        if contient("j habite") || contient("je vis") || contient("ma ville") {
            return self
                .fait("ville")
                .map(|v| format!("Tu m'as dit que tu habites à {v}."));
        }
        if (contient("quel age") || contient("mon age"))
            && (contient("j ai") || contient("ai je") || contient("mon age"))
        {
            return self.fait("âge").map(|a| format!("Tu as {a} ans."));
        }
        // Groupe « mon/ma/mes … » dans la question
        let m = analyser(jetons, &self.lexique, &self.propres);
        let x = m.iter().find(|x| x.possesseur == Personne::Moi)?;
        let cle_refs: Vec<&str> = jetons[x.debut + 1..fin_cle(jetons, x.debut + 1)]
            .iter()
            .map(|s| s.as_str())
            .collect();
        let cle = recoller(&cle_refs).to_lowercase();
        let tete = x.tete.clone().unwrap_or_else(|| cle.clone());
        let poss = |c: &str| {
            if x.nombre == 'p' {
                "Tes"
            } else if x.genre == 'f' && !commence_par_voyelle(c) {
                "Ta"
            } else {
                "Ton"
            }
        };
        if contient("couleur") && !cle.contains("couleur") {
            if let Some(e) = self
                .entites
                .iter()
                .find(|e| e.possesseur == Personne::Moi && e.tete.as_deref() == Some(tete.as_str()))
            {
                if let Some(c) = e
                    .adjectifs
                    .iter()
                    .find(|a| COULEURS.contains(&a.to_lowercase().as_str()))
                {
                    return Some(format!("{} {} est {c}.", poss(&cle), cle));
                }
            }
            if let Some(v) = self.fait(&format!("possession {tete}")) {
                if let Some(c) = v
                    .split_whitespace()
                    .find(|a| COULEURS.contains(&a.to_lowercase().as_str()))
                {
                    return Some(format!("{} {} est {c}.", poss(&cle), cle));
                }
            }
            // « ma voiture » alors qu'on m'a parlé de « ma Peugeot 205 » : le dernier objet à toi qui a une couleur
            if let Some(e) = self
                .entites
                .iter()
                .filter(|e| e.possesseur == Personne::Moi)
                .max_by_key(|e| e.dernier_tour)
            {
                if let Some(c) = e
                    .adjectifs
                    .iter()
                    .find(|a| COULEURS.contains(&a.to_lowercase().as_str()))
                {
                    return Some(format!(
                        "Si tu parles de {} : elle est {c}.",
                        e.forme()
                            .replacen("ma ", "ta ", 1)
                            .replacen("mon ", "ton ", 1)
                    ));
                }
            }
            return None;
        }
        if contient("appelle") {
            return self
                .fait(&format!("nom de {cle}"))
                .map(|v| format!("{} {} s'appelle {v}.", poss(&cle), cle));
        }
        if let Some(v) = self.fait(&cle) {
            return Some(format!("{} {} est {v}.", poss(&cle), cle));
        }
        if let Some(v) = self.fait(&format!("possession {tete}")) {
            return Some(format!("Tu m'as dit que tu as {v}."));
        }
        None
    }

    /// Résumé lisible (/contexte).
    pub fn resume(&self) -> String {
        let mut s = String::from("🗂️ Mémoire de la conversation\n");
        let mut e: Vec<&Entite> = self.entites.iter().collect();
        e.sort_by(|a, b| b.saillance.partial_cmp(&a.saillance).unwrap());
        if e.is_empty() {
            s += "   (aucune entité pour l'instant)\n";
        }
        for (k, x) in e.iter().take(8).enumerate() {
            let g = match (x.genre, x.nombre) {
                ('m', 'p') => "masc. pluriel",
                ('f', 'p') => "fém. pluriel",
                (_, 'p') => "pluriel",
                ('m', _) => "masculin",
                ('f', _) => "féminin",
                _ => "genre inconnu",
            };
            let a = if x.adjectifs.is_empty() {
                String::new()
            } else {
                format!(", {}", x.adjectifs.join(", "))
            };
            let qui = match x.possesseur {
                Personne::Moi => " — à toi",
                Personne::Toi => " — à moi",
                _ => "",
            };
            s += &format!(
                "   {} {} ({g}{a}{qui}) · saillance {:.2}\n",
                if k == 0 { "▶" } else { " " },
                x.forme(),
                x.saillance
            );
        }
        if !self.faits.is_empty() {
            s += "   Ce que je sais de toi :\n";
            for (_, cle, v) in &self.faits {
                s += &format!("     • {cle} : {v}\n");
            }
        }
        s
    }
}

/// Fin de la clé d'un fait : jusqu'au verbe ou à la ponctuation (« couleur préférée » dans
/// « ma couleur préférée est le vert »), 4 mots au plus.
fn fin_cle(jetons: &[String], debut: usize) -> usize {
    let mut f = debut;
    while f < jetons.len() && f < debut + 4 {
        let b = jetons[f].to_lowercase();
        if ["est", "sont", "s'", "c'", "?", "!", ".", ",", "était", "a"].contains(&b.as_str()) {
            break;
        }
        f += 1;
    }
    f.max(debut + 1).min(jetons.len())
}

/// « est-elle » → ("est", "elle") ; « a-t-il » → ("a", "il")
fn inversion(t: &str) -> Option<(String, String)> {
    let b = t.to_lowercase();
    for pron in [
        "-t-il", "-t-elle", "-t-ils", "-t-elles", "-il", "-elle", "-ils", "-elles",
    ] {
        if let Some(v) = b.strip_suffix(pron) {
            if !v.is_empty() && !v.contains('-') {
                let p = pron
                    .trim_start_matches("-t")
                    .trim_start_matches('-')
                    .to_string();
                return Some((t[..v.len()].to_string(), p));
            }
        }
    }
    None
}

fn participe(m: &str) -> bool {
    m.len() > 3
        && [
            "é", "ée", "és", "ées", "i", "ie", "is", "ies", "u", "ue", "us", "it", "ite", "its",
            "ert", "erte", "int", "inte",
        ]
        .iter()
        .any(|s| m.ends_with(s))
        && !fonction(m)
}

/// « fondée » → « fondé », « écrite » → « écrit » (après « a », pas d'accord)
fn sans_accord(m: &str) -> String {
    for (suf, rep) in [
        ("ées", "é"),
        ("ée", "é"),
        ("és", "é"),
        ("ites", "it"),
        ("ite", "it"),
        ("its", "it"),
        ("ises", "is"),
        ("ise", "is"),
        ("ues", "u"),
        ("ue", "u"),
        ("ies", "i"),
        ("ie", "i"),
        ("intes", "int"),
        ("inte", "int"),
    ] {
        if let Some(r) = m.strip_suffix(suf) {
            if r.len() >= 2 {
                return format!("{r}{rep}");
            }
        }
    }
    m.to_string()
}

const VERBES: &[&str] = &[
    "a",
    "as",
    "ont",
    "avait",
    "avais",
    "aurait",
    "est",
    "connais",
    "connait",
    "connaît",
    "aimes",
    "aime",
    "adores",
    "adore",
    "vois",
    "voit",
    "trouves",
    "trouve",
    "préfères",
    "préfère",
    "conduis",
    "conduit",
    "répares",
    "répare",
    "utilises",
    "utilise",
    "recommandes",
    "conseilles",
];

fn verbe_conjugue(m: &str) -> bool {
    VERBES.contains(&m)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex() -> Lexique {
        let mut l = Lexique::default();
        for (f, n, g, nb) in [
            ("voiture", Nature::Nom, 'f', 's'),
            ("capitale", Nature::Nom, 'f', 's'),
            ("moteur", Nature::Nom, 'm', 's'),
            ("vélo", Nature::Nom, 'm', 's'),
            ("couleur", Nature::Nom, 'f', 's'),
            ("chien", Nature::Nom, 'm', 's'),
            ("rouge", Nature::Adj, '?', 's'),
            ("préférée", Nature::Adj, 'f', 's'),
            ("vieille", Nature::Adj, 'f', 's'),
        ] {
            l.formes.entry(f.into()).or_default().push((n, g, nb));
        }
        l
    }

    fn d() -> Discours {
        Discours {
            lexique: lex(),
            actif: true,
            ..Default::default()
        }
    }

    #[test]
    fn pronom_sujet_et_genre() {
        let mut x = d();
        x.preparer("J'ai une vieille 205 GTI rouge et un vélo.");
        let p = x.preparer("Elle a quel moteur ?");
        assert_eq!(p.question, "Ma 205 GTI a quel moteur ?");
        let p = x.preparer("Il est rapide ?");
        assert!(p.question.starts_with("Mon vélo"), "{}", p.question);
    }

    #[test]
    fn possessif_et_complement() {
        let mut x = d();
        x.preparer("Parle-moi de l'Italie.");
        assert_eq!(
            x.preparer("Quelle est sa capitale ?").question,
            "Quelle est la capitale de l'Italie ?"
        );
        x.preparer("Parlons de Porsche.");
        assert_eq!(
            x.preparer("Qui l'a fondée ?").question,
            "Qui a fondé Porsche ?"
        );
    }

    #[test]
    fn ellipse() {
        let mut x = d();
        x.preparer("Quelle est la capitale de l'Italie ?");
        assert_eq!(
            x.preparer("Et de l'Espagne ?").question,
            "Quelle est la capitale de l'Espagne ?"
        );
        x.preparer("Qui a réalisé « Impitoyable » ?");
        assert_eq!(
            x.preparer("Et « Titanic » ?").question,
            "Qui a réalisé « Titanic » ?"
        );
    }

    #[test]
    fn interlocuteur() {
        let mut x = d();
        x.preparer("Je m'appelle Dimitri.");
        x.preparer("J'ai une voiture rouge.");
        x.preparer("Ma couleur préférée est le vert.");
        x.preparer("Mon chien s'appelle Rex.");
        assert_eq!(
            x.preparer("Comment je m'appelle ?")
                .reponse_directe
                .as_deref(),
            Some("Tu t'appelles Dimitri.")
        );
        assert_eq!(
            x.preparer("De quelle couleur est ma voiture ?")
                .reponse_directe
                .as_deref(),
            Some("Ta voiture est rouge.")
        );
        assert_eq!(
            x.preparer("Quelle est ma couleur préférée ?")
                .reponse_directe
                .as_deref(),
            Some("Ta couleur préférée est le vert.")
        );
        assert_eq!(
            x.preparer("Comment s'appelle mon chien ?")
                .reponse_directe
                .as_deref(),
            Some("Ton chien s'appelle Rex.")
        );
    }
}

/// Un dialogue de test (outils/dialogues.py).
pub struct Dialogue {
    pub genre: String,
    pub tours: Vec<String>,
    pub attendu_question: Option<String>,
    pub attendu_reponse: Option<String>,
    pub contient: Option<String>,
}

pub fn charger_dialogues(chemin: &str) -> Vec<Dialogue> {
    let Ok(t) = std::fs::read_to_string(chemin) else {
        return Vec::new();
    };
    t.lines()
        .filter_map(|l| crate::json::analyser(l).ok())
        .map(|j| Dialogue {
            genre: j.texte_de("type").unwrap_or_default(),
            tours: j
                .get("tours")
                .map(|x| {
                    x.liste()
                        .iter()
                        .filter_map(|t| t.texte().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
            attendu_question: j.texte_de("attendu_question"),
            attendu_reponse: j.texte_de("attendu_reponse"),
            contient: j.texte_de("contient"),
        })
        .filter(|d| !d.tours.is_empty())
        .collect()
}

#[cfg(test)]
mod debogage {
    use super::*;
    #[test]
    fn voir_mentions() {
        let lex = Lexique::charger("donnees/lexique.tsv");
        for p in [
            "J'ai une vieille Peugeot 205 rouge.",
            "Elle a quel moteur ?",
        ] {
            let j = decouper(p);
            println!("{p} → {:?}", analyser(&j, &lex, &HashSet::new()));
        }
        let mut d = Discours {
            lexique: lex,
            actif: true,
            ..Default::default()
        };
        d.preparer("J'ai une vieille Peugeot 205 rouge.");
        println!("{}", d.preparer("Elle a quel moteur ?").question);
        println!("{}", d.resume());
    }
}
