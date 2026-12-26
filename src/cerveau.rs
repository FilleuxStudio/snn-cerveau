//! Le cerveau : tissu à impulsions + cortex + hippocampe + sommeil.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::thread;

use crate::analogie;
use crate::conscience::{self, Candidat, Contexte, ModeleDeSoi, Trace};
use crate::cortex::{Cortex, B};
use crate::discours::Discours;
use crate::hippocampe::{Code, Hippocampe};
use crate::lecture::Lecture;
use crate::params::Params;
use crate::reseau::{Etat, Tissu};
use crate::rng::Rng;
use crate::sauvegarde::{Ecrivain, Lecteur};
use crate::semantique::{Graphe, MemoireSemantique};
use crate::tokeniseur::{decouper, percevoir_phrase, recoller};

pub const REP: u32 = 0;
pub const FIN: u32 = 1;
const TAUX_SOMMEIL: f32 = 2.0;
const TAUX_RAPIDE: f32 = 1.0;
const TAILLE_LOT: usize = 256;
pub const SEUIL_RAPPEL: f32 = 0.85;
pub const SEUIL_LECTURE: f32 = 0.75;
pub const SEUIL_CONFIANCE: f32 = 0.40;
/// Part des souvenirs déjà consolidés rejoués à chaque cycle après le premier (v5).
const REJEU_CONSOLIDES: f32 = 0.35;
/// Arrêt des époques quand la surprise baisse de moins de 3 % (v5).
const ARRET_EPOQUES: f32 = 0.03;
/// Pression de sommeil (v5.1) à partir de laquelle Leffy se dit fatigué et
/// va dormir à la fin de la conversation. Un fait nouveau ajoute 1 + sa surprise.
pub const SEUIL_FATIGUE: f32 = 3.0;
/// Pression à partir de laquelle il prévient qu'il fatigue, en pleine conversation.
pub const FATIGUE_FORTE: f32 = 30.0;
const LONGUEUR_MAX: usize = 40;
const MAGIQUE: u32 = 0x534E_4E34; // "SNN4"

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Source {
    Cortex,
    Hippocampe,
    /// Citation d'un texte lu (mémoire de lecture).
    Lecture,
    /// Supposition par analogie, présentée comme telle.
    Supposition,
    /// Déduction sur le graphe de faits (v5).
    Raisonnement,
    Incertain,
}

#[derive(Clone)]
pub struct Reponse {
    pub texte: String,
    pub source: Source,
    pub confiance: f32,
    pub souvenir: Option<String>,
    pub inconnus: Vec<String>,
    /// Question du souvenir qui a servi de modèle à une supposition.
    pub analogie: Option<String>,
    /// Souvenir le plus proche et sa similarité (affiché avec SNN_DEBUG=1).
    pub plus_proche: Option<(String, f32)>,
    /// Mesures pour le banc d'essai.
    pub duree_ms: f32,
    pub impulsions: u64,
    pub pas: u64,
    pub jetons: usize,
    /// Cycles de réflexion utilisés (1 = réponse immédiate).
    pub cycles: usize,
    /// La réponse a « gagné » l'espace de travail global.
    pub ignition: bool,
}

/// États du tissu pour chaque mot à prédire d'un souvenir (calculés une
/// fois : le tissu étant fixe, rejouer un souvenir ne coûte que la lecture).
/// v5 : stockage COMPACT, 4 octets par entrée au lieu de 8 : indice sur 17 bits
/// + valeur (toujours ≥ 0) en bfloat16 sans signe sur 15 bits. Moitié moins de
/// RAM, et un sommeil plus rapide (moins de mémoire à parcourir).
struct Sequence {
    debuts: Vec<u32>,
    donnees: Vec<u32>,
}

const BITS_VALEUR: u32 = 15;
/// Dimension maximale représentable (3 × lecture + 1 < 2^17).
pub const DIM_MAX: usize = 1 << 17;

impl Sequence {
    fn de(codes: &[Code]) -> Self {
        let mut debuts = Vec::with_capacity(codes.len() + 1);
        let mut donnees = Vec::with_capacity(codes.iter().map(|c| c.len()).sum());
        for c in codes {
            debuts.push(donnees.len() as u32);
            for &(i, v) in c {
                let b = (v.max(0.0).to_bits().wrapping_add(0x8000)) >> 16;
                donnees.push((i << BITS_VALEUR) | (b & 0x7FFF));
            }
        }
        debuts.push(donnees.len() as u32);
        Sequence { debuts, donnees }
    }
    fn len(&self) -> usize {
        self.debuts.len() - 1
    }
    fn code(&self, pos: usize, out: &mut Code) {
        out.clear();
        let (a, b) = (self.debuts[pos] as usize, self.debuts[pos + 1] as usize);
        out.extend(
            self.donnees[a..b]
                .iter()
                .map(|&x| (x >> BITS_VALEUR, f32::from_bits((x & 0x7FFF) << 16))),
        );
    }
    fn octets(&self) -> usize {
        self.donnees.len() * 4 + self.debuts.len() * 4
    }
}

pub struct Cerveau {
    pub p: Params,
    pub tissu: Tissu,
    pub cortex: Cortex,
    pub hippocampe: Hippocampe,
    pub mots: Vec<String>,
    index: HashMap<String, u32>,
    connus: HashSet<String>,
    rng: Rng,
    pub nouveaux: usize,
    etat: Etat,
    caches: Vec<Option<Sequence>>,
    pub activite: f32,
    alerte_ram: bool,
    /// Lexique appris par /sens : mot perçu → expression équivalente.
    pub synonymes: HashMap<String, String>,
    /// Nombre de réponses contenant chaque mot (un mot rare = spécifique à un fait).
    freq: HashMap<String, u32>,
    /// Textes libres lus (romans, articles…).
    pub lecture: Lecture,
    /// Souvenirs appris depuis le dernier sommeil (pour la sieste rapide).
    recents: Vec<usize>,
    /// Pression de sommeil (v5.1) : monte avec ce qu'il apprend, retombe en dormant.
    pub pression: f32,
    /// Modèle de soi (métacognition, compétences, dernière trace).
    pub soi: ModeleDeSoi,
    /// Mémoire de la conversation (v4.5).
    pub discours: Discours,
    /// Sens des mots et des souvenirs (v5).
    pub memsem: MemoireSemantique,
    /// Graphe de faits (v5).
    pub graphe: Graphe,
    /// Paires de synonymes (donnees/synonymes.tsv), pour l'auto-évaluation.
    pub syn_sens: HashMap<String, String>,
    /// Courbe d'apprentissage du dernier sommeil : (cycle, consolidés, total, jetons rejoués cumulés).
    pub courbe: Vec<(usize, usize, usize, u64)>,
    /// Surprise moyenne par époque : (cycle, époque, surprise).
    pub pertes: Vec<(usize, usize, f32)>,
}

// ---------- Fonctions « pures » (partageables entre threads) ----------

fn lire_question(t: &Tissu, e: &mut Etat, question: &str) {
    e.reinitialiser();
    for m in percevoir_phrase(question) {
        t.presenter_mot(e, &m);
    }
    t.fixer_contexte(e);
    t.presenter_mot(e, "<rep>");
}

fn sequence(t: &Tissu, e: &mut Etat, mots: &[String], question: &str, reponse: &[u32]) -> Sequence {
    lire_question(t, e, question);
    let mut seq = Vec::with_capacity(reponse.len() + 1);
    for k in 0..=reponse.len() {
        let mut x = Vec::new();
        t.caracteristiques(e, &mut x);
        seq.push(x);
        if k < reponse.len() {
            t.presenter_mot(e, &mots[reponse[k] as usize]);
        }
    }
    Sequence::de(&seq)
}

/// Le cortex produit la réponse mot à mot. Confiance = probabilité minimale.
fn generer(
    t: &Tissu,
    c: &Cortex,
    mots: &[String],
    e: &mut Etat,
    question: &str,
    threads: usize,
) -> (Vec<u32>, f32) {
    let r = generer_n(t, c, mots, e, question, threads);
    (r.0, r.1)
}

fn generer_n(
    t: &Tissu,
    c: &Cortex,
    mots: &[String],
    e: &mut Etat,
    question: &str,
    threads: usize,
) -> (Vec<u32>, f32, usize) {
    lire_question(t, e, question);
    let mut sortie: Vec<u32> = Vec::new();
    let mut confiance: f32 = 1.0;
    let mut x = Vec::new();
    let mut jetons = 0;
    for _ in 0..LONGUEUR_MAX {
        jetons += 1;
        t.caracteristiques(e, &mut x);
        let p = c.probabilites(&x, &[REP], threads);
        let (m, pm) =
            p.iter().enumerate().fold(
                (0usize, -1.0f32),
                |a, (k, &v)| if v > a.1 { (k, v) } else { a },
            );
        confiance = confiance.min(pm);
        if m as u32 == FIN {
            break;
        }
        sortie.push(m as u32);
        // Garde-fou : une boucle signale une confusion (motif de 1-2 mots
        // répété 3 fois, ou motif de 3-6 mots répété 2 fois).
        let l = sortie.len();
        let boucle = |p: usize| {
            let r = if p <= 2 { 3 } else { 2 };
            l >= r * p && (1..r).all(|i| sortie[l - p..] == sortie[l - (i + 1) * p..l - i * p])
        };
        if let Some(per) = (1..=6).find(|&p| boucle(p)) {
            sortie.truncate(l - per);
            confiance = 0.0;
            break;
        }
        t.presenter_mot(e, &mots[m]);
    }
    (sortie, confiance, jetons)
}

pub fn texte_de(mots: &[String], ids: &[u32]) -> String {
    let v: Vec<&str> = ids.iter().map(|&i| mots[i as usize].as_str()).collect();
    recoller(&v)
}

/// Tout ce qu'il faut pour répondre, en lecture seule (partageable entre threads).
struct Vue<'a> {
    t: &'a Tissu,
    c: &'a Cortex,
    mots: &'a [String],
    index: &'a HashMap<String, u32>,
    h: &'a Hippocampe,
    connus: &'a HashSet<String>,
    freq: &'a HashMap<String, u32>,
    lecture: &'a Lecture,
    prudence: f32,
    /// Modèle de soi (None = décision fixe de la v3).
    soi: Option<&'a ModeleDeSoi>,
    fatigue: f32,
    reflexion: usize,
    sem: Option<&'a MemoireSemantique>,
    graphe: Option<&'a Graphe>,
}

