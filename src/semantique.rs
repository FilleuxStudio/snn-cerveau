//! Sémantique (v5) : le SENS des mots et des faits.
//!
//! 1. VECTEURS DE SENS (sémantique distributionnelle, indexation aléatoire,
//!    Kanerva & Sahlgren) : chaque mot reçoit un « index » creux et fixe
//!    (8 composantes ±1 parmi 512, comme un motif d'impulsions), puis un
//!    vecteur de sens = somme des index des mots qui l'entourent dans les
//!    textes et les souvenirs (fenêtre ±3, mots fréquents atténués). Deux mots
//!    employés dans les mêmes contextes (« fabrique » / « produit ») finissent
//!    proches. S'y ajoutent la morphologie (« fondé » / « fondateur ») et des
//!    paires de synonymes (donnees/synonymes.tsv). Pas de rétropropagation :
//!    une seule passe, quelques secondes, refaite à chaque démarrage.
//!    Sens d'une phrase = somme des sens des mots, pondérée par leur rareté.
//!
//! 2. GRAPHE DE FAITS : triplets sujet → relation → objet (donnees/graphe.tsv,
//!    extraits des fiches d'entraînement). La question est analysée en une
//!    ENTITÉ et une CHAÎNE de relations, appliquée de l'intérieur vers
//!    l'extérieur : « le pays du constructeur de la Clio » =
//!    pays(constructeur(Clio)). Vérification : « Est-ce que Y est la capitale
//!    de X ? », y compris à la forme négative (« n'est pas »).

use std::collections::{HashMap, HashSet};

use crate::rng::{hachage, Rng};
use crate::tokeniseur::percevoir_phrase;

pub const D: usize = 512;
const NON_NULS: usize = 8;
const FENETRE: usize = 3;

const VIDES: &[&str] = &[
    "le", "la", "les", "l", "un", "une", "des", "du", "de", "d", "a", "au", "aux", "et", "ou",
    "en", "est", "sont", "que", "qu", "qui", "quoi", "ce", "c", "se", "s", "il", "elle", "je", "j",
    "tu", "t", "on", "ne", "n", "pas", "par", "pour", "dans", "sur", "avec", "son", "sa", "ses",
    "mon", "ma", "mes", "ton", "ta", "tes", "y", "me", "m", "te", "nous", "vous", "ils", "elles",
    "leur", "leurs", "lui", "quel", "quelle", "quels", "quelles", "comment", "ou", "quand",
    "combien", "pourquoi", "cet", "cette", "ces", "plus", "tres", "ete", "etait", "ai", "as",
    "ont", "suis", "es",
];

fn vide(m: &str) -> bool {
    VIDES.contains(&m)
}

/// Index aléatoire creux et fixe d'un mot : NON_NULS positions à ±1.
fn index(mot: &str) -> [(u16, f32); NON_NULS] {
    let mut r = Rng::nouveau(hachage(mot) ^ 0x5E5A_17C0);
    let mut out = [(0u16, 0.0f32); NON_NULS];
    for o in out.iter_mut() {
        *o = (
            r.entier(D) as u16,
            if r.uniforme() < 0.5 { -1.0 } else { 1.0 },
        );
    }
    out
}

fn normaliser(v: &mut [f32]) {
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if n > 1e-9 {
        v.iter_mut().for_each(|x| *x /= n);
    }
}

/// Vecteurs de sens des mots.
#[derive(Default)]
pub struct Sens {
    mots: HashMap<String, usize>,
    vecteurs: Vec<f32>,
    df: HashMap<String, u32>,
    n_docs: u32,
}

