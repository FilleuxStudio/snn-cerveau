//! Le cerveau : tissu à impulsions + cortex + hippocampe + sommeil.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::thread;

use crate::cortex::{Cortex, B};
use crate::hippocampe::{Code, Hippocampe};
use crate::params::Params;
use crate::reseau::{Etat, Tissu};
use crate::rng::Rng;
use crate::sauvegarde::{Ecrivain, Lecteur};
use crate::analogie;
use crate::lecture::Lecture;
use crate::tokeniseur::{decouper, percevoir_phrase, recoller};

pub const REP: u32 = 0;
pub const FIN: u32 = 1;
const TAUX_SOMMEIL: f32 = 2.0;
const TAUX_RAPIDE: f32 = 1.0;
const TAILLE_LOT: usize = 256;
pub const SEUIL_RAPPEL: f32 = 0.85;
pub const SEUIL_LECTURE: f32 = 0.75;
pub const SEUIL_CONFIANCE: f32 = 0.40;
pub const SOMMEIL_AUTO: usize = 5;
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
}

/// États du tissu pour chaque mot à prédire d'un souvenir (calculés une
/// fois : le tissu étant fixe, rejouer un souvenir ne coûte que la lecture).
type Sequence = Vec<Code>;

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
    seq
}

/// Le cortex produit la réponse mot à mot. Confiance = probabilité minimale.
fn generer(t: &Tissu, c: &Cortex, mots: &[String], e: &mut Etat, question: &str, threads: usize) -> (Vec<u32>, f32) {
    let r = generer_n(t, c, mots, e, question, threads);
    (r.0, r.1)
}