/// Supposition par analogie (voir analogie.rs). Renvoie (texte, confiance, question modèle).
///
/// Comme un humain, il propose une réponse DU BON TYPE : les candidats pour
/// le trou sont les réponses des souvenirs « frères » (autres capitales,
/// autres auteurs, autres nombres…) ; le réseau à impulsions choisit parmi eux.
fn supposer(v: &Vue, e: &mut Etat, question: &str) -> Option<(String, f32, String, f32, bool)> {
    if v.prudence >= 1.0 {
        return None;
    }
    let seuil = 0.25 + 0.5 * v.prudence;
    let rare = |m: &str| v.freq.get(m).copied().unwrap_or(0) <= 10;
    let proches = v.h.rappeler_k(question, 40, true);
    let mut x = Vec::new();
    for &(k, sim) in proches.iter().take(3) {
        if sim < seuil {
            break;
        }
        let ep = &v.h.episodes[k];
        let r_mem = texte_de(v.mots, &ep.reponse);
        let Some(g) = analogie::construire(question, &ep.question, &r_mem, rare, |m| {
            v.connus.contains(m)
        }) else {
            continue;
        };
        // Garde-fous : (1) un vrai mot nouveau ne se « reformule » pas ;
        // (2) on ne devine pas par analogie des faits sur soi ou la conversation.
        let personnel = matches!(
            ep.categorie.as_str(),
            "conversation" | "identité" | "goûts" | "langues" | "piège"
        );
        if (g.paraphrase && g.nouveaute) || (!g.paraphrase && personnel) {
            continue;
        }
        // Candidats : réponses propres des souvenirs frères, sauf celle du modèle.
        let propre_modele = analogie::reponse_propre(&ep.question, &r_mem, rare);
        let mut candidats: Vec<Vec<String>> = Vec::new();
        for &(f, sf) in &proches {
            let ef = &v.h.episodes[f];
            if f == k || sf < seuil * 0.5 || !analogie::meme_forme(&ep.question, &ef.question) {
                continue;
            }
            if let Some(c) =
                analogie::reponse_propre(&ef.question, &texte_de(v.mots, &ef.reponse), rare)
            {
                if Some(&c) != propre_modele.as_ref() && !candidats.contains(&c) {
                    candidats.push(c);
                }
            }
        }
        if !g.trous.is_empty() && candidats.is_empty() {
            continue;
        }
        // Remplissage : un seul trou contigu est remplacé par une réponse candidate.
        lire_question(v.t, e, question);
        let mut sortie: Vec<String> = Vec::new();
        let mut p_choix = 1.0f32;
        let mut i = 0;
        while i < g.jetons.len() {
            if g.trous.contains(&i) {
                v.t.caracteristiques(e, &mut x);
                let p = v.c.probabilites(&x, &[REP, FIN], 1);
                let score = |c: &Vec<String>| v.index.get(&c[0]).map_or(0.0, |&id| p[id as usize]);
                let total: f32 = candidats.iter().map(score).sum::<f32>().max(1e-9);
                let meilleur = candidats
                    .iter()
                    .max_by(|a, b| score(a).partial_cmp(&score(b)).unwrap())
                    .unwrap();
                p_choix = score(meilleur) / total;
                for m in meilleur {
                    v.t.presenter_mot(e, m);
                    sortie.push(m.clone());
                }
                while i < g.jetons.len() && g.trous.contains(&i) {
                    i += 1;
                }
                continue;
            }
            v.t.presenter_mot(e, &g.jetons[i]);
            sortie.push(g.jetons[i].clone());
            i += 1;
        }
        let refs: Vec<&str> = sortie.iter().map(|s| s.as_str()).collect();
        // Une supposition reste toujours moins sûre qu'un souvenir.
        return Some((
            recoller(&refs),
            0.8 * sim * p_choix,
            ep.question.clone(),
            sim,
            g.paraphrase,
        ));
    }
    None
}

/// Chaîne de décision : cortex (sûr) → hippocampe (je crois) →
/// supposition par analogie (je suppose) → « je ne sais pas ».
/// Fonction pure (partageable entre threads). Renvoie aussi l'indice du
/// souvenir rappelé, pour le renforcer.
fn repondre_pur(v: &Vue, e: &mut Etat, question: &str, threads: usize) -> (Reponse, Option<usize>) {
    let (t, c, mots, h, connus) = (v.t, v.c, v.mots, v.h, v.connus);
    let debut = std::time::Instant::now();
    let (p0, s0) = (e.nb_pointes, e.nb_pas);
    let inconnus: Vec<String> = percevoir_phrase(question)
        .into_iter()
        .filter(|m| !connus.contains(m))
        .collect();
    let (ids, conf, jetons) = generer_n(t, c, mots, e, question, threads);
    let brut = h.rappeler(question);
    let plus_proche = brut.map(|(k, s)| (h.episodes[k].question.clone(), s));
    let rappel = brut.filter(|&(_, s)| s >= SEUIL_RAPPEL);
    let mut rappele = None;
    // Nouveauté douce : un mot inconnu interdit la réponse « par cœur » du
    // cortex, mais l'hippocampe peut encore reconnaître la question (les mots
    // inconnus y pèsent comme des mots rares et font baisser la similarité).
    let (texte, source, confiance, souvenir) =
        if conf >= SEUIL_CONFIANCE && !ids.is_empty() && inconnus.is_empty() {
            (texte_de(mots, &ids), Source::Cortex, conf, None)
        } else if let Some((k, s)) = rappel {
            rappele = Some(k);
            (
                texte_de(mots, &h.episodes[k].reponse),
                Source::Hippocampe,
                s,
                Some(h.episodes[k].question.clone()),
            )
        } else {
            (texte_de(mots, &ids), Source::Incertain, conf, None)
        };
    let (mut texte, mut source, mut confiance, mut souvenir) = (texte, source, confiance, souvenir);
    let mut analogie = None;
    if source == Source::Incertain {
        // Analogie forte d'abord (c'est presque la même question), puis
        // lecture (au moins 3 mots), puis analogie plus lointaine.
        let supp = supposer(v, e, question);
        let forte = supp.as_ref().is_some_and(|s| s.3 >= 0.7);
        let lu = if forte || percevoir_phrase(question).len() < 3 {
            None
        } else {
            v.lecture
                .chercher(question)
                .filter(|&(_, sc)| sc >= SEUIL_LECTURE)
        };
        if let Some((k, sc)) = lu {
            let ps = &v.lecture.passages[k];
            texte = ps.texte.clone();
            source = Source::Lecture;
            confiance = sc;
            souvenir = Some(v.lecture.titres[ps.source as usize].clone());
        } else if let Some((tx, cf, q, sim, paraphrase)) = supp {
            texte = tx;
            if paraphrase {
                // Simple reformulation d'une question connue : « j'ai compris… »
                source = Source::Hippocampe;
                confiance = sim;
                souvenir = Some(q);
            } else {
                source = Source::Supposition;
                confiance = cf;
                analogie = Some(q);
            }
        }
    }
    let rep = Reponse {
        texte,
        source,
        confiance,
        souvenir,
        inconnus,
        analogie,
        plus_proche,
        duree_ms: debut.elapsed().as_secs_f32() * 1000.0,
        impulsions: e.nb_pointes - p0,
        pas: e.nb_pas - s0,
        jetons,
        cycles: 1,
        ignition: false,
    };
    (rep, rappele)
}

// ---------- Conscience fonctionnelle (v4) ----------

/// Réflexion : ne garder que les mots-clés (mots rares ou inconnus) de la question.
/// « Est-ce que tu pourrais me dire c'est quoi la Spyker C8 ? » → « Spyker C8 »
fn mots_cles(v: &Vue, question: &str) -> Option<String> {
    let seuil = (v.h.episodes.len() / 100).max(5) as u32;
    let garde: Vec<String> = decouper(question)
        .into_iter()
        .filter(|m| {
            percevoir_phrase(m)
                .iter()
                .any(|p| v.freq.get(p).copied().unwrap_or(0) <= seuil)
        })
        .collect();
    let refs: Vec<&str> = garde.iter().map(|s| s.as_str()).collect();
    let t = recoller(&refs);
    (!garde.is_empty() && conscience::cle(&t) != conscience::cle(question)).then_some(t)
}

/// Candidats trouvés par les mots-clés seuls (rappel élargi de la réflexion).
fn candidats_mots_cles(v: &Vue, question: &str, cycle: usize, k: usize) -> Vec<Candidat> {
    let Some(mc) = mots_cles(v, question) else {
        return Vec::new();
    };
    v.h.rappeler_k(&mc, k, false)
        .into_iter()
        .map(|(j, _)| {
            let ep = &v.h.episodes[j];
            // Le signal reste la ressemblance avec la question ENTIÈRE : trouver « Ferrari »
            // dans un souvenir ne dit pas qui a fondé Ferrari.
            let sim = v.h.similarite(question, j);
            let mut x = Candidat::nouveau(1, texte_de(v.mots, &ep.reponse), sim, question, cycle);
            x.ids = Some(ep.reponse.clone());
            x.substitution = substitution(v, question, &ep.question);
            x.souvenir = Some(ep.question.clone());
            x.episode = Some(j);
            x.categorie = ep.categorie.clone();
            x.mots_cles = true;
            x
        })
        .collect()
}

/// Signature d'un « faux ami » : un mot rare de la question est absent du
/// souvenir ET un mot rare du souvenir est absent de la question.
fn substitution(v: &Vue, question: &str, souvenir: &str) -> f32 {
    let rare = |m: &String| v.freq.get(m).copied().unwrap_or(0) <= 10 || !v.connus.contains(m);
    let (a, b) = (percevoir_phrase(question), percevoir_phrase(souvenir));
    let en_trop = a.iter().any(|m| rare(m) && !b.contains(m));
    let manquant = b.iter().any(|m| rare(m) && !a.contains(m));
    // « ma couleur préférée » ≠ « ta couleur préférée » : qui parle de qui ?
    let personne = |v: &[String], liste: &[&str]| v.iter().any(|m| liste.contains(&m.as_str()));
    let (moi, toi) = (
        ["je", "j", "me", "m", "moi", "mon", "ma", "mes"],
        ["tu", "t", "te", "toi", "ton", "ta", "tes"],
    );
    if personne(&a, &moi) != personne(&b, &moi) && personne(&a, &toi) != personne(&b, &toi) {
        return 1.0;
    }
    match (en_trop, manquant) {
        (true, true) => 1.0,
        (true, false) | (false, true) => 0.4,
        _ => 0.0,
    }
}