impl Sens {
    /// Une passe sur le corpus (phrases déjà « perçues » : minuscules, sans accents).
    pub fn construire(phrases: &[Vec<String>], synonymes: &[(String, String)]) -> Self {
        let mut s = Sens::default();
        let mut freq: HashMap<&str, u32> = HashMap::new();
        for p in phrases {
            let mut vu = HashSet::new();
            for m in p {
                *freq.entry(m).or_default() += 1;
                if vu.insert(m.as_str()) {
                    *s.df.entry(m.clone()).or_default() += 1;
                }
            }
        }
        s.n_docs = phrases.len() as u32;
        let id = |s: &mut Sens, m: &str| -> usize {
            if let Some(&i) = s.mots.get(m) {
                return i;
            }
            let i = s.mots.len();
            s.mots.insert(m.to_string(), i);
            s.vecteurs.extend(std::iter::repeat(0.0).take(D));
            i
        };
        let ajouter = |v: &mut [f32], mot: &str, poids: f32| {
            for (k, sgn) in index(mot) {
                v[k as usize] += sgn * poids;
            }
        };
        for p in phrases {
            for (i, m) in p.iter().enumerate() {
                if vide(m) {
                    continue;
                }
                let k = id(&mut s, m);
                let debut = i.saturating_sub(FENETRE);
                for (j, u) in p
                    .iter()
                    .enumerate()
                    .take((i + FENETRE + 1).min(p.len()))
                    .skip(debut)
                {
                    if j == i || vide(u) {
                        continue;
                    }
                    let poids = 1.0
                        / (i.abs_diff(j) as f32)
                        / (2.0 + *freq.get(u.as_str()).unwrap_or(&1) as f32).ln();
                    ajouter(&mut s.vecteurs[k * D..(k + 1) * D], u, poids);
                }
            }
        }
        // Normalisation, morphologie et identité du mot.
        let liste: Vec<(String, usize)> = s.mots.iter().map(|(m, &i)| (m.clone(), i)).collect();
        for (m, i) in &liste {
            let v = &mut s.vecteurs[i * D..(i + 1) * D];
            normaliser(v);
            let racine: String = m.chars().take(5).collect();
            if m.chars().count() >= 5 {
                ajouter(v, &format!("#{racine}"), 0.35);
            }
            ajouter(v, m, 0.25);
            normaliser(v);
        }
        // Synonymes : chacun se rapproche de l'autre.
        for (a, b) in synonymes {
            let (ia, ib) = (id(&mut s, a), id(&mut s, b));
            if s.vecteurs[ia * D..(ia + 1) * D].iter().all(|x| *x == 0.0) {
                ajouter(&mut s.vecteurs[ia * D..(ia + 1) * D], a, 0.25);
            }
            if s.vecteurs[ib * D..(ib + 1) * D].iter().all(|x| *x == 0.0) {
                ajouter(&mut s.vecteurs[ib * D..(ib + 1) * D], b, 0.25);
            }
            let va: Vec<f32> = s.vecteurs[ia * D..(ia + 1) * D].to_vec();
            let vb: Vec<f32> = s.vecteurs[ib * D..(ib + 1) * D].to_vec();
            for k in 0..D {
                s.vecteurs[ia * D + k] += 0.9 * vb[k];
                s.vecteurs[ib * D + k] += 0.9 * va[k];
            }
            normaliser(&mut s.vecteurs[ia * D..(ia + 1) * D]);
            normaliser(&mut s.vecteurs[ib * D..(ib + 1) * D]);
        }
        s
    }

    pub fn taille(&self) -> usize {
        self.mots.len()
    }

    pub fn octets(&self) -> usize {
        self.vecteurs.len() * 4 + self.mots.len() * 48
    }

    fn vecteur(&self, m: &str) -> Option<&[f32]> {
        self.mots
            .get(m)
            .map(|&i| &self.vecteurs[i * D..(i + 1) * D])
    }

    /// Similarité cosinus de deux mots (déjà perçus).
    #[allow(dead_code)]
    pub fn similarite(&self, a: &str, b: &str) -> f32 {
        match (self.vecteur(a), self.vecteur(b)) {
            (Some(x), Some(y)) => x.iter().zip(y).map(|(p, q)| p * q).sum(),
            _ => 0.0,
        }
    }

