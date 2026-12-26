//! Mémoire de lecture : le cerveau « lit » des textes libres (romans,
//! articles, notes…), les découpe en phrases et les retient.
//!
//! Face à une question qu'il ne sait pas traiter, il cherche la phrase lue
//! qui contient le plus d'information de la question (mots rares pondérés,
//! comme dans l'hippocampe) et la CITE, avec sa source.
//!
//! Honnêtement : c'est une mémoire de citations, pas de la compréhension.
//! Il retrouve ce qu'il a lu ; il ne raisonne pas sur le sens des phrases.

use std::collections::HashMap;

use crate::tokeniseur::percevoir_phrase;

pub struct Passage {
    pub texte: String,
    pub source: u16,
}

#[derive(Default)]
pub struct Lecture {
    pub titres: Vec<String>,
    pub passages: Vec<Passage>,
    index: HashMap<String, Vec<u32>>,
}

fn uniques(t: &str) -> Vec<String> {
    let mut m = percevoir_phrase(t);
    m.sort();
    m.dedup();
    m
}

/// Découpe un paragraphe en phrases (sur . ! ? … suivis d'une majuscule ou d'un tiret).
fn phrases(paragraphe: &str) -> Vec<String> {
    let c: Vec<char> = paragraphe.chars().collect();
    let (mut v, mut debut) = (Vec::new(), 0);
    for i in 0..c.len() {
        let fin = matches!(c[i], '.' | '!' | '?' | '…');
        let suite = c.get(i + 1).is_none_or(|x| x.is_whitespace())
            && c.get(i + 2)
                .is_none_or(|x| x.is_uppercase() || *x == '—' || *x == '«');
        if fin && suite {
            v.push(c[debut..=i].iter().collect::<String>().trim().to_string());
            debut = i + 1;
        }
    }
    if debut < c.len() {
        v.push(c[debut..].iter().collect::<String>().trim().to_string());
    }
    v
}

impl Lecture {
    fn poids(&self, mot: &str) -> f32 {
        let n = self.passages.len().max(1) as f32;
        let df = self.index.get(mot).map_or(0, |v| v.len()) as f32;
        (1.0 + n / (df + 1.0)).ln()
    }

    pub fn ajouter_passage(&mut self, texte: String, source: u16) {
        let k = self.passages.len() as u32;
        for m in uniques(&texte) {
            self.index.entry(m).or_default().push(k);
        }
        self.passages.push(Passage { texte, source });
    }

    /// Lit un texte entier. Renvoie le nombre de phrases retenues.
    pub fn lire(&mut self, titre: &str, texte: &str) -> usize {
        let source = self.titres.len() as u16;
        self.titres.push(titre.to_string());
        let mut n = 0;
        for para in texte
            .split("\n\n")
            .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
        {
            if para.starts_with('#') {
                continue;
            }
            for ph in phrases(&para) {
                let l = ph.chars().count();
                if (25..=400).contains(&l) {
                    self.ajouter_passage(ph, source);
                    n += 1;
                }
            }
        }
        n
    }

    /// Cherche la phrase lue la plus informative pour la question.
    /// Score = part de l'information de la question (mots pondérés) présente
    /// dans la phrase. Renvoie (indice, score).
    pub fn chercher(&self, question: &str) -> Option<(usize, f32)> {
        let mots = uniques(question);
        let total: f32 = mots.iter().map(|m| self.poids(m).powi(2)).sum();
        if total <= 0.0 {
            return None;
        }
        let mut scores: HashMap<u32, f32> = HashMap::new();
        for m in &mots {
            let w2 = self.poids(m).powi(2);
            if let Some(l) = self.index.get(m) {
                if l.len() > self.passages.len() / 3 {
                    continue; // mot trop courant : aucune information
                }
                for &k in l {
                    *scores.entry(k).or_default() += w2;
                }
            }
        }
        scores
            .into_iter()
            .map(|(k, s)| (k as usize, s / total))
            .max_by(|a, b| {
                a.1.partial_cmp(&b.1).unwrap().then(
                    self.passages[b.0]
                        .texte
                        .len()
                        .cmp(&self.passages[a.0].texte.len()),
                )
            })
    }
}
