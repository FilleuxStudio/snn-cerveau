//! L'hippocampe : mémoire épisodique en un seul essai, qui grandit sans
//! limite fixe.
//!
//! Théorie des systèmes d'apprentissage complémentaires (McClelland,
//! McNaughton & O'Reilly, 1995) : hippocampe rapide + cortex lent, reliés par
//! le rejeu pendant le sommeil.
//!
//! Entrée : comme le vrai hippocampe reçoit l'entrée du cortex entorhinal
//! (et non l'activité de tout le cortex), il lit ici la COUCHE D'ENTRÉE :
//! l'ensemble des motifs de neurones activés par les mots de la question.
//! L'activité chaotique du réservoir, très sensible à l'ordre, rendrait une
//! question tronquée méconnaissable.
//!
//! Habituation : un mot rencontré dans beaucoup de souvenirs (« quelle »,
//! « est ») évoque une réponse plus faible qu'un mot rare (« allemagne ») —
//! poids ln(1 + N / fréquence), proche de l'habituation neuronale.
//!
//! Comme les motifs d'entrée de deux mots différents ne se recouvrent presque
//! pas (~1,5 %), le produit scalaire des motifs se calcule exactement dans
//! l'espace des mots, via un index inversé (mot → souvenirs) : le rappel
//! reste rapide même avec des centaines de milliers de souvenirs.

use std::collections::HashMap;

use crate::tokeniseur::percevoir_phrase;

pub type Code = Vec<(u32, f32)>;

pub struct Episode {
    pub question: String,
    pub reponse: Vec<u32>,
    pub force: f32,
    pub consolide: bool,
    /// Catégorie de la fiche (« géographie », « conversation »…).
    pub categorie: String,
    mots: Vec<String>,
}

#[derive(Default)]
pub struct Hippocampe {
    pub episodes: Vec<Episode>,
    index: HashMap<String, Vec<u32>>, // mot perçu → souvenirs qui le contiennent
    exact: HashMap<String, usize>,    // question perçue (dans l'ordre) → souvenir
}

fn cle(q: &str) -> String {
    percevoir_phrase(q).join(" ")
}

fn uniques(q: &str) -> Vec<String> {
    let mut m = percevoir_phrase(q);
    m.sort();
    m.dedup();
    m
}

impl Hippocampe {
    fn poids(&self, mot: &str) -> f32 {
        let n = self.episodes.len().max(1) as f32;
        let df = self.index.get(mot).map_or(0, |v| v.len()) as f32;
        (1.0 + n / (df + 1.0)).ln()
    }

    fn norme(&self, mots: &[String]) -> f32 {
        mots.iter()
            .map(|m| self.poids(m).powi(2))
            .sum::<f32>()
            .sqrt()
            .max(1e-6)
    }

    /// Enregistre un souvenir. Renvoie (indice, est_nouveau, réponse_changée).
    pub fn memoriser(&mut self, question: &str, reponse: Vec<u32>) -> (usize, bool, bool) {
        let mots = uniques(question);
        if let Some(&k) = self.exact.get(&cle(question)) {
            let e = &mut self.episodes[k];
            let change = e.reponse != reponse;
            if change {
                e.consolide = false;
                e.question = question.trim().to_string();
            }
            e.reponse = reponse;
            e.force += 1.0;
            return (k, false, change);
        }
        let k = self.episodes.len();
        for m in &mots {
            self.index.entry(m.clone()).or_default().push(k as u32);
        }
        self.exact.insert(cle(question), k);
        self.episodes.push(Episode {
            question: question.trim().to_string(),
            reponse,
            force: 1.0,
            consolide: false,
            categorie: "appris".into(),
            mots,
        });
        (k, true, true)
    }

    pub fn ajouter_charge(
        &mut self,
        question: String,
        reponse: Vec<u32>,
        force: f32,
        consolide: bool,
    ) {
        let mots = uniques(&question);
        let k = self.episodes.len();
        for m in &mots {
            self.index.entry(m.clone()).or_default().push(k as u32);
        }
        self.exact.insert(cle(&question), k);
        self.episodes.push(Episode {
            question,
            reponse,
            force,
            consolide,
            categorie: "appris".into(),
            mots,
        });
    }

    /// Similarité cosinus entre une question et UN souvenir donné.
    pub fn similarite(&self, question: &str, k: usize) -> f32 {
        let mots = uniques(question);
        let ep = &self.episodes[k];
        let commun: f32 = mots
            .iter()
            .filter(|m| ep.mots.contains(m))
            .map(|m| self.poids(m).powi(2))
            .sum();
        commun / (self.norme(&mots) * self.norme(&ep.mots))
    }

    /// Complétion de motif : retrouve le souvenir le plus proche d'un
    /// indice partiel ou bruité. Renvoie (indice, similarité cosinus).
    pub fn rappeler(&self, question: &str) -> Option<(usize, f32)> {
        self.rappeler_k(question, 1, false).into_iter().next()
    }

    /// Les k souvenirs les plus proches. Avec `ignorer_inconnus`, les mots
    /// jamais vus sont mis de côté (utile pour chercher une analogie :
    /// « capitale de la Lituanie » ressemble à « capitale de la Lettonie »).
    pub fn rappeler_k(
        &self,
        question: &str,
        k: usize,
        ignorer_inconnus: bool,
    ) -> Vec<(usize, f32)> {
        let mut mots = uniques(question);
        if ignorer_inconnus {
            mots.retain(|m| self.index.contains_key(m));
        }
        if mots.is_empty() {
            return Vec::new();
        }
        let mut scores: HashMap<u32, f32> = HashMap::new();
        for m in &mots {
            let w = self.poids(m);
            if let Some(liste) = self.index.get(m) {
                for &e in liste {
                    *scores.entry(e).or_default() += w * w;
                }
            }
        }
        let nq = self.norme(&mots);
        let mut v: Vec<(usize, f32)> = scores
            .into_iter()
            .map(|(e, s)| {
                (
                    e as usize,
                    s / (nq * self.norme(&self.episodes[e as usize].mots)),
                )
            })
            .collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
        v.truncate(k);
        v
    }
}