    /// Les k mots les plus proches par le sens.
    pub fn proches(&self, mot: &str, k: usize) -> Vec<(String, f32)> {
        let m = percevoir_phrase(mot).join(" ");
        let Some(v) = self.vecteur(&m) else {
            return Vec::new();
        };
        let mut r: Vec<(String, f32)> = self
            .mots
            .iter()
            .filter(|(w, _)| **w != m && w.len() > 2)
            .map(|(w, &i)| {
                (
                    w.clone(),
                    self.vecteurs[i * D..(i + 1) * D]
                        .iter()
                        .zip(v)
                        .map(|(p, q)| p * q)
                        .sum(),
                )
            })
            .collect();
        r.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        r.truncate(k);
        r
    }

    /// Sens d'une phrase : somme des sens des mots, pondérée par leur rareté (normalisée).
    pub fn phrase(&self, texte: &str) -> Vec<f32> {
        let mut v = vec![0.0f32; D];
        for m in percevoir_phrase(texte) {
            if vide(&m) {
                continue;
            }
            let idf =
                (1.0 + self.n_docs as f32 / (1.0 + *self.df.get(&m).unwrap_or(&0) as f32)).ln();
            if let Some(x) = self.vecteur(&m) {
                for k in 0..D {
                    v[k] += idf * x[k];
                }
            } else {
                // Mot inconnu : direction aléatoire propre (son index), qui ÉLOIGNE la phrase
                // de tout souvenir au lieu d'être ignorée (sinon « Que veut dire « xyz » ? »
                // ressemblerait à toutes les questions de même forme).
                for (k, sgn) in index(&m) {
                    v[k as usize] += idf * sgn / (NON_NULS as f32).sqrt();
                }
            }
        }
        normaliser(&mut v);
        v
    }
}

/// Mémoire sémantique des souvenirs : le sens de chaque question apprise.
#[derive(Default)]
pub struct MemoireSemantique {
    pub sens: Sens,
    phrases: Vec<f32>,
    pub n: usize,
}

impl MemoireSemantique {
    pub fn indexer(&mut self, questions: &[String]) {
        self.phrases.clear();
        for q in questions {
            self.phrases.extend(self.sens.phrase(q));
        }
        self.n = questions.len();
    }

    pub fn ajouter(&mut self, question: &str) {
        let v = self.sens.phrase(question);
        self.phrases.extend(v);
        self.n += 1;
    }

    pub fn octets(&self) -> usize {
        self.sens.octets() + self.phrases.len() * 4
    }

    /// Les k souvenirs les plus proches PAR LE SENS.
    pub fn rappeler(&self, question: &str, k: usize) -> Vec<(usize, f32)> {
        let v = self.sens.phrase(question);
        if v.iter().all(|x| *x == 0.0) {
            return Vec::new();
        }
        let mut best: Vec<(usize, f32)> = Vec::with_capacity(k + 1);
        for (i, p) in self.phrases.chunks_exact(D).enumerate() {
            let s: f32 = p.iter().zip(&v).map(|(a, b)| a * b).sum();
            if best.len() < k || s > best[best.len() - 1].1 {
                best.push((i, s));
                best.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                best.truncate(k);
            }
        }
        best
    }
}

// ---------------------------------------------------------------- graphe de faits