fn generer_n(t: &Tissu, c: &Cortex, mots: &[String], e: &mut Etat, question: &str, threads: usize) -> (Vec<u32>, f32, usize) {
    lire_question(t, e, question);
    let mut sortie: Vec<u32> = Vec::new();
    let mut confiance: f32 = 1.0;
    let mut x = Vec::new();
    let mut jetons = 0;
    for _ in 0..LONGUEUR_MAX {
        jetons += 1;
        t.caracteristiques(e, &mut x);
        let p = c.probabilites(&x, &[REP], threads);
        let (m, pm) = p.iter().enumerate().fold((0usize, -1.0f32), |a, (k, &v)| if v > a.1 { (k, v) } else { a });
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
        let Some(g) = analogie::construire(question, &ep.question, &r_mem, rare, |m| v.connus.contains(m)) else { continue };
        // Garde-fous : (1) un vrai mot nouveau ne se « reformule » pas ;
        // (2) on ne devine pas par analogie des faits sur soi ou la conversation.
        let personnel = matches!(ep.categorie.as_str(), "conversation" | "identité" | "goûts" | "langues" | "piège");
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
            if let Some(c) = analogie::reponse_propre(&ef.question, &texte_de(v.mots, &ef.reponse), rare) {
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
                let meilleur = candidats.iter().max_by(|a, b| score(a).partial_cmp(&score(b)).unwrap()).unwrap();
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
        return Some((recoller(&refs), 0.8 * sim * p_choix, ep.question.clone(), sim, g.paraphrase));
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
    let inconnus: Vec<String> = percevoir_phrase(question).into_iter().filter(|m| !connus.contains(m)).collect();
    let (ids, conf, jetons) = generer_n(t, c, mots, e, question, threads);
    let brut = h.rappeler(question);
    let plus_proche = brut.map(|(k, s)| (h.episodes[k].question.clone(), s));
    let rappel = brut.filter(|&(_, s)| s >= SEUIL_RAPPEL);
    let mut rappele = None;
    // Nouveauté douce : un mot inconnu interdit la réponse « par cœur » du
    // cortex, mais l'hippocampe peut encore reconnaître la question (les mots
    // inconnus y pèsent comme des mots rares et font baisser la similarité).
    let (texte, source, confiance, souvenir) = if conf >= SEUIL_CONFIANCE && !ids.is_empty() && inconnus.is_empty() {
        (texte_de(mots, &ids), Source::Cortex, conf, None)
    } else if let Some((k, s)) = rappel {
        rappele = Some(k);
        (texte_de(mots, &h.episodes[k].reponse), Source::Hippocampe, s, Some(h.episodes[k].question.clone()))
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
            v.lecture.chercher(question).filter(|&(_, sc)| sc >= SEUIL_LECTURE)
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
    };
    (rep, rappele)
}

/// Découpe `elements` en `threads` paquets traités en parallèle.
/// « 42 s », « 7 min », « 2 h 05 ».
fn duree(s: f32) -> String {
    if s < 90.0 {
        format!("{s:.0} s")
    } else if s < 3600.0 {
        format!("{:.0} min", s / 60.0)
    } else {
        format!("{} h {:02}", (s / 3600.0) as u32, ((s % 3600.0) / 60.0) as u32)
    }
}

fn en_parallele<T: Sync, R: Send>(elements: &[T], threads: usize, f: impl Fn(&[T]) -> R + Sync) -> Vec<R> {
    if elements.is_empty() {
        return Vec::new();
    }
    let par = elements.len().div_ceil(threads.max(1));
    let f = &f;
    thread::scope(|s| {
        let h: Vec<_> = elements.chunks(par).map(|ch| s.spawn(move || f(ch))).collect();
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
            let ech: Vec<&String> = (0..threads * 4).map(|_| &phrases[self.rng.entier(phrases.len())]).collect();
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
                println!("   🌱 maturation {}/{} : activité {:.1} % (cible {:.1} %)", tour + 1, tours, self.activite * 100.0, self.p.activite * 100.0);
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
        let q = self.hippocampe.episodes[self.rng.entier(n)].question.clone();
        if self.rng.entier(2) == 0 {
            return Some((q, false));
        }
        let rares = |c: &Cerveau, t: &str| -> Vec<String> {
            decouper(t).into_iter().filter(|m| percevoir_phrase(m).first().is_some_and(|p| c.freq.get(p).copied().unwrap_or(0) <= 3 && p.len() > 3)).collect()
        };
        let cibles = rares(self, &q);
        let autre = self.hippocampe.episodes[self.rng.entier(n)].question.clone();
        let sources = rares(self, &autre);
        if cibles.is_empty() || sources.is_empty() {
            return Some((q, false));
        }
        let (a, b) = (&cibles[self.rng.entier(cibles.len())], &sources[self.rng.entier(sources.len())]);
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
        let cats: HashMap<String, &str> = fiches.iter().map(|f| (percevoir_phrase(&f.question).join(" "), f.categorie.as_str())).collect();
        let mut n = 0;
        for e in self.hippocampe.episodes.iter_mut().filter(|e| e.categorie == "appris") {
            if let Some(c) = cats.get(&percevoir_phrase(&e.question).join(" ")) {
                e.categorie = c.to_string();
                n += 1;
            }
        }
        n
    }

    /// Enregistre avec sa catégorie.
    pub fn memoriser_cat(&mut self, question: &str, reponse: &str, categorie: &str) -> (usize, bool) {
        let r = self.memoriser(question, reponse);
        self.hippocampe.episodes[r.0].categorie = categorie.to_string();
        r
    }

    /// Enregistre dans l'hippocampe (un seul essai).
    pub fn memoriser(&mut self, question: &str, reponse: &str) -> (usize, bool) {
        let ids = self.ids(reponse);
        for m in percevoir_phrase(question).into_iter().chain(percevoir_phrase(reponse)) {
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
        self.caches.resize_with(self.hippocampe.episodes.len(), || None);
        if change {
            self.caches[k] = None;
        }
        (k, nouveau)
    }

    /// Calcule en parallèle les états manquants du cache.
    fn assurer_caches(&mut self) {
        self.caches.resize_with(self.hippocampe.episodes.len(), || None);
        let manquants: Vec<usize> = (0..self.caches.len()).filter(|&k| self.caches[k].is_none()).collect();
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
        for lot in jetons.chunks(TAILLE_LOT) {
            let l: Vec<(&[(u32, f32)], u32)> = lot
                .iter()
                .map(|&(k, pos)| {
                    let x = &caches[k].as_ref().expect("cache")[pos][..];
                    let cible = eps[k].reponse.get(pos).copied().unwrap_or(FIN);
                    (x, cible)
                })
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
        let (k, nouveau) = self.memoriser(question, reponse);
        self.assurer_caches();
        let n = self.hippocampe.episodes.len();
        for _ in 0..4 {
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
        nouveau
    }

    /// Sieste rapide : rejoue les souvenirs récents, entrelacés avec un
    /// échantillon d'anciens (anti-oubli), et ne teste que ceux-là.
    /// Quelques secondes au lieu de plusieurs minutes pour un grand cerveau.
    pub fn sieste(&mut self) -> (usize, usize) {
        self.assurer_caches();
        let n = self.hippocampe.episodes.len();
        let mut recents = std::mem::take(&mut self.recents);
        recents.sort();
        recents.dedup();
        let anciens: Vec<usize> = (0..300.min(n)).map(|_| self.rng.entier(n)).collect();
        for e in 0..6 {
            let mut jetons: Vec<(usize, usize)> = Vec::new();
            for &k in &recents {
                for _ in 0..3 {
                    jetons.extend(self.jetons_de(k));
                }
            }
            for &k in &anciens {
                jetons.extend(self.jetons_de(k));
            }
            self.rng.melanger(&mut jetons);
            self.entrainer_jetons(&jetons, TAUX_SOMMEIL * (1.0 - 0.5 * e as f32 / 6.0));
        }
        let mut a_tester = recents;
        a_tester.extend(anciens.iter().take(100));
        self.nouveaux = 0;
        self.evaluer_indices(&a_tester)
    }

    /// Sommeil : rejeu des souvenirs, priorisé vers ceux mal consolidés.
    pub fn dormir(&mut self, epoques: usize, cycles: usize, verbeux: bool) -> (usize, usize) {
        let t0 = std::time::Instant::now();
        self.assurer_caches();
        if verbeux {
            println!("   🧩 états du tissu calculés ({:.1} s)", t0.elapsed().as_secs_f32());
        }
        let n = self.hippocampe.episodes.len();
        let mut resultat = (0, n);
        let mut precedent = 0;
        for cycle in 0..cycles {
            let mut jetons = Vec::new();
            for k in 0..n {
                let rep = if cycle == 0 || self.hippocampe.episodes[k].consolide { 1 } else { 3 };
                for _ in 0..rep {
                    jetons.extend(self.jetons_de(k));
                }
            }
            let mut perte = 0.0;
            let t1 = std::time::Instant::now();
            for e in 0..epoques {
                self.rng.melanger(&mut jetons);
                let taux = TAUX_SOMMEIL * (1.0 - 0.6 * e as f32 / epoques as f32);
                perte = self.entrainer_jetons(&jetons, taux);
            }
            let duree = t1.elapsed().as_secs_f32();
            resultat = self.evaluer();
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
            let progres = resultat.0 > precedent;
            precedent = resultat.0;
            if resultat.0 == resultat.1 || (cycle > 0 && !progres) {
                break;
            }
        }
        self.nouveaux = 0;
        self.recents.clear();
        resultat
    }

    /// Le cerveau se teste lui-même sur tous ses souvenirs (en parallèle).
    /// Souvenirs que le cortex ne restitue pas encore.
    pub fn non_consolides(&self) -> Vec<String> {
        self.hippocampe.episodes.iter().filter(|e| !e.consolide).map(|e| format!("{} = {}", e.question, self.texte(&e.reponse))).collect()
    }

    pub fn evaluer(&mut self) -> (usize, usize) {
        let indices: Vec<usize> = (0..self.hippocampe.episodes.len()).collect();
        self.evaluer_indices(&indices)
    }

    /// Teste une partie des souvenirs (en parallèle).
    pub fn evaluer_indices(&mut self, indices: &[usize]) -> (usize, usize) {
        let mut indices = indices.to_vec();
        indices.sort();
        indices.dedup();
        let n = indices.len();
        let (tissu, cortex, mots, eps, nn) = (&self.tissu, &self.cortex, &self.mots, &self.hippocampe.episodes, self.p.n);
        let res = en_parallele(&indices, self.p.threads, |paquet: &[usize]| {
            let mut e = Etat::nouveau(nn);
            let v: Vec<(usize, bool)> = paquet
                .iter()
                .map(|&k| {
                    let (ids, conf) = generer(tissu, cortex, mots, &mut e, &eps[k].question, 1);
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
        (ok, n)
    }

    /// Remplace les mots expliqués par /sens.
    pub fn traduire(&self, question: &str) -> String {
        if self.synonymes.is_empty() {
            return question.to_string();
        }
        crate::tokeniseur::decouper(question)
            .iter()
            .map(|m| percevoir_phrase(m).first().and_then(|p| self.synonymes.get(p)).cloned().unwrap_or_else(|| m.clone()))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Apprend qu'un mot veut dire la même chose qu'une expression connue.
    pub fn apprendre_sens(&mut self, mot: &str, sens: &str) -> Result<(), String> {
        let m = percevoir_phrase(mot);
        if m.len() != 1 {
            return Err("un seul mot à gauche du =".into());
        }
        let inconnus: Vec<String> = percevoir_phrase(sens).into_iter().filter(|x| !self.connus.contains(x)).collect();
        if !inconnus.is_empty() {
            return Err(format!("je ne connais pas non plus « {} »", inconnus.join(", ")));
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
        };
        let (rep, rappele) = repondre_pur(&v, &mut self.etat, question, self.p.threads);
        if let Some(k) = rappele {
            self.hippocampe.episodes[k].force += 0.5;
        }
        rep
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
        };
        let (v, n) = (&v, self.p.n);
        en_parallele(questions, self.p.threads, |paquet| {
            let mut e = Etat::nouveau(n);
            paquet.iter().map(|q| repondre_pur(v, &mut e, q, 1).0).collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect()
    }

    /// Mémoire estimée (octets) : tissu + cortex + cache + divers.
    pub fn octets_estimes(&self) -> usize {
        self.p.octets_tissu() + self.cortex.octets() + self.octets_caches() + self.p.n * 40 + self.hippocampe.episodes.len() * 256
    }

    /// Nombre de mots qu'on peut encore ajouter avant le budget RAM.
    pub fn marge_vocabulaire(&self) -> isize {
        let libre = self.p.ram_max_go as f64 * 1e9 - self.octets_estimes() as f64;
        let reste_bloc = (self.cortex.blocs.len() * B) as isize - self.mots.len() as isize;
        reste_bloc + (libre / self.p.octets_par_bloc() as f64 * B as f64).floor() as isize
    }

    pub fn octets_caches(&self) -> usize {
        self.caches.iter().flatten().flat_map(|s| s.iter()).map(|x| x.len() * 8).sum()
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
            w.0.flush()?;
        }
        std::fs::rename(tmp, chemin)
    }

    pub fn charger(chemin: &str, threads: usize, ram_max_go: f32) -> io::Result<Self> {
        let mut r = Lecteur(BufReader::with_capacity(1 << 22, File::open(chemin)?));
        if r.u32()? != MAGIQUE {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "fichier non reconnu (ancienne version ?)"));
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
            c.hippocampe.ajouter_charge(question, reponse, force, consolide);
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
