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
use crate::tokeniseur::{decouper, percevoir_phrase, recoller};

pub const REP: u32 = 0;
pub const FIN: u32 = 1;
const TAUX_SOMMEIL: f32 = 2.0;
const TAUX_RAPIDE: f32 = 1.0;
const TAILLE_LOT: usize = 256;
pub const SEUIL_RAPPEL: f32 = 0.75;
pub const SEUIL_CONFIANCE: f32 = 0.40;
pub const SOMMEIL_AUTO: usize = 5;
const LONGUEUR_MAX: usize = 40;
const MAGIQUE: u32 = 0x534E_4E34; // "SNN4"

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Source {
    Cortex,
    Hippocampe,
    Incertain,
}

#[derive(Clone)]
pub struct Reponse {
    pub texte: String,
    pub source: Source,
    pub confiance: f32,
    pub souvenir: Option<String>,
    pub inconnus: Vec<String>,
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

/// Chaîne de décision complète : cortex → hippocampe → « je ne sais pas ».
/// Fonction pure (partageable entre threads). Renvoie aussi l'indice du
/// souvenir rappelé, pour le renforcer.
#[allow(clippy::too_many_arguments)]
fn repondre_pur(
    t: &Tissu,
    c: &Cortex,
    mots: &[String],
    h: &Hippocampe,
    connus: &HashSet<String>,
    e: &mut Etat,
    question: &str,
    threads: usize,
) -> (Reponse, Option<usize>) {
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
    let rep = Reponse {
        texte,
        source,
        confiance,
        souvenir,
        inconnus,
        plus_proche,
        duree_ms: debut.elapsed().as_secs_f32() * 1000.0,
        impulsions: e.nb_pointes - p0,
        pas: e.nb_pas - s0,
        jetons,
    };
    (rep, rappele)
}

/// Découpe `elements` en `threads` paquets traités en parallèle.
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

    /// Enregistre dans l'hippocampe (un seul essai).
    pub fn memoriser(&mut self, question: &str, reponse: &str) -> (usize, bool) {
        let ids = self.ids(reponse);
        for m in percevoir_phrase(question).into_iter().chain(percevoir_phrase(reponse)) {
            self.connus.insert(m);
        }
        let (k, nouveau, change) = self.hippocampe.memoriser(question, ids);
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
        let res = en_parallele(&manquants, self.p.threads, |paquet| {
            let mut e = Etat::nouveau(n);
            paquet.iter().map(|&k| (k, sequence(tissu, &mut e, mots, &eps[k].question, &eps[k].reponse))).collect::<Vec<_>>()
        });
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
        nouveau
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
        resultat
    }

    /// Le cerveau se teste lui-même sur tous ses souvenirs (en parallèle).
    /// Souvenirs que le cortex ne restitue pas encore.
    pub fn non_consolides(&self) -> Vec<String> {
        self.hippocampe.episodes.iter().filter(|e| !e.consolide).map(|e| format!("{} = {}", e.question, self.texte(&e.reponse))).collect()
    }

    pub fn evaluer(&mut self) -> (usize, usize) {
        let n = self.hippocampe.episodes.len();
        let indices: Vec<usize> = (0..n).collect();
        let (tissu, cortex, mots, eps, nn) = (&self.tissu, &self.cortex, &self.mots, &self.hippocampe.episodes, self.p.n);
        let res = en_parallele(&indices, self.p.threads, |paquet| {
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
        let (rep, rappele) = repondre_pur(
            &self.tissu,
            &self.cortex,
            &self.mots,
            &self.hippocampe,
            &self.connus,
            &mut self.etat,
            question,
            self.p.threads,
        );
        if let Some(k) = rappele {
            self.hippocampe.episodes[k].force += 0.5;
        }
        rep
    }

    /// Répond à beaucoup de questions en parallèle (banc d'essai).
    pub fn repondre_lot(&self, questions: &[String]) -> Vec<Reponse> {
        let (t, c, m, h, k, n) = (&self.tissu, &self.cortex, &self.mots, &self.hippocampe, &self.connus, self.p.n);
        en_parallele(questions, self.p.threads, |paquet| {
            let mut e = Etat::nouveau(n);
            paquet.iter().map(|q| repondre_pur(t, c, m, h, k, &mut e, q, 1).0).collect::<Vec<_>>()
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
            for &i in &reponse {
                c.connus.extend(percevoir_phrase(&c.mots[i as usize]));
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