/// Relations reconnues : (nom dans le graphe, groupes de mots déclencheurs ; tous les groupes doivent apparaître).
const RELATIONS: &[(&str, &[&[&str]])] = &[
    (
        "fondation",
        &[
            &["annee", "quand", "date"],
            &["fonde", "fondee", "cree", "creee"],
        ],
    ),
    (
        "naissance",
        &[&["annee", "quand"], &["ne", "nee", "naissance"]],
    ),
    (
        "année",
        &[
            &["annee", "quand", "date"],
            &["sorti", "sortie", "apparu", "apparue", "lance", "lancee"],
        ],
    ),
    ("numéro atomique", &[&["atomique"]]),
    ("chef-lieu", &[&["chef"], &["lieu"]]),
    ("capitale", &[&["capitale"]]),
    ("monnaie", &[&["monnaie", "devise"]]),
    ("continent", &[&["continent"]]),
    ("préfecture", &[&["prefecture"]]),
    ("région", &[&["region"]]),
    ("numéro", &[&["numero"]]),
    ("symbole", &[&["symbole"]]),
    (
        "pays",
        &[&[
            "pays",
            "vient",
            "originaire",
            "origine",
            "nationalite",
            "provient",
        ]],
    ),
    (
        "fondateur",
        &[&["fonde", "fondee", "fondateur", "fondatrice"]],
    ),
    (
        "constructeur",
        &[&[
            "constructeur",
            "fabrique",
            "fabriquee",
            "produit",
            "produite",
            "marque",
            "fabricant",
        ]],
    ),
    (
        "réalisateur",
        &[&["realise", "realisateur", "tourne", "cineaste"]],
    ),
    ("auteur", &[&["ecrit", "auteur", "redige", "ecrivain"]]),
    (
        "peintre",
        &[&["peint", "peints", "peintre", "tableau", "oeuvre"]],
    ),
    ("créateur", &[&["cree", "createur", "invente", "inventeur"]]),
    ("développeur", &[&["developpe", "developpeur", "edite"]]),
    ("longueur", &[&["longueur", "long", "mesure"]]),
    ("embouchure", &[&["jette", "embouchure"]]),
    ("altitude", &[&["altitude", "culmine", "haut", "hauteur"]]),
    ("prix", &[&["prix", "recompense", "recu"]]),
];

pub struct Fait {
    pub objet: String,
    pub phrase: String,
}

#[derive(Default)]
pub struct Graphe {
    noms: Vec<String>,
    index: HashMap<String, usize>,
    faits: HashMap<(usize, String), Fait>,
    long_max: usize,
}

/// Clé d'une entité : mots perçus, sans article initial.
fn cle(nom: &str) -> String {
    let mut m = percevoir_phrase(nom);
    while m
        .first()
        .is_some_and(|x| ["le", "la", "les", "l", "de", "du", "des", "d"].contains(&x.as_str()))
        && m.len() > 1
    {
        m.remove(0);
    }
    m.join(" ")
}

/// Ce que la question demande.
#[derive(Debug)]
pub struct Raisonnement {
    pub texte: String,
    /// étapes de la déduction (phrases des faits utilisés)
    pub etapes: Vec<String>,
    pub verification: bool,
}

impl Graphe {
    pub fn charger(chemin: &str) -> Self {
        let mut g = Graphe::default();
        if let Ok(t) = std::fs::read_to_string(chemin) {
            for l in t.lines().filter(|l| !l.starts_with('#')) {
                let c: Vec<&str> = l.split('\t').collect();
                if c.len() >= 4 {
                    let s = g.entite(c[0]);
                    g.faits.entry((s, c[1].to_string())).or_insert(Fait {
                        objet: c[2].to_string(),
                        phrase: c[3].to_string(),
                    });
                }
            }
        }
        g
    }

    fn entite(&mut self, nom: &str) -> usize {
        let k = cle(nom);
        if let Some(&i) = self.index.get(&k) {
            return i;
        }
        self.long_max = self.long_max.max(k.split(' ').count());
        let i = self.noms.len();
        self.noms.push(nom.to_string());
        self.index.insert(k, i);
        i
    }

    pub fn taille(&self) -> usize {
        self.faits.len()
    }

    /// Entité citée dans ces mots perçus : (id, début, fin). On préfère la plus longue,
    /// puis celle écrite avec une majuscule (« Fiat » plutôt que la rivière « Marque »),
    /// et jamais un simple mot déclencheur écrit en minuscules.
    fn trouver_entite(
        &self,
        mots: &[String],
        majuscules: &HashSet<String>,
    ) -> Option<(usize, usize, usize)> {
        let declencheur = |m: &str| {
            RELATIONS
                .iter()
                .any(|(_, gs)| gs.iter().any(|g| g.contains(&m)))
        };
        let mut meilleur: Option<(usize, bool, usize, usize, usize)> = None; // (longueur, propre, id, début, fin)
        for n in (1..=self.long_max.min(mots.len())).rev() {
            for d in (0..=mots.len() - n).rev() {
                let k = mots[d..d + n].join(" ");
                if n == 1 && (vide(&k) || k.len() < 2) {
                    continue;
                }
                if let Some(&i) = self.index.get(&k) {
                    let propre = mots[d..d + n].iter().any(|m| majuscules.contains(m));
                    if !propre && mots[d..d + n].iter().all(|m| declencheur(m) || vide(m)) {
                        continue;
                    }
                    let mieux = meilleur.is_none_or(|b| (n, propre) > (b.0, b.1));
                    if mieux {
                        meilleur = Some((n, propre, i, d, d + n));
                    }
                }
            }
        }
        meilleur.map(|b| (b.2, b.3, b.4))
    }