/// Chaque module propose sa réponse (sans seuil : c'est la métacognition qui juge).
fn candidats_modules(
    v: &Vue,
    e: &mut Etat,
    question: &str,
    cycle: usize,
    threads: usize,
) -> (Vec<Candidat>, usize) {
    let mut c = Vec::new();
    let (ids, conf, jetons) = generer_n(v.t, v.c, v.mots, e, question, threads);
    if !ids.is_empty() {
        let mut k = Candidat::nouveau(0, texte_de(v.mots, &ids), conf, question, cycle);
        k.ids = Some(ids);
        c.push(k);
    }
    if let Some((k, s)) = v.h.rappeler(question) {
        let ep = &v.h.episodes[k];
        let mut x = Candidat::nouveau(1, texte_de(v.mots, &ep.reponse), s, question, cycle);
        x.ids = Some(ep.reponse.clone());
        x.souvenir = Some(ep.question.clone());
        x.episode = Some(k);
        x.categorie = ep.categorie.clone();
        x.substitution = substitution(v, question, &ep.question);
        c.push(x);
    }
    // Rappel par le SENS (v5) : souvenirs proches même sans mots en commun.
    if let Some(sem) = v.sem {
        let deja = c.iter().find(|x| x.module == 1).and_then(|x| x.episode);
        for (k, s) in sem.rappeler(question, 2) {
            if Some(k) == deja || s < 0.45 || k >= v.h.episodes.len() {
                continue;
            }
            let ep = &v.h.episodes[k];
            let mut x = Candidat::nouveau(1, texte_de(v.mots, &ep.reponse), s, question, cycle);
            x.ids = Some(ep.reponse.clone());
            x.souvenir = Some(ep.question.clone());
            x.episode = Some(k);
            x.categorie = ep.categorie.clone();
            x.substitution = substitution(v, question, &ep.question);
            x.semantique = true;
            c.push(x);
        }
    }
    // Raisonnement sur le graphe de faits (v5) : déduction en une ou plusieurs étapes.
    if let Some(g) = v.graphe {
        if let Some(r) = g.raisonner(question) {
            let mut x = Candidat::nouveau(4, r.texte, 1.0, question, cycle);
            x.souvenir = Some(
                format!(
                    "{} étape{}",
                    r.etapes.len(),
                    if r.etapes.len() > 1 { "s" } else { "" }
                ) + &if r.verification {
                    ", vérification".to_string()
                } else {
                    String::new()
                },
            );
            c.push(x);
        }
    }
    if percevoir_phrase(question).len() >= 3 {
        if let Some((k, sc)) = v.lecture.chercher(question) {
            let ps = &v.lecture.passages[k];
            let mut x = Candidat::nouveau(2, ps.texte.clone(), sc, question, cycle);
            x.souvenir = Some(v.lecture.titres[ps.source as usize].clone());
            c.push(x);
        }
    }
    if let Some((tx, cf, q, sim, paraphrase)) = supposer(v, e, question) {
        let mut x = if paraphrase {
            let mut x = Candidat::nouveau(1, tx, sim, question, cycle);
            x.paraphrase = true;
            x.substitution = substitution(v, question, &q);
            x.souvenir = Some(q);
            x
        } else {
            let mut x = Candidat::nouveau(3, tx, cf, question, cycle);
            x.analogie = Some(q);
            x
        };
        x.cycle = cycle;
        c.push(x);
    }
    (c, jetons)
}

/// Vérification par le cortex : probabilité moyenne qu'il attribue, mot à mot,
/// à la réponse candidate (« est-ce que ça sonne juste ? »).
fn verifier(v: &Vue, e: &mut Etat, cand: &Candidat) -> f32 {
    let ids: Vec<u32> = match &cand.ids {
        Some(i) => i.clone(),
        None => {
            let mut out = Vec::new();
            for m in decouper(&cand.texte) {
                match v.index.get(&m) {
                    Some(&i) => out.push(i),
                    None => return 0.0,
                }
            }
            out
        }
    };
    if ids.is_empty() {
        return 0.0;
    }
    lire_question(v.t, e, &cand.question_vue);
    let mut x = Vec::new();
    let mut somme = 0.0;
    for (k, &id) in ids.iter().chain(std::iter::once(&FIN)).enumerate() {
        v.t.caracteristiques(e, &mut x);
        let p = v.c.probabilites(&x, &[REP], 1);
        somme += p[id as usize];
        if k < ids.len() {
            v.t.presenter_mot(e, &v.mots[id as usize]);
        }
    }
    somme / (ids.len() + 1) as f32
}

fn contexte(v: &Vue, question: &str) -> (Contexte, Vec<String>, Option<(String, f32)>) {
    let mots = percevoir_phrase(question);
    let inconnus: Vec<String> = mots
        .iter()
        .filter(|m| !v.connus.contains(*m))
        .cloned()
        .collect();
    let brut = v.h.rappeler(question);
    let ctx = Contexte {
        frac_inconnus: inconnus.len() as f32 / mots.len().max(1) as f32,
        sim_hippo: brut.map_or(0.0, |b| b.1),
        fatigue: v.fatigue,
    };
    (
        ctx,
        inconnus,
        brut.map(|(k, s)| (v.h.episodes[k].question.clone(), s)),
    )
}

/// Réponse « consciente » : compétition dans l'espace de travail global,
/// réflexion si aucune réponse ne s'impose.
fn repondre_conscient(
    v: &Vue,
    e: &mut Etat,
    question: &str,
    threads: usize,
) -> (Reponse, Option<usize>, Trace) {
    let soi = v.soi.expect("modèle de soi");
    let debut = std::time::Instant::now();
    let (p0, s0) = (e.nb_pointes, e.nb_pas);
    let (ctx, inconnus, plus_proche) = contexte(v, question);
    let theta = 0.35 + 0.3 * v.prudence;
    let beta = 2.0;
    let comp = |cat: &str| soi.competence(cat);
    let (mut cands, jetons) = candidats_modules(v, e, question, 1, threads);
    conscience::evaluer(&mut cands, &ctx, &soi.meta, comp);
    let mut cands = conscience::fusionner(cands);
    let mut d = conscience::competition(&cands, beta, theta);
    let mut cycles = 1;
    let mut reformulee = None;
    while !d.ignition && cycles < v.reflexion {
        cycles += 1;
        if cycles == 2 {
            // Parole intérieure : je me reformule la question.
            if let Some(q2) = conscience::reformuler(question) {
                let (extra, _) = candidats_modules(v, e, &q2, 2, threads);
                cands.extend(extra);
                reformulee = Some(q2);
            }
        } else {
            // Rappel par mots-clés : je cherche ce que je sais sur le sujet.
            cands.extend(candidats_mots_cles(
                v,
                reformulee.as_deref().unwrap_or(question),
                cycles,
                3,
            ));
        }
        // Vérification par le cortex des 4 pistes les plus prometteuses non encore vérifiées.
        conscience::evaluer(&mut cands, &ctx, &soi.meta, comp);
        cands.sort_by(|a, b| b.fiabilite.partial_cmp(&a.fiabilite).unwrap());
        for c in cands.iter_mut().filter(|c| c.verif.is_none()).take(4) {
            c.verif = Some(verifier(v, e, c));
        }
        conscience::evaluer(&mut cands, &ctx, &soi.meta, comp);
        cands = conscience::fusionner(cands);
        d = conscience::competition(&cands, beta, theta);
    }
    let meilleur = d.gagnant.map(|g| cands[g].clone());
    let mut rappele = None;
    let (texte, source, confiance, souvenir, analogie) = match &meilleur {
        // Souvenir seulement « ressemblant » (ni presque identique, ni reformulation validée) :
        // il a gagné la compétition, mais il est proposé comme une hypothèse, pas affirmé.
        // Rappel par le SENS : c'est de la familiarité (même sujet, autre question possible) ;
        // il n'est affirmé que si un autre module dit la même chose.
        Some(c)
            if d.ignition
                && c.module == 1
                && ((c.brut < SEUIL_RAPPEL && !c.paraphrase)
                    || (c.semantique && c.traits[5] == 0.0)) =>
        {
            (
                c.texte.clone(),
                Source::Supposition,
                c.fiabilite,
                None,
                c.souvenir.clone(),
            )
        }
        Some(c) if d.ignition => {
            let source = [
                Source::Cortex,
                Source::Hippocampe,
                Source::Lecture,
                Source::Supposition,
                Source::Raisonnement,
            ][c.module];
            if c.module == 1 {
                rappele = c.episode;
            }
            (
                c.texte.clone(),
                source,
                c.fiabilite,
                c.souvenir.clone(),
                c.analogie.clone(),
            )
        }
        // Pas d'ignition : une supposition peut encore être proposée… comme supposition.
        Some(c) if c.module == 3 && c.fiabilite >= 0.6 * theta => (
            c.texte.clone(),
            Source::Supposition,
            c.fiabilite,
            None,
            c.analogie.clone(),
        ),
        Some(c) => (
            c.texte.clone(),
            Source::Incertain,
            c.fiabilite,
            if c.module == 1 {
                c.souvenir.clone()
            } else {
                None
            },
            None,
        ),
        None => (String::new(), Source::Incertain, 0.0, None, None),
    };
    let rep = Reponse {
        texte,
        source,
        confiance,
        souvenir,
        inconnus,
        analogie,
        plus_proche,
        duree_ms: debut.elapsed().as_secs_f32() * 1000.0,
        impulsions: e.nb_pointes - p0,
        pas: e.nb_pas - s0,
        jetons,
        cycles,
        ignition: d.ignition,
    };
    let trace = Trace {
        question: question.to_string(),
        reformulee,
        candidats: cands,
        gagnant: d.gagnant,
        ignition: d.ignition,
        cycles,
        poids: d.poids,
    };
    (rep, rappele, trace)
}

/// Bilan d'un sommeil intelligent.
#[derive(Default, Debug)]
pub struct BilanSommeil {
    /// souvenirs à ranger (appris depuis le dernier sommeil)
    pub appris: usize,
    /// parmi eux, rangés dans le cortex au réveil
    pub retenus: usize,
    /// voisins surveillés (risque d'interférence)
    pub voisins: usize,
    /// voisins qui ont perdu leur consolidation (oubli)
    pub voisins_perdus: usize,
    pub cycles: usize,
    /// jetons rejoués, et ce qu'aurait rejoué un sommeil complet (8 époques sur tout)
    pub jetons: u64,
    pub jetons_complet: u64,
    pub duree: f32,
}

/// Une question d'auto-évaluation construite à partir d'un souvenir.
struct Sonde {
    question: String,
    episode: usize,
    /// true : la bonne réponse est celle du souvenir ; false : « faux voisin »,
    /// la réponse du souvenir y serait FAUSSE.
    vraie: bool,
}

/// Découpe `elements` en `threads` paquets traités en parallèle.
/// « 42 s », « 7 min », « 2 h 05 ».
fn duree(s: f32) -> String {
    if s < 90.0 {
        format!("{s:.0} s")
    } else if s < 3600.0 {
        format!("{:.0} min", s / 60.0)
    } else {
        format!(
            "{} h {:02}",
            (s / 3600.0) as u32,
            ((s % 3600.0) / 60.0) as u32
        )
    }
}