    /// Chaîne de relations citée (de l'extérieur vers l'intérieur), hors des mots de l'entité.
    fn relations(&self, mots: &[String], hors: (usize, usize)) -> Vec<&'static str> {
        let mut pris = vec![false; mots.len()];
        for p in hors.0..hors.1 {
            pris[p] = true;
        }
        let mut trouvees: Vec<(usize, &'static str)> = Vec::new();
        for (nom, groupes) in RELATIONS {
            let mut positions = Vec::new();
            for g in groupes.iter() {
                match (0..mots.len()).find(|&p| !pris[p] && g.contains(&mots[p].as_str())) {
                    Some(p) => positions.push(p),
                    None => break,
                }
            }
            if positions.len() == groupes.len() {
                for &p in &positions {
                    pris[p] = true;
                }
                trouvees.push((*positions.iter().min().unwrap(), nom));
            }
        }
        trouvees.sort();
        trouvees.into_iter().map(|t| t.1).collect()
    }

    /// Applique la chaîne de relations à l'entité (de l'intérieur vers l'extérieur).
    fn appliquer(&self, e: usize, chaine: &[&str]) -> Option<(String, Vec<String>)> {
        let mut cur = e;
        let mut etapes = Vec::new();
        let mut obj = String::new();
        for (i, r) in chaine.iter().rev().enumerate() {
            let f = self.faits.get(&(cur, r.to_string()))?;
            etapes.push(f.phrase.clone());
            obj = f.objet.clone();
            if i + 1 < chaine.len() {
                cur = *self.index.get(&cle(&f.objet))?;
            }
        }
        Some((obj, etapes))
    }

    /// Résout la chaîne, en tolérant un mot de relation de trop (« la région Bretagne »).
    fn resoudre(&self, e: usize, chaine: &[&'static str]) -> Option<(String, Vec<String>)> {
        if chaine.is_empty() {
            return None;
        }
        if let Some(r) = self.appliquer(e, chaine) {
            return Some(r);
        }
        // « Le constructeur de la Clio, il vient de quel pays ? » : la relation demandée vient après.
        if chaine.len() == 2 {
            let inverse = [chaine[1], chaine[0]];
            if let Some(r) = self.appliquer(e, &inverse) {
                return Some(r);
            }
        }
        if chaine.len() > 1 {
            for i in (0..chaine.len()).rev() {
                let mut c = chaine.to_vec();
                c.remove(i);
                if let Some(r) = self.appliquer(e, &c) {
                    return Some(r);
                }
            }
        }
        None
    }

    /// Répond par déduction, si la question porte sur des faits du graphe.
    pub fn raisonner(&self, question: &str) -> Option<Raisonnement> {
        if self.faits.is_empty() {
            return None;
        }
        let bas = question.to_lowercase().replace('’', "'");
        // Vérification : « Est-ce que Y (n')est (pas) la capitale de X ? »
        for debut in [
            "est-ce que ",
            "est-ce qu'",
            "est-il vrai que ",
            "est il vrai que ",
            "c'est vrai que ",
        ] {
            if let Some(reste) = bas.trim().strip_prefix(debut) {
                let reste_orig = &question.trim()[question.trim().len() - reste.len()..];
                let (pos, neg, lg) = if let Some(p) = reste.find(" n'est pas ") {
                    (p, true, " n'est pas ".len())
                } else if let Some(p) = reste.find(" n'est ") {
                    (p, true, " n'est ".len())
                } else if let Some(p) = reste.find(" est ") {
                    (p, false, " est ".len())
                } else {
                    continue;
                };
                let valeur = reste_orig[..pos].trim();
                let suite = reste_orig[pos + lg..].trim_end_matches(['?', ' ']);
                let suite = suite.strip_suffix(" pas").unwrap_or(suite);
                let mots = percevoir_phrase(suite);
                let (e, d, f) = self.trouver_entite(&mots, &majuscules(suite))?;
                let chaine = self.relations(&mots, (d, f));
                let (obj, etapes) = self.resoudre(e, &chaine)?;
                let egal = cle(valeur) == cle(&obj)
                    || cle(&obj).contains(&cle(valeur)) && cle(valeur).len() > 3;
                let explication = etapes.join(" ");
                let texte = match (neg, egal) {
                    (false, true) => format!("Oui : {explication}"),
                    (false, false) => format!("Non : {explication}"),
                    (true, false) => format!("Oui, {valeur} n'est pas {suite} : {explication}"),
                    (true, true) => format!("Non, justement : {explication}"),
                };
                return Some(Raisonnement {
                    texte,
                    etapes,
                    verification: true,
                });
            }
        }
        // Question directe ou en plusieurs étapes.
        let mots = percevoir_phrase(question);
        let (e, d, f) = self.trouver_entite(&mots, &majuscules(question))?;
        let chaine = self.relations(&mots, (d, f));
        let (obj, etapes) = self.resoudre(e, &chaine)?;
        let texte = if etapes.len() == 1 {
            etapes[0].clone()
        } else {
            let corps: Vec<String> = etapes
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let p = p.trim_end_matches('.');
                    if i == 0 {
                        minuscule_initiale(p)
                    } else {
                        format!("et {}", minuscule_initiale(p))
                    }
                })
                .collect();
            format!("{obj} : {}.", corps.join(", "))
        };
        Some(Raisonnement {
            texte,
            etapes,
            verification: false,
        })
    }
}

/// Formes perçues des mots écrits avec une majuscule (hors début de phrase).
fn majuscules(texte: &str) -> HashSet<String> {
    let jetons = crate::tokeniseur::decouper(texte);
    jetons
        .iter()
        .enumerate()
        .filter(|(i, t)| {
            *i > 0
                && t.chars()
                    .next()
                    .is_some_and(|c| c.is_uppercase() || c.is_ascii_digit())
        })
        .flat_map(|(_, t)| percevoir_phrase(t))
        .collect()
}

fn minuscule_initiale(p: &str) -> String {
    let mut c = p.chars();
    match (c.next(), p.split_whitespace().next()) {
        (Some(x), Some(m))
            if ["Le", "La", "Les", "L'", "Un", "Une"]
                .iter()
                .any(|a| m.starts_with(a)) =>
        {
            x.to_lowercase().collect::<String>() + c.as_str()
        }
        _ => p.to_string(),
    }
}

/// Paires de synonymes (donnees/synonymes.tsv), déjà perçues.
pub fn charger_synonymes(chemin: &str) -> Vec<(String, String)> {
    std::fs::read_to_string(chemin)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let (a, b) = l.split_once('\t')?;
            Some((percevoir_phrase(a).join(" "), percevoir_phrase(b).join(" ")))
        })
        .filter(|(a, b)| !a.is_empty() && !b.is_empty() && !a.contains(' ') && !b.contains(' '))
        .collect()
}

/// Un test sémantique (outils/graphe.py).
pub struct TestSemantique {
    pub genre: String,
    pub question: String,
    pub attendu: Option<String>,
    pub contient: Option<String>,
    pub oui_non: Option<String>,
}