fn en_parallele<T: Sync, R: Send>(
    elements: &[T],
    threads: usize,
    f: impl Fn(&[T]) -> R + Sync,
) -> Vec<R> {
    if elements.is_empty() {
        return Vec::new();
    }
    let par = elements.len().div_ceil(threads.max(1));
    let f = &f;
    thread::scope(|s| {
        let h: Vec<_> = elements
            .chunks(par)
            .map(|ch| s.spawn(move || f(ch)))
            .collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

impl Cerveau {
    pub fn nouveau(p: Params) -> Self {
        let mut c = Cerveau {
            p,
            tissu: Tissu::nouveau(p),
            cortex: Cortex::nouveau(p.dim()),
            hippocampe: Hippocampe::default(),
            mots: Vec::new(),
            index: HashMap::new(),
            connus: HashSet::new(),
            rng: Rng::nouveau(p.graine ^ 0xC0FFEE),
            nouveaux: 0,
            etat: Etat::nouveau(p.n),
            caches: Vec::new(),
            activite: 0.0,
            alerte_ram: false,
            synonymes: HashMap::new(),
            freq: HashMap::new(),
            lecture: Lecture::default(),
            recents: Vec::new(),
            pression: 0.0,
            soi: ModeleDeSoi::default(),
            discours: Discours::default(),
            memsem: MemoireSemantique::default(),
            graphe: Graphe::default(),
            syn_sens: HashMap::new(),
            courbe: Vec::new(),
            pertes: Vec::new(),
        };
        c.id("<rep>");
        c.id("<fin>");
        c
    }

    pub fn id(&mut self, mot: &str) -> u32 {
        if let Some(&i) = self.index.get(mot) {
            return i;
        }
        let i = self.mots.len() as u32;
        self.mots.push(mot.to_string());
        self.index.insert(mot.to_string(), i);
        let avant = self.cortex.blocs.len();
        self.cortex.ajuster_vocab(self.mots.len());
        if self.cortex.blocs.len() > avant && !self.alerte_ram {
            let go = self.octets_estimes() as f32 / 1e9;
            if go > self.p.ram_max_go {
                self.alerte_ram = true;
                println!(
                    "   ⚠️ mémoire estimée {:.1} Go > budget {:.1} Go ({} mots). Augmentez --ram ou réduisez --lecture.",
                    go,
                    self.p.ram_max_go,
                    self.mots.len()
                );
            }
        }
        i
    }

    fn ids(&mut self, texte: &str) -> Vec<u32> {
        decouper(texte).iter().map(|m| self.id(m)).collect()
    }

    pub fn texte(&self, ids: &[u32]) -> String {
        texte_de(&self.mots, ids)
    }

    /// Maturation parallèle : à chaque tour, des phrases sont simulées sur
    /// tous les cœurs, puis chaque neurone ajuste son seuil vers le taux
    /// d'activité cible (plasticité homéostatique).
    pub fn maturer(&mut self, phrases: &[String], tours: usize, verbeux: bool) {
        if phrases.is_empty() {
            return;
        }
        let (n, threads) = (self.p.n, self.p.threads);
        for tour in 0..tours {
            let ech: Vec<&String> = (0..threads * 4)
                .map(|_| &phrases[self.rng.entier(phrases.len())])
                .collect();
            let tissu = &self.tissu;
            let res = en_parallele(&ech, threads, |paquet| {
                let mut e = Etat::nouveau(n);
                let mut total = vec![0.0f32; n];
                for ph in paquet {
                    e.reinitialiser();
                    for m in decouper(ph) {
                        tissu.presenter_mot(&mut e, &m);
                    }
                    total.iter_mut().zip(&e.compteur).for_each(|(t, c)| *t += c);
                }
                (total, e.nb_pas)
            });
            let pas: u64 = res.iter().map(|r| r.1).sum::<u64>().max(1);
            let mut moyenne = 0.0;
            for i in 0..n {
                let taux = res.iter().map(|r| r.0[i]).sum::<f32>() / pas as f32;
                moyenne += taux;
                let s = &mut self.tissu.seuil_base[i];
                let cible = self.p.activite;
                *s = (*s + 2.0 * (taux - cible) * (0.04 / cible)).clamp(0.2, 4.0);
            }
            self.activite = moyenne / n as f32;
            if verbeux && (tour % 10 == 0 || tour + 1 == tours) {
                println!(
                    "   🌱 maturation {}/{} : activité {:.1} % (cible {:.1} %)",
                    tour + 1,
                    tours,
                    self.activite * 100.0,
                    self.p.activite * 100.0
                );
            }
        }
    }

    /// Efface toute la mémoire (souvenirs, cortex, vocabulaire, lectures,
    /// lexique). Le tissu garde sa maturation (seuils homéostatiques).
    pub fn effacer_memoire(&mut self) {
        let mut neuf = Cerveau::nouveau(self.p);
        neuf.tissu.seuil_base = std::mem::take(&mut self.tissu.seuil_base);
        neuf.activite = self.activite;
        *self = neuf;
    }

    /// Invente une question : une question connue dont un mot rare est
    /// remplacé par un mot rare d'une autre question (nouvelle combinaison).
    /// Renvoie (question, vrai si elle a été modifiée).
    pub fn question_aleatoire(&mut self) -> Option<(String, bool)> {
        let n = self.hippocampe.episodes.len();
        if n == 0 {
            return None;
        }
        let q = self.hippocampe.episodes[self.rng.entier(n)]
            .question
            .clone();
        if self.rng.entier(2) == 0 {
            return Some((q, false));
        }
        let rares = |c: &Cerveau, t: &str| -> Vec<String> {
            decouper(t)
                .into_iter()
                .filter(|m| {
                    percevoir_phrase(m)
                        .first()
                        .is_some_and(|p| c.freq.get(p).copied().unwrap_or(0) <= 3 && p.len() > 3)
                })
                .collect()
        };
        let cibles = rares(self, &q);
        let autre = self.hippocampe.episodes[self.rng.entier(n)]
            .question
            .clone();
        let sources = rares(self, &autre);
        if cibles.is_empty() || sources.is_empty() {
            return Some((q, false));
        }
        let (a, b) = (
            &cibles[self.rng.entier(cibles.len())],
            &sources[self.rng.entier(sources.len())],
        );
        Some((q.replacen(a.as_str(), b, 1), a != b))
    }

    /// Génération libre : le cortex produit une phrase mot à mot à partir
    /// d'une amorce, en TIRANT chaque mot au hasard selon ses probabilités
    /// (température : 0 = toujours le plus probable, 1 = plus créatif).
    pub fn generer_libre(&mut self, amorce: &str, temperature: f32) -> String {
        lire_question(&self.tissu, &mut self.etat, amorce);
        let mut sortie: Vec<u32> = Vec::new();
        let mut x = Vec::new();
        for _ in 0..LONGUEUR_MAX {
            self.tissu.caracteristiques(&mut self.etat, &mut x);
            let p = self.cortex.probabilites(&x, &[REP], self.p.threads);
            let t = temperature.max(0.01);
            let poids: Vec<f32> = p.iter().map(|&q| q.powf(1.0 / t)).collect();
            let total: f32 = poids.iter().sum();
            let mut tirage = self.rng.uniforme() * total;
            let mut choisi = 0;
            for (k, &w) in poids.iter().enumerate() {
                tirage -= w;
                if tirage <= 0.0 {
                    choisi = k;
                    break;
                }
            }
            if choisi as u32 == FIN {
                break;
            }
            sortie.push(choisi as u32);
            self.tissu.presenter_mot(&mut self.etat, &self.mots[choisi]);
        }
        self.texte(&sortie)
    }

    /// Retrouve la catégorie des souvenirs d'un ancien cerveau à partir des fiches.
    pub fn restaurer_categories(&mut self, fiches: &[crate::donnees::Fiche]) -> usize {
        let cats: HashMap<String, &str> = fiches
            .iter()
            .map(|f| {
                (
                    percevoir_phrase(&f.question).join(" "),
                    f.categorie.as_str(),
                )
            })
            .collect();
        let mut n = 0;
        for e in self
            .hippocampe
            .episodes
            .iter_mut()
            .filter(|e| e.categorie == "appris")
        {
            if let Some(c) = cats.get(&percevoir_phrase(&e.question).join(" ")) {
                e.categorie = c.to_string();
                n += 1;
            }
        }
        n
    }

    /// Enregistre avec sa catégorie.
    pub fn memoriser_cat(
        &mut self,
        question: &str,
        reponse: &str,
        categorie: &str,
    ) -> (usize, bool) {
        let r = self.memoriser(question, reponse);
        self.hippocampe.episodes[r.0].categorie = categorie.to_string();
        r
    }

    /// Enregistre dans l'hippocampe (un seul essai).
    pub fn memoriser(&mut self, question: &str, reponse: &str) -> (usize, bool) {
        let ids = self.ids(reponse);
        for m in percevoir_phrase(question)
            .into_iter()
            .chain(percevoir_phrase(reponse))
        {
            self.connus.insert(m);
        }
        let (k, nouveau, change) = self.hippocampe.memoriser(question, ids);
        if change {
            let mut vus = percevoir_phrase(reponse);
            vus.sort();
            vus.dedup();
            for m in vus {
                *self.freq.entry(m).or_default() += 1;
            }
        }
        self.caches
            .resize_with(self.hippocampe.episodes.len(), || None);
        if change {
            self.caches[k] = None;
        }
        (k, nouveau)
    }

    /// Calcule en parallèle les états manquants du cache.
    fn assurer_caches(&mut self) {
        self.caches
            .resize_with(self.hippocampe.episodes.len(), || None);
        let manquants: Vec<usize> = (0..self.caches.len())
            .filter(|&k| self.caches[k].is_none())
            .collect();
        if manquants.is_empty() {
            return;
        }
        let (tissu, mots, eps, n) = (&self.tissu, &self.mots, &self.hippocampe.episodes, self.p.n);
        // Barre de progression (utile quand il y a des dizaines de milliers de souvenirs)
        let total = manquants.len();
        let faits = std::sync::atomic::AtomicUsize::new(0);
        let t0 = std::time::Instant::now();
        let dernier = std::sync::Mutex::new(t0);
        let res = en_parallele(&manquants, self.p.threads, |paquet| {
            let mut e = Etat::nouveau(n);
            paquet
                .iter()
                .map(|&k| {
                    let s = sequence(tissu, &mut e, mots, &eps[k].question, &eps[k].reponse);
                    let f = faits.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    if total >= 500 {
                        if let Ok(mut d) = dernier.try_lock() {
                            if d.elapsed().as_secs_f32() >= 5.0 || f == total {
                                *d = std::time::Instant::now();
                                let ecoule = t0.elapsed().as_secs_f32();
                                let reste = ecoule / f as f32 * (total - f) as f32;
                                print!(
                                    "\r   🧩 états du tissu : {f}/{total} souvenirs ({:.0} %) · reste ≈ {}   ",
                                    100.0 * f as f32 / total as f32,
                                    duree(reste)
                                );
                                let _ = std::io::Write::flush(&mut std::io::stdout());
                            }
                        }
                    }
                    (k, s)
                })
                .collect::<Vec<_>>()
        });
        if total >= 500 {
            println!();
        }
        for (k, s) in res.into_iter().flatten() {
            self.caches[k] = Some(s);
        }
    }

    /// Entraîne le cortex sur une liste de (souvenir, position).
    fn entrainer_jetons(&mut self, jetons: &[(usize, usize)], taux: f32) -> f32 {
        let (caches, eps) = (&self.caches, &self.hippocampe.episodes);
        let mut perte = 0.0;
        let mut tampons: Vec<Code> = vec![Vec::new(); TAILLE_LOT];
        for lot in jetons.chunks(TAILLE_LOT) {
            for (t, &(k, pos)) in tampons.iter_mut().zip(lot) {
                caches[k].as_ref().expect("cache").code(pos, t);
            }
            let l: Vec<(&[(u32, f32)], u32)> = lot
                .iter()
                .zip(&tampons)
                .map(|(&(k, pos), x)| (&x[..], eps[k].reponse.get(pos).copied().unwrap_or(FIN)))
                .collect();
            perte += self.cortex.entrainer_lot(&l, taux, self.p.threads) * lot.len() as f32;
        }
        perte / jetons.len().max(1) as f32
    }

    fn jetons_de(&self, k: usize) -> impl Iterator<Item = (usize, usize)> {
        (0..=self.hippocampe.episodes[k].reponse.len()).map(move |pos| (k, pos))
    }

    /// Apprentissage immédiat : hippocampe + petite trace corticale,
    /// entrelacée avec d'anciens souvenirs pour ne rien écraser.
    pub fn apprendre(&mut self, question: &str, reponse: &str) -> bool {
        let mots_q = percevoir_phrase(question);
        let nouveaute = mots_q.iter().filter(|m| !self.connus.contains(*m)).count() as f32
            / mots_q.len().max(1) as f32;
        let (k, nouveau) = self.memoriser(question, reponse);
        if nouveau && self.memsem.n + 1 == self.hippocampe.episodes.len() {
            self.memsem.ajouter(question);
        }
        self.assurer_caches();
        let n = self.hippocampe.episodes.len();
        // Attention : plus c'est nouveau et surprenant, plus la trace corticale est forte.
        let boucles = if self.p.conscience {
            let surprise = self.saillance(k);
            let g = conscience::sigmoide(3.0 * (nouveaute + surprise) - 3.0);
            3 + (3.0 * g).round() as usize
        } else {
            4
        };
        for _ in 0..boucles {
            let mut jetons: Vec<(usize, usize)> = self.jetons_de(k).collect();
            for _ in 0..16 {
                let j = self.rng.entier(n);
                jetons.extend(self.jetons_de(j));
            }
            self.rng.melanger(&mut jetons);
            self.entrainer_jetons(&jetons, TAUX_RAPIDE);
        }
        self.nouveaux += 1;
        self.recents.push(k);
        // Pression de sommeil : un fait nouveau et surprenant fatigue davantage.
        self.pression += if nouveau { 1.0 + self.saillance(k) } else { 0.5 };
        nouveau
    }

    /// Sieste rapide : rejoue les souvenirs récents, entrelacés avec un
    /// échantillon d'anciens (anti-oubli), et ne teste que ceux-là.
    /// Fatigue entre 0 et 1 (pression de sommeil rapportée au double du seuil).
    pub fn fatigue(&self) -> f32 {
        (self.pression / (2.0 * SEUIL_FATIGUE)).min(1.0)
    }

    /// Souvenirs appris depuis le dernier sommeil.
    pub fn nouveaux_souvenirs(&self) -> Vec<usize> {
        let mut v = self.recents.clone();
        v.sort();
        v.dedup();
        v
    }

    /// SOMMEIL INTELLIGENT (v5.1) : ne rejoue PAS tout. Seulement :
    ///   - les souvenirs appris depuis le dernier sommeil (×3 tant qu'ils ne sont pas rangés) ;
    ///   - leurs VOISINS (proches par les mots ou par le sens), les plus exposés aux interférences ;
    ///   - un petit échantillon d'anciens souvenirs (répétition entrelacée, contre l'oubli).
    /// Il vérifie ensuite que les nouveaux sont rangés ET que les voisins n'ont rien perdu ;
    /// si un voisin a souffert, il est rejoué davantage au cycle suivant.
    pub fn sommeil_intelligent(&mut self, verbeux: bool) -> BilanSommeil {
        let t0 = std::time::Instant::now();
        let nouveaux = self.nouveaux_souvenirs();
        let mut bilan = BilanSommeil { appris: nouveaux.len(), ..Default::default() };
        if nouveaux.is_empty() {
            self.pression = 0.0;
            return bilan;
        }
        // On en profite pour ranger aussi quelques anciens souvenirs encore mal consolidés (500 au plus).
        let mut cibles = nouveaux.clone();
        let deja: HashSet<usize> = nouveaux.iter().copied().collect();
        cibles.extend((0..self.hippocampe.episodes.len()).filter(|k| !deja.contains(k) && !self.hippocampe.episodes[*k].consolide).take(500));
        self.assurer_caches(); // seulement les nouveaux souvenirs : le reste est déjà en cache
        let n = self.hippocampe.episodes.len();
        let dans_cibles: HashSet<usize> = cibles.iter().copied().collect();
        // Voisins : rappel par les mots et par le sens
        let mut voisins: Vec<usize> = Vec::new();
        for &k in &cibles {
            let q = self.hippocampe.episodes[k].question.clone();
            for (j, _) in self.hippocampe.rappeler_k(&q, 3, false) {
                voisins.push(j);
            }
            if self.memsem.n == n {
                for (j, _) in self.memsem.rappeler(&q, 3) {
                    voisins.push(j);
                }
            }
        }
        voisins.sort();
        voisins.dedup();
        voisins.retain(|j| !dans_cibles.contains(j) && *j < n);
        voisins.truncate(3000);
        let voisins_avant: Vec<(usize, bool)> = voisins.iter().map(|&j| (j, self.hippocampe.episodes[j].consolide)).collect();
        let anciens: Vec<usize> = (0..150.min(n)).map(|_| self.rng.entier(n)).filter(|j| !dans_cibles.contains(j)).collect();
        let mut renforcer: HashSet<usize> = HashSet::new();
        let mut rejoues: u64 = 0;
        for cycle in 0..4 {
            let mut jetons = Vec::new();
            for &k in &cibles {
                let rep = if self.hippocampe.episodes[k].consolide { 1 } else { 3 };
                for _ in 0..rep {
                    jetons.extend(self.jetons_de(k));
                }
            }
            for &j in voisins.iter().chain(&anciens) {
                for _ in 0..(1 + renforcer.contains(&j) as usize) {
                    jetons.extend(self.jetons_de(j));
                }
            }
            let mut precedente = f32::MAX;
            for e in 0..6 {
                self.rng.melanger(&mut jetons);
                let perte = self.entrainer_jetons(&jetons, TAUX_SOMMEIL * (1.0 - 0.5 * e as f32 / 6.0));
                rejoues += jetons.len() as u64;
                if verbeux {
                    print!("\r   💤 je range mes souvenirs… cycle {} · époque {} · surprise {:.3}   ", cycle + 1, e + 1, perte);
                    let _ = std::io::Write::flush(&mut std::io::stdout());
                }
                if e >= 2 && precedente - perte < ARRET_EPOQUES * precedente {
                    break;
                }
                precedente = perte;
            }
            // Vérification exacte (par le cache) des nouveaux et des voisins
            let mut ok_cibles = 0;
            for &k in &cibles {
                let b = self.restitue(k);
                self.hippocampe.episodes[k].consolide = b;
                ok_cibles += b as usize;
            }
            let _ = ok_cibles;
            renforcer.clear();
            let mut perdus = 0;
            for &(j, avant) in &voisins_avant {
                let b = self.restitue(j);
                self.hippocampe.episodes[j].consolide = b;
                if avant && !b {
                    renforcer.insert(j);
                    perdus += 1;
                }
            }
            bilan.retenus = nouveaux.iter().filter(|&&k| self.hippocampe.episodes[k].consolide).count();
            bilan.voisins_perdus = perdus;
            bilan.cycles = cycle + 1;
            if bilan.retenus == nouveaux.len() && perdus == 0 {
                break;
            }
        }
        if verbeux {
            println!();
        }
        bilan.voisins = voisins.len();
        bilan.jetons = rejoues;
        bilan.jetons_complet = self.hippocampe.episodes.iter().map(|e| e.reponse.len() as u64 + 1).sum::<u64>() * 8;
        if self.p.conscience {
            self.introspecter((self.p.auto_eval / 3).max(50), false);
        }
        self.recents.clear();
        self.nouveaux = 0;
        self.pression = 0.0;
        bilan.duree = t0.elapsed().as_secs_f32();
        bilan
    }

    /// Sommeil : rejeu des souvenirs, priorisé vers ceux mal consolidés.
    pub fn dormir(&mut self, epoques: usize, cycles: usize, verbeux: bool) -> (usize, usize) {
        let t0 = std::time::Instant::now();
        self.assurer_caches();
        if verbeux {
            println!(
                "   🧩 états du tissu calculés ({:.1} s)",
                t0.elapsed().as_secs_f32()
            );
        }
        let n = self.hippocampe.episodes.len();
        let mut resultat = (0, n);
        let mut precedent = 0;
        self.courbe.clear();
        self.pertes.clear();
        let mut cumul: u64 = 0;
        for cycle in 0..cycles {
            // Nombre de rejeux par souvenir. v3 : 3 si non consolidé, 1 sinon.
            // v5 : après le 1er cycle, un souvenir DÉJÀ consolidé n'est rejoué qu'avec une
            // probabilité de 35 % (répétition entrelacée, contre l'oubli) au lieu de 100 % :
            // le sommeil se concentre sur ce qui reste à apprendre.
            let mut reps: Vec<usize> = Vec::with_capacity(n);
            for k in 0..n {
                let consolide = self.hippocampe.episodes[k].consolide;
                reps.push(if cycle == 0 {
                    1
                } else if !consolide {
                    3
                } else if self.rng.uniforme() < REJEU_CONSOLIDES {
                    1
                } else {
                    0
                });
            }
            if self.p.conscience && cycle > 0 {
                // v4 : MÊME budget total, réparti selon la saillance (surprise du
                // cortex) : l'attention se porte sur ce qui n'est pas encore su.
                let budget: usize = reps.iter().sum();
                let sal = self.saillances();
                let poids: Vec<f32> = sal.iter().map(|s| 0.15 + s).collect();
                let somme: f32 = poids.iter().sum();
                let mut reste = 0.0f32;
                for k in 0..n {
                    let x = budget as f32 * poids[k] / somme + reste;
                    reps[k] = x.floor() as usize;
                    reste = x - reps[k] as f32;
                }
            }
            let mut jetons = Vec::new();
            for k in 0..n {
                for _ in 0..reps[k] {
                    jetons.extend(self.jetons_de(k));
                }
            }
            cumul += (jetons.len() * epoques) as u64;
            let mut perte = 0.0;
            let t1 = std::time::Instant::now();
            let total_jetons = jetons.len() * epoques;
            let mut dernier = std::time::Instant::now();
            for e in 0..epoques {
                self.rng.melanger(&mut jetons);
                let taux = TAUX_SOMMEIL * (1.0 - 0.6 * e as f32 / epoques as f32);
                // Par tranches, pour afficher la progression (%) même sur de très gros cerveaux.
                let tranche = (jetons.len() / 200).max(TAILLE_LOT * 4);
                let (mut somme, mut vus) = (0.0f32, 0usize);
                for (i, morceau) in jetons.chunks(tranche).enumerate() {
                    somme += self.entrainer_jetons(morceau, taux) * morceau.len() as f32;
                    vus += morceau.len();
                    if verbeux && dernier.elapsed().as_secs_f32() >= 3.0 {
                        dernier = std::time::Instant::now();
                        let fait =
                            e * jetons.len() + (i * tranche + morceau.len()).min(jetons.len());
                        let ecoule = t1.elapsed().as_secs_f32();
                        print!(
                            "\r   💤 cycle {} · époque {}/{} · {:.0} % de l'époque · cycle {:.0} % · reste ≈ {}   ",
                            cycle + 1,
                            e + 1,
                            epoques,
                            100.0 * vus as f32 / jetons.len() as f32,
                            100.0 * fait as f32 / total_jetons as f32,
                            duree(ecoule / fait as f32 * (total_jetons - fait) as f32)
                        );
                        let _ = std::io::Write::flush(&mut std::io::stdout());
                    }
                }
                let precedente = perte;
                perte = somme / vus.max(1) as f32;
                self.pertes.push((cycle + 1, e + 1, perte));
                // v5 : arrêt anticipé quand la surprise ne baisse presque plus (< 3 % d'une époque à l'autre)
                if e >= 2 && precedente > 0.0 && (precedente - perte) < ARRET_EPOQUES * precedente {
                    if verbeux {
                        print!("\r   💤 cycle {} : la surprise ne baisse plus ({:.3} → {:.3}), arrêt après {}/{} époques{}", cycle + 1, precedente, perte, e + 1, epoques, " ".repeat(20));
                    }
                    break;
                }
            }
            if verbeux && t1.elapsed().as_secs_f32() >= 3.0 {
                println!();
            }
            let duree = t1.elapsed().as_secs_f32();
            // Auto-test : sur un gros cerveau, tester les 38 000 souvenirs simule le tissu
            // entier des heures durant ; un échantillon de 3 000 suffit pour savoir où on en est.
            // Auto-test EXACT et rapide : grâce au cache des états du tissu, on vérifie que le
            // cortex donne le bon mot à chaque position (avec une confiance suffisante). C'est
            // exactement la condition pour que la génération mot à mot restitue la réponse, sans
            // re-simuler le tissu : quelques minutes au lieu de plusieurs heures sur un gros cerveau.
            resultat = self.evaluer_par_cache(verbeux);
            if verbeux {
                println!(
                    "   💤 cycle {} : {} époques en {:.1} s, surprise {:.3}, consolidés {}/{}",
                    cycle + 1,
                    epoques,
                    duree,
                    perte,
                    resultat.0,
                    resultat.1
                );
            }
            self.courbe.push((cycle + 1, resultat.0, resultat.1, cumul));
            let progres = resultat.0 > precedent;
            precedent = resultat.0;
            if resultat.0 == resultat.1 || (cycle > 0 && !progres) {
                break;
            }
        }
        self.nouveaux = 0;
        self.recents.clear();
        self.pression = 0.0;
        if self.p.conscience {
            let t2 = std::time::Instant::now();
            let (justesse, surprise, contra) = self.introspecter(self.p.auto_eval, verbeux);
            if verbeux {
                println!(
                    "   🪞 auto-évaluation : justesse {:.0} %, surprise sur moi-même {:.2}, {} contradictions ({:.1} s)",
                    justesse * 100.0,
                    surprise,
                    contra,
                    t2.elapsed().as_secs_f32()
                );
            }
        }
        resultat
    }

    /// Le cortex restitue-t-il ce souvenir à l'identique ? (via le cache, sans simuler le tissu)
    fn restitue(&self, k: usize) -> bool {
        let (Some(Some(seq)), Some(ep)) = (self.caches.get(k), self.hippocampe.episodes.get(k))
        else {
            return false;
        };
        let mut x = Vec::new();
        for pos in 0..seq.len() {
            seq.code(pos, &mut x);
            let cible = ep.reponse.get(pos).copied().unwrap_or(FIN) as usize;
            let p = self.cortex.probabilites(&x, &[REP], 1);
            let (m, pm) =
                p.iter().enumerate().fold(
                    (0usize, -1.0f32),
                    |a, (i, &v)| if v > a.1 { (i, v) } else { a },
                );
            if m != cible || pm < SEUIL_CONFIANCE {
                return false;
            }
        }
        true
    }

    /// Auto-test de tous les souvenirs par le cache (en parallèle, avec progression).
    pub fn evaluer_par_cache(&mut self, verbeux: bool) -> (usize, usize) {
        let n = self.hippocampe.episodes.len();
        let idx: Vec<usize> = (0..n).collect();
        let faits = std::sync::atomic::AtomicUsize::new(0);
        let t0 = std::time::Instant::now();
        let dernier = std::sync::Mutex::new(t0);
        let res: Vec<(usize, bool)> = en_parallele(&idx, self.p.threads, |paquet| {
            paquet
                .iter()
                .map(|&k| {
                    let ok = self.restitue(k);
                    let f = faits.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    if verbeux {
                        if let Ok(mut d) = dernier.try_lock() {
                            if d.elapsed().as_secs_f32() >= 3.0 {
                                *d = std::time::Instant::now();
                                let e = t0.elapsed().as_secs_f32();
                                print!("\r   🧪 auto-test : {f}/{n} souvenirs ({:.0} %) · reste ≈ {}   ", 100.0 * f as f32 / n as f32, duree(e / f as f32 * (n - f) as f32));
                                let _ = std::io::Write::flush(&mut std::io::stdout());
                            }
                        }
                    }
                    (k, ok)
                })
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect();
        if verbeux && t0.elapsed().as_secs_f32() >= 3.0 {
            println!();
        }
        let mut ok = 0;
        for (k, b) in res {
            self.hippocampe.episodes[k].consolide = b;
            ok += b as usize;
        }
        (ok, n)
    }

    /// Saillance d'un souvenir : 1 − probabilité minimale que le cortex donne
    /// au bon mot (0 = parfaitement su, 1 = totalement surprenant).
    pub fn saillance(&self, k: usize) -> f32 {
        let (Some(Some(seq)), Some(ep)) = (self.caches.get(k), self.hippocampe.episodes.get(k))
        else {
            return 1.0;
        };
        let mut pmin: f32 = 1.0;
        let mut x = Vec::new();
        for pos in 0..seq.len() {
            seq.code(pos, &mut x);
            let cible = ep.reponse.get(pos).copied().unwrap_or(FIN);
            let p = self.cortex.probabilites(&x, &[REP], 1);
            pmin = pmin.min(p[cible as usize]);
        }
        1.0 - pmin
    }

    /// Saillance de tous les souvenirs (en parallèle).
    pub fn saillances(&self) -> Vec<f32> {
        let idx: Vec<usize> = (0..self.hippocampe.episodes.len()).collect();
        en_parallele(&idx, self.p.threads, |paquet| {
            paquet
                .iter()
                .map(|&k| self.saillance(k))
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect()
    }

    /// Auto-évaluation pendant le sommeil : Leffy se pose des questions sur
    /// ses propres souvenirs (exactes, abîmées, ou « faux voisins » dont la
    /// réponse serait fausse), observe ce que proposent ses modules, et apprend
    /// QUAND il peut se fier à chacun. Repère aussi ses contradictions.
    /// Renvoie (justesse, surprise moyenne, contradictions).
    pub fn introspecter(&mut self, n_max: usize, _verbeux: bool) -> (f32, f32, usize) {
        let n = self.hippocampe.episodes.len();
        if n < 10 {
            return (0.0, 0.0, 0);
        }
        let rare = |c: &Cerveau, m: &str| c.freq.get(m).copied().unwrap_or(0);
        let mut sondes = Vec::new();
        for _ in 0..n_max.min(n) {
            let k = self.rng.entier(n);
            let q = self.hippocampe.episodes[k].question.clone();
            sondes.push(Sonde {
                question: q.clone(),
                episode: k,
                vraie: true,
            });
            let jetons = decouper(&q);
            let utiles: Vec<usize> = (0..jetons.len())
                .filter(|&i| !percevoir_phrase(&jetons[i]).is_empty())
                .collect();
            // Une seule variante par souvenir (tirée au hasard) : abîmée, orale ou synonyme.
            let variante = self.rng.entier(3);
            if variante == 0 && utiles.len() >= 4 {
                // Question abîmée : un mot fréquent en moins.
                let i = *utiles
                    .iter()
                    .max_by_key(|&&i| {
                        percevoir_phrase(&jetons[i])
                            .first()
                            .map_or(0, |m| rare(self, m))
                    })
                    .unwrap();
                let abimee: Vec<&str> = jetons
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, m)| m.as_str())
                    .collect();
                sondes.push(Sonde {
                    question: recoller(&abimee),
                    episode: k,
                    vraie: true,
                });
            }
            // Question reformulée « à l'oral » (politesse + un mot fréquent en moins).
            if variante == 1 && utiles.len() >= 3 {
                let prefixes = ["dis-moi,", "au fait,", "tu sais", "question :", "Leffy,"];
                let pre = prefixes[self.rng.entier(prefixes.len())];
                sondes.push(Sonde {
                    question: format!("{pre} {}", q.trim()),
                    episode: k,
                    vraie: true,
                });
            }
            // Question dite avec un synonyme (« produit » pour « fabrique ») : la réponse ne change pas.
            if variante == 2 {
                if let Some(i) = utiles.iter().copied().find(|&i| {
                    percevoir_phrase(&jetons[i])
                        .first()
                        .is_some_and(|m| self.syn_sens.contains_key(m))
                }) {
                    let m = percevoir_phrase(&jetons[i])[0].clone();
                    let mut f: Vec<String> = jetons.clone();
                    f[i] = self.syn_sens[&m].clone();
                    let refs: Vec<&str> = f.iter().map(|s| s.as_str()).collect();
                    sondes.push(Sonde {
                        question: recoller(&refs),
                        episode: k,
                        vraie: true,
                    });
                }
            }
            // Faux voisin (une fois sur deux) : le mot le plus rare remplacé par le mot rare d'un autre souvenir.
            if self.rng.uniforme() >= 0.5 {
                continue;
            }
            if let Some(&i) = utiles.iter().min_by_key(|&&i| {
                percevoir_phrase(&jetons[i])
                    .first()
                    .map_or(u32::MAX, |m| rare(self, m))
            }) {
                let j = self.rng.entier(n);
                let qj = decouper(&self.hippocampe.episodes[j].question);
                let rj = qj
                    .iter()
                    .filter(|m| !percevoir_phrase(m).is_empty())
                    .min_by_key(|m| {
                        percevoir_phrase(m)
                            .first()
                            .map_or(u32::MAX, |x| rare(self, x))
                    });
                if let Some(rj) = rj {
                    if percevoir_phrase(rj) != percevoir_phrase(&jetons[i])
                        && self.hippocampe.episodes[j].reponse
                            != self.hippocampe.episodes[k].reponse
                    {
                        let mut f: Vec<&str> = jetons.iter().map(|m| m.as_str()).collect();
                        f[i] = rj.as_str();
                        sondes.push(Sonde {
                            question: recoller(&f),
                            episode: k,
                            vraie: false,
                        });
                    }
                }
            }
        }
        // Observation (lecture seule, en parallèle) : ce que proposent les modules.
        let v = Vue {
            t: &self.tissu,
            c: &self.cortex,
            mots: &self.mots,
            index: &self.index,
            h: &self.hippocampe,
            connus: &self.connus,
            freq: &self.freq,
            lecture: &self.lecture,
            prudence: self.p.prudence,
            soi: Some(&self.soi),
            fatigue: 0.0,
            reflexion: 1,
            sem: (self.p.semantique && self.memsem.n == self.hippocampe.episodes.len())
                .then_some(&self.memsem),
            graphe: self.p.semantique.then_some(&self.graphe),
        };
        let (vr, nn, soi) = (&v, self.p.n, &self.soi);
        let obs = en_parallele(&sondes, self.p.threads, |paquet| {
            let mut e = Etat::nouveau(nn);
            let mut sortie = Vec::new();
            for sd in paquet {
                let (ctx, _, _) = contexte(vr, &sd.question);
                let (mut cands, _) = candidats_modules(vr, &mut e, &sd.question, 1, 1);
                cands.extend(candidats_mots_cles(vr, &sd.question, 3, 2));
                let bonne = conscience::cle(&texte_de(vr.mots, &vr.h.episodes[sd.episode].reponse));
                // Deux vues de chaque candidat : premier jet (sans vérification) et après vérification.
                conscience::evaluer(&mut cands, &ctx, &soi.meta, |c| soi.competence(c));
                let premier: Vec<Candidat> = cands.clone();
                cands.sort_by(|a, b| b.fiabilite.partial_cmp(&a.fiabilite).unwrap());
                cands.truncate(3);
                for c in cands.iter_mut() {
                    c.verif = Some(verifier(vr, &mut e, c));
                }
                conscience::evaluer(&mut cands, &ctx, &soi.meta, |c| soi.competence(c));
                let mut ex = Vec::new();
                let cle_sonde = conscience::cle(&sd.question);
                for c in premier.iter().chain(cands.iter()) {
                    let juste = conscience::cle(&c.texte) == bonne;
                    if sd.vraie {
                        ex.push((c.module, c.traits, juste as u8 as f32));
                    } else if c.module != 3 {
                        // Faux voisin : cette question n'existe pas dans ma mémoire, donc toute
                        // réponse affirmée est fausse — sauf si je connais EXACTEMENT cette question.
                        let connue = c
                            .souvenir
                            .as_deref()
                            .is_some_and(|q| conscience::cle(q) == cle_sonde);
                        ex.push((c.module, c.traits, connue as u8 as f32));
                    }
                }
                let gagnant = cands
                    .iter()
                    .max_by(|a, b| a.fiabilite.partial_cmp(&b.fiabilite).unwrap());
                let ok = gagnant.is_some_and(|g| conscience::cle(&g.texte) == bonne);
                sortie.push((sd.vraie, sd.episode, ok, ex));
            }
            sortie
        })
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        // Apprentissage de la métacognition.
        let mut exemples: Vec<(usize, conscience::Traits, f32)> =
            obs.iter().flat_map(|o| o.3.iter().cloned()).collect();
        let mut surprise = 0.0;
        for passe in 0..4 {
            self.rng.melanger(&mut exemples);
            let taux = 0.08 / (1.0 + passe as f32);
            surprise = 0.0;
            for (m, x, y) in &exemples {
                surprise += self.soi.meta.apprendre(*m, x, *y, taux);
            }
        }
        surprise /= exemples.len().max(1) as f32;
        let (mut justes, mut total) = (0usize, 0usize);
        for (vraie, k, ok, _) in &obs {
            if *vraie {
                let cat = self.hippocampe.episodes[*k].categorie.clone();
                self.soi.noter(&cat, *ok);
                justes += *ok as usize;
                total += 1;
            }
        }
        let justesse = justes as f32 / total.max(1) as f32;
        self.soi.justesse = justesse;
        self.soi.surprise = surprise;
        self.soi.n_quiz += sondes.len() as u64;
        // Réflexion sur soi : contradictions entre souvenirs presque identiques.
        let mut contra = Vec::new();
        for i in 0..400.min(n) {
            let k = (i * 7919) % n;
            let ek = &self.hippocampe.episodes[k];
            for (j, sim) in self.hippocampe.rappeler_k(&ek.question, 3, false) {
                let ej = &self.hippocampe.episodes[j];
                if j != k
                    && sim >= 0.97
                    && ej.reponse != ek.reponse
                    && conscience::cle(&self.texte(&ej.reponse))
                        != conscience::cle(&self.texte(&ek.reponse))
                {
                    contra.push((
                        ek.question.clone(),
                        self.texte(&ek.reponse),
                        self.texte(&ej.reponse),
                    ));
                }
            }
        }
        contra.truncate(50);
        let nc = contra.len();
        self.soi.contradictions = contra;
        (justesse, surprise, nc)
    }

    /// Le cerveau se teste lui-même sur tous ses souvenirs (en parallèle).
    /// Souvenirs que le cortex ne restitue pas encore.
    pub fn non_consolides(&self) -> Vec<String> {
        self.hippocampe
            .episodes
            .iter()
            .filter(|e| !e.consolide)
            .map(|e| format!("{} = {}", e.question, self.texte(&e.reponse)))
            .collect()
    }

    pub fn evaluer(&mut self) -> (usize, usize) {
        let indices: Vec<usize> = (0..self.hippocampe.episodes.len()).collect();
        self.evaluer_indices(&indices)
    }

    pub fn evaluer_indices(&mut self, indices: &[usize]) -> (usize, usize) {
        self.evaluer_indices_verbeux(indices, false)
    }

    /// Teste une partie des souvenirs (en parallèle), avec progression si demandé.
    pub fn evaluer_indices_verbeux(&mut self, indices: &[usize], verbeux: bool) -> (usize, usize) {
        let mut indices = indices.to_vec();
        indices.sort();
        indices.dedup();
        let n = indices.len();
        let (tissu, cortex, mots, eps, nn) = (
            &self.tissu,
            &self.cortex,
            &self.mots,
            &self.hippocampe.episodes,
            self.p.n,
        );
        let faits = std::sync::atomic::AtomicUsize::new(0);
        let t0 = std::time::Instant::now();
        let dernier = std::sync::Mutex::new(t0);
        let res = en_parallele(&indices, self.p.threads, |paquet: &[usize]| {
            let mut e = Etat::nouveau(nn);
            let v: Vec<(usize, bool)> = paquet
                .iter()
                .map(|&k| {
                    let (ids, conf) = generer(tissu, cortex, mots, &mut e, &eps[k].question, 1);
                    let f = faits.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
                    if verbeux {
                        if let Ok(mut d) = dernier.try_lock() {
                            if d.elapsed().as_secs_f32() >= 3.0 {
                                *d = std::time::Instant::now();
                                let ecoule = t0.elapsed().as_secs_f32();
                                print!(
                                    "\r   🧪 auto-test : {f}/{n} souvenirs ({:.0} %) · reste ≈ {}   ",
                                    100.0 * f as f32 / n as f32,
                                    duree(ecoule / f as f32 * (n - f) as f32)
                                );
                                let _ = std::io::Write::flush(&mut std::io::stdout());
                            }
                        }
                    }
                    (k, ids == eps[k].reponse && conf >= SEUIL_CONFIANCE)
                })
                .collect();
            (v, e.nb_pointes, e.nb_pas)
        });
        let mut ok = 0;
        let (mut pts, mut pas) = (0u64, 0u64);
        for (v, a, b) in res {
            pts += a;
            pas += b;
            for (k, bon) in v {
                self.hippocampe.episodes[k].consolide = bon;
                ok += bon as usize;
            }
        }
        if pas > 0 {
            self.activite = pts as f32 / (pas as f32 * nn as f32);
        }
        if verbeux && t0.elapsed().as_secs_f32() >= 3.0 {
            println!();
        }
        (ok, n)
    }

    /// Remplace les mots expliqués par /sens.
    pub fn traduire(&self, question: &str) -> String {
        if self.synonymes.is_empty() {
            return question.to_string();
        }
        crate::tokeniseur::decouper(question)
            .iter()
            .map(|m| {
                percevoir_phrase(m)
                    .first()
                    .and_then(|p| self.synonymes.get(p))
                    .cloned()
                    .unwrap_or_else(|| m.clone())
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Apprend qu'un mot veut dire la même chose qu'une expression connue.
    pub fn apprendre_sens(&mut self, mot: &str, sens: &str) -> Result<(), String> {
        let m = percevoir_phrase(mot);
        if m.len() != 1 {
            return Err("un seul mot à gauche du =".into());
        }
        let inconnus: Vec<String> = percevoir_phrase(sens)
            .into_iter()
            .filter(|x| !self.connus.contains(x))
            .collect();
        if !inconnus.is_empty() {
            return Err(format!(
                "je ne connais pas non plus « {} »",
                inconnus.join(", ")
            ));
        }
        self.synonymes.insert(m[0].clone(), sens.trim().to_string());
        self.connus.insert(m[0].clone());
        Ok(())
    }

    pub fn repondre(&mut self, question: &str) -> Reponse {
        let question = &self.traduire(question);
        let v = Vue {
            t: &self.tissu,
            c: &self.cortex,
            mots: &self.mots,
            index: &self.index,
            h: &self.hippocampe,
            connus: &self.connus,
            freq: &self.freq,
            lecture: &self.lecture,
            prudence: self.p.prudence,
            soi: if self.p.conscience {
                Some(&self.soi)
            } else {
                None
            },
            fatigue: self.fatigue(),
            reflexion: self.p.reflexion.max(1),
            sem: (self.p.semantique && self.memsem.n == self.hippocampe.episodes.len())
                .then_some(&self.memsem),
            graphe: self.p.semantique.then_some(&self.graphe),
        };
        let (rep, rappele, trace) = if v.soi.is_some() {
            let (r, k, t) = repondre_conscient(&v, &mut self.etat, question, self.p.threads);
            (r, k, Some(t))
        } else {
            let (r, k) = repondre_pur(&v, &mut self.etat, question, self.p.threads);
            (r, k, None)
        };
        if let Some(k) = rappele {
            // Diffusion globale : le souvenir qui a gagné est renforcé.
            self.hippocampe.episodes[k].force += 0.5;
        }
        if let Some(t) = trace {
            self.soi.ignitions.0 += t.ignition as u64;
            self.soi.ignitions.1 += 1;
            self.soi.derniere = Some(t);
        }
        rep
    }

    /// Construit la sémantique (v5) : vecteurs de sens sur les souvenirs et les textes lus,
    /// index sémantique des questions, graphe de faits. Quelques secondes, à chaque démarrage.
    pub fn preparer_semantique(&mut self, dossier: &str) {
        if self.memsem.n > 0
            && self.memsem.n == self.hippocampe.episodes.len()
            && self.graphe.taille() > 0
        {
            return; // déjà prête (naissance dans la même session)
        }
        let t = std::time::Instant::now();
        let mut phrases: Vec<Vec<String>> = Vec::new();
        for e in &self.hippocampe.episodes {
            phrases.push(percevoir_phrase(&e.question));
            phrases.push(percevoir_phrase(&self.texte(&e.reponse)));
        }
        for p in &self.lecture.passages {
            phrases.push(percevoir_phrase(&p.texte));
        }
        let syn = crate::semantique::charger_synonymes(&format!("{dossier}/synonymes.tsv"));
        self.syn_sens = syn
            .iter()
            .flat_map(|(a, b)| [(a.clone(), b.clone()), (b.clone(), a.clone())])
            .collect();
        self.memsem.sens = crate::semantique::Sens::construire(&phrases, &syn);
        let qs: Vec<String> = self
            .hippocampe
            .episodes
            .iter()
            .map(|e| e.question.clone())
            .collect();
        self.memsem.indexer(&qs);
        self.graphe = Graphe::charger(&format!("{dossier}/graphe.tsv"));
        println!(
            "   🧭 sémantique : {} mots avec un vecteur de sens, {} faits dans le graphe, {:.0} Mo ({:.1} s)",
            self.memsem.sens.taille(),
            self.graphe.taille(),
            self.memsem.octets() as f32 / 1e6,
            t.elapsed().as_secs_f32()
        );
    }

    /// Retour de l'utilisateur sur la dernière réponse : la métacognition apprend.
    pub fn retour(&mut self, juste: bool) {
        if self.p.conscience {
            self.soi.retour(juste);
        }
    }

    /// Répond à beaucoup de questions en parallèle (banc d'essai).
    pub fn repondre_lot(&self, questions: &[String]) -> Vec<Reponse> {
        let v = Vue {
            t: &self.tissu,
            c: &self.cortex,
            mots: &self.mots,
            index: &self.index,
            h: &self.hippocampe,
            connus: &self.connus,
            freq: &self.freq,
            lecture: &self.lecture,
            prudence: self.p.prudence,
            soi: if self.p.conscience {
                Some(&self.soi)
            } else {
                None
            },
            fatigue: self.fatigue(),
            reflexion: self.p.reflexion.max(1),
            sem: (self.p.semantique && self.memsem.n == self.hippocampe.episodes.len())
                .then_some(&self.memsem),
            graphe: self.p.semantique.then_some(&self.graphe),
        };
        let (v, n) = (&v, self.p.n);
        en_parallele(questions, self.p.threads, |paquet| {
            let mut e = Etat::nouveau(n);
            paquet
                .iter()
                .map(|q| {
                    if v.soi.is_some() {
                        repondre_conscient(v, &mut e, q, 1).0
                    } else {
                        repondre_pur(v, &mut e, q, 1).0
                    }
                })
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect()
    }

    /// Mémoire estimée (octets) : tissu + cortex + cache + divers.
    pub fn octets_estimes(&self) -> usize {
        self.p.octets_tissu()
            + self.cortex.octets()
            + self.octets_caches()
            + self.p.n * 40
            + self.hippocampe.episodes.len() * 256
    }

    /// Nombre de mots qu'on peut encore ajouter avant le budget RAM.
    pub fn marge_vocabulaire(&self) -> isize {
        let libre = self.p.ram_max_go as f64 * 1e9 - self.octets_estimes() as f64;
        let reste_bloc = (self.cortex.blocs.len() * B) as isize - self.mots.len() as isize;
        reste_bloc + (libre / self.p.octets_par_bloc() as f64 * B as f64).floor() as isize
    }

    pub fn octets_caches(&self) -> usize {
        self.caches.iter().flatten().map(|s| s.octets()).sum()
    }

    // ---------- Sauvegarde (poids du cortex en bfloat16, lignes non nulles) ----------

    pub fn sauver(&self, chemin: &str) -> io::Result<()> {
        let tmp = format!("{chemin}.tmp");
        {
            let mut w = Ecrivain(BufWriter::with_capacity(1 << 22, File::create(&tmp)?));
            w.u32(MAGIQUE)?;
            w.u64(self.p.n as u64)?;
            w.u64(self.p.k_sortie as u64)?;
            w.u64(self.p.n_lecture as u64)?;
            w.u64(self.p.graine)?;
            w.f32s(&self.tissu.seuil_base)?;
            w.u32(self.mots.len() as u32)?;
            for m in &self.mots {
                w.texte(m)?;
            }
            let vocab = self.cortex.vocab;
            let mut tampon: Vec<u8> = Vec::with_capacity(vocab * 2);
            for ligne in 0..self.cortex.dim {
                let morceaux = |b: usize| {
                    let deb = ligne * B;
                    let nbcol = (vocab - b * B).min(B);
                    &self.cortex.blocs[b][deb..deb + nbcol]
                };
                let nb = self.cortex.blocs.len();
                if (0..nb).all(|b| morceaux(b).iter().all(|&x| x == 0.0)) {
                    continue;
                }
                w.u32(ligne as u32)?;
                tampon.clear();
                for b in 0..nb {
                    for &x in morceaux(b) {
                        tampon.extend_from_slice(&vers_bf16(x).to_le_bytes());
                    }
                }
                w.0.write_all(&tampon)?;
            }
            w.u32(u32::MAX)?;
            w.u32(self.hippocampe.episodes.len() as u32)?;
            for e in &self.hippocampe.episodes {
                w.texte(&e.question)?;
                w.u32s(&e.reponse)?;
                w.f32(e.force)?;
                w.u32(e.consolide as u32)?;
            }
            w.u32(self.synonymes.len() as u32)?;
            for (a, b) in &self.synonymes {
                w.texte(a)?;
                w.texte(b)?;
            }
            w.u32(self.lecture.titres.len() as u32)?;
            for t in &self.lecture.titres {
                w.texte(t)?;
            }
            w.u32(self.lecture.passages.len() as u32)?;
            for p in &self.lecture.passages {
                w.texte(&p.texte)?;
                w.u32(p.source as u32)?;
            }
            w.f32(self.p.activite)?;
            w.u32(self.p.k_adaptatif as u32)?;
            w.u32(self.hippocampe.episodes.len() as u32)?;
            for e in &self.hippocampe.episodes {
                w.texte(&e.categorie)?;
            }
            // v4 : modèle de soi
            w.u32(0xC0C0_0005)?;
            for m in 0..conscience::NM {
                w.f32s(&self.soi.meta.w[m])?;
            }
            w.u32(self.soi.competence.len() as u32)?;
            for (cat, (v, n)) in &self.soi.competence {
                w.texte(cat)?;
                w.f32(*v)?;
                w.u32(*n)?;
            }
            w.f32(self.soi.surprise)?;
            w.f32(self.soi.justesse)?;
            w.u64(self.soi.n_quiz)?;
            // v4.5 : ce que l'interlocuteur a dit de lui
            w.u32(0xD15C_0045)?;
            w.u32(self.discours.faits.len() as u32)?;
            for (k, cle, v) in &self.discours.faits {
                w.texte(k)?;
                w.texte(cle)?;
                w.texte(v)?;
            }
            // v5.1 : pression de sommeil et souvenirs pas encore rangés
            w.u32(0x5011_0051)?;
            w.f32(self.pression)?;
            w.u32(self.recents.len() as u32)?;
            for &k in &self.recents {
                w.u32(k as u32)?;
            }
            w.0.flush()?;
        }
        std::fs::rename(tmp, chemin)
    }

    pub fn charger(chemin: &str, threads: usize, ram_max_go: f32) -> io::Result<Self> {
        let mut r = Lecteur(BufReader::with_capacity(1 << 22, File::open(chemin)?));
        if r.u32()? != MAGIQUE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "fichier non reconnu (ancienne version ?)",
            ));
        }
        let p = Params {
            n: r.u64()? as usize,
            k_sortie: r.u64()? as usize,
            n_lecture: r.u64()? as usize,
            graine: r.u64()?,
            threads,
            ram_max_go,
            activite: 0.04,
            prudence: 0.5,
            k_adaptatif: false,
            conscience: true,
            reflexion: 3,
            auto_eval: 300,
            semantique: true,
        };
        let mut c = Cerveau::nouveau(p);
        c.tissu.seuil_base = r.f32s()?;
        c.mots.clear();
        c.index.clear();
        for _ in 0..r.u32()? {
            let m = r.texte()?;
            c.index.insert(m.clone(), c.mots.len() as u32);
            c.mots.push(m);
        }
        let vocab = c.mots.len();
        c.cortex.ajuster_vocab(vocab);
        let mut tampon = vec![0u8; vocab * 2];
        loop {
            let ligne = r.u32()?;
            if ligne == u32::MAX {
                break;
            }
            r.0.read_exact(&mut tampon)?;
            for v in 0..vocab {
                let x = depuis_bf16(u16::from_le_bytes([tampon[2 * v], tampon[2 * v + 1]]));
                c.cortex.blocs[v / B][ligne as usize * B + v % B] = x;
            }
        }
        for _ in 0..r.u32()? {
            let question = r.texte()?;
            let reponse = r.u32s()?;
            let force = r.f32()?;
            let consolide = r.u32()? != 0;
            c.connus.extend(percevoir_phrase(&question));
            let mut vus = Vec::new();
            for &i in &reponse {
                vus.extend(percevoir_phrase(&c.mots[i as usize]));
            }
            c.connus.extend(vus.iter().cloned());
            vus.sort();
            vus.dedup();
            for m in vus {
                *c.freq.entry(m).or_default() += 1;
            }
            c.hippocampe
                .ajouter_charge(question, reponse, force, consolide);
        }
        c.caches.resize_with(c.hippocampe.episodes.len(), || None);
        if let Ok(ns) = r.u32() {
            for _ in 0..ns {
                let (a, b) = (r.texte()?, r.texte()?);
                c.connus.insert(a.clone());
                c.synonymes.insert(a, b);
            }
        }
        if let Ok(nt) = r.u32() {
            for _ in 0..nt {
                let t = r.texte()?;
                c.lecture.titres.push(t);
            }
            for _ in 0..r.u32()? {
                let (t, s) = (r.texte()?, r.u32()? as u16);
                c.lecture.ajouter_passage(t, s);
            }
        }
        if let (Ok(a), Ok(k)) = (r.f32(), r.u32()) {
            c.p.activite = a;
            c.p.k_adaptatif = k != 0;
            c.tissu.p = c.p;
        }
        if let Ok(nc) = r.u32() {
            for k in 0..nc as usize {
                let cat = r.texte()?;
                if let Some(e) = c.hippocampe.episodes.get_mut(k) {
                    e.categorie = cat;
                }
            }
        }
        let tag = r.u32().ok();
        if tag == Some(0xC0C0_0004) || tag == Some(0xC0C0_0005) {
            let lignes = if tag == Some(0xC0C0_0005) {
                conscience::NM
            } else {
                4
            };
            for m in 0..lignes {
                let w = r.f32s()?;
                if w.len() == conscience::NT {
                    c.soi.meta.w[m].copy_from_slice(&w);
                }
            }
            for _ in 0..r.u32()? {
                let cat = r.texte()?;
                let (v, n) = (r.f32()?, r.u32()?);
                c.soi.competence.insert(cat, (v, n));
            }
            c.soi.surprise = r.f32()?;
            c.soi.justesse = r.f32()?;
            c.soi.n_quiz = r.u64()?;
            if r.u32().ok() == Some(0xD15C_0045) {
                for _ in 0..r.u32()? {
                    let (k, cle, v) = (r.texte()?, r.texte()?, r.texte()?);
                    c.discours.faits.push((k, cle, v));
                }
                if r.u32().ok() == Some(0x5011_0051) {
                    c.pression = r.f32()?;
                    for _ in 0..r.u32()? {
                        let k = r.u32()? as usize;
                        if k < c.hippocampe.episodes.len() {
                            c.recents.push(k);
                        }
                    }
                }
            }
        }
        Ok(c)
    }
}

fn vers_bf16(x: f32) -> u16 {
    let b = x.to_bits();
    ((b + 0x7FFF + ((b >> 16) & 1)) >> 16) as u16 // arrondi au plus proche
}

fn depuis_bf16(h: u16) -> f32 {
    f32::from_bits((h as u32) << 16)
}