pub fn charger_tests(chemin: &str) -> Vec<TestSemantique> {
    let Ok(t) = std::fs::read_to_string(chemin) else {
        return Vec::new();
    };
    t.lines()
        .filter_map(|l| crate::json::analyser(l).ok())
        .map(|j| TestSemantique {
            genre: j.texte_de("type").unwrap_or_default(),
            question: j.texte_de("question").unwrap_or_default(),
            attendu: j.texte_de("attendu"),
            contient: j.texte_de("contient"),
            oui_non: j.texte_de("oui_non"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graphe() -> Graphe {
        let mut g = Graphe::default();
        for (s, r, o, p) in [
            (
                "Renault Clio",
                "constructeur",
                "Renault",
                "La Renault Clio est fabriquée par Renault.",
            ),
            ("Renault", "pays", "France", "Renault vient de France."),
            (
                "France",
                "capitale",
                "Paris",
                "La capitale de la France est Paris.",
            ),
            (
                "Italie",
                "capitale",
                "Rome",
                "La capitale de l'Italie est Rome.",
            ),
            (
                "Bretagne",
                "chef-lieu",
                "Rennes",
                "Le chef-lieu de la région Bretagne est Rennes.",
            ),
        ] {
            let i = g.entite(s);
            g.faits.insert(
                (i, r.into()),
                Fait {
                    objet: o.into(),
                    phrase: p.into(),
                },
            );
        }
        g
    }

    #[test]
    fn deduction() {
        let g = graphe();
        let r = g
            .raisonner("De quel pays vient le constructeur de la Renault Clio ?")
            .unwrap();
        assert!(r.texte.starts_with("France"), "{}", r.texte);
        let r = g
            .raisonner("Quelle est la capitale du pays d'origine de Renault ?")
            .unwrap();
        assert!(r.texte.starts_with("Paris"), "{}", r.texte);
        assert_eq!(
            g.raisonner("Quel est le chef-lieu de la région Bretagne ?")
                .unwrap()
                .texte,
            "Le chef-lieu de la région Bretagne est Rennes."
        );
    }

    #[test]
    fn verification_et_negation() {
        let g = graphe();
        assert!(g
            .raisonner("Est-ce que Rome est la capitale de l'Italie ?")
            .unwrap()
            .texte
            .starts_with("Oui"));
        assert!(g
            .raisonner("Est-ce que Paris est la capitale de l'Italie ?")
            .unwrap()
            .texte
            .starts_with("Non"));
        assert!(g
            .raisonner("Est-ce que Paris n'est pas la capitale de l'Italie ?")
            .unwrap()
            .texte
            .starts_with("Oui"));
        assert!(g
            .raisonner("Est-ce que Rome n'est pas la capitale de l'Italie ?")
            .unwrap()
            .texte
            .starts_with("Non"));
    }

    #[test]
    fn sens() {
        let phrases: Vec<Vec<String>> = [
            "renault fabrique la clio",
            "peugeot produit la 208",
            "renault produit la megane",
            "peugeot fabrique la 308",
            "le chat dort sur le canape",
            "le chien dort sur le tapis",
        ]
        .iter()
        .map(|p| p.split(' ').map(String::from).collect())
        .collect();
        let s = Sens::construire(&phrases, &[]);
        assert!(s.similarite("fabrique", "produit") > s.similarite("fabrique", "dort"));
    }
}

#[cfg(test)]
mod robustesse {
    use super::*;
    #[test]
    fn variantes_libres() {
        let g = Graphe::charger("donnees/graphe.tsv");
        for q in [
            "Le constructeur de la Fiat Barchetta, il vient de quel pays ?",
            "Dans quel pays est basé le fabricant de la Fiat Barchetta ?",
            "La Fiat Barchetta est produite par quelle marque ?",
            "Qui fabrique la Fiat Barchetta ?",
            "La capitale de l'Italie, c'est bien Rome ?",
            "Rome est-elle la capitale de l'Italie ?",
            "Est-ce que Milan est la capitale de l'Italie ?",
            "Quelle est la capitale du pays d'où vient Fiat ?",
            "Fiat, c'est une marque de quel pays ?",
            "En quelle année a été fondé Fiat ?",
            "Qui a fondé Fiat ?",
            "Combien mesure la Loire ?",
            "Où se jette la Loire ?",
        ] {
            println!("{q}\n   → {:?}", g.raisonner(q).map(|r| r.texte));
        }
    }
}
