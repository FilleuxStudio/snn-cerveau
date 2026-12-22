//! Supposition par analogie : ce que fait un humain face à une question
//! qu'il n'a jamais vue (« La capitale de la Lituanie ? Je ne sais pas…
//! comme la Lettonie a Riga, je dirais… »).
//!
//! 1. On aligne la nouvelle question sur un souvenir proche (plus longue
//!    sous-séquence commune) pour trouver ce qui a changé : « Lettonie » → « Lituanie ».
//! 2. On applique ce changement à la réponse du souvenir : c'est le GABARIT
//!    (« La capitale de la Lituanie est ___. »).
//! 3. Les mots propres au fait d'origine (« Riga ») deviennent des TROUS :
//!    mots rares de la réponse, absents des deux questions.
//! 4. Le réseau à impulsions remplit les trous (cerveau.rs), en s'interdisant
//!    de reprendre la réponse du souvenir modèle : ce serait une confusion,
//!    pas une supposition.

use std::collections::HashSet;

use crate::tokeniseur::{decouper, percevoir};

pub struct Gabarit {
    pub jetons: Vec<String>,
    /// Positions des mots propres au fait d'origine (le « trou » à remplir).
    pub trous: Vec<usize>,
}

/// Jetons bruts + forme perçue (None pour la ponctuation).
fn analyser(t: &str) -> (Vec<String>, Vec<Option<String>>) {
    let brut = decouper(t);
    let p = brut.iter().map(|m| percevoir(m)).collect();
    (brut, p)
}

/// Régions de différence entre deux suites (plus longue sous-séquence commune).
fn differences(a: &[String], b: &[String]) -> Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    let (n, m) = (a.len(), b.len());
    let mut l = vec![vec![0u16; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            l[i][j] = if a[i] == b[j] { l[i + 1][j + 1] + 1 } else { l[i + 1][j].max(l[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut regions = Vec::new();
    let (mut da, mut db) = (None::<usize>, None::<usize>);
    let fermer = |i: usize, j: usize, da: &mut Option<usize>, db: &mut Option<usize>, regions: &mut Vec<_>| {
        if da.is_some() || db.is_some() {
            regions.push((da.unwrap_or(i)..i, db.unwrap_or(j)..j));
            *da = None;
            *db = None;
        }
    };
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            fermer(i, j, &mut da, &mut db, &mut regions);
            i += 1;
            j += 1;
        } else if j < m && (i == n || l[i][j + 1] >= l[i + 1][j]) {
            db.get_or_insert(j);
            da.get_or_insert(i);
            j += 1;
        } else {
            da.get_or_insert(i);
            db.get_or_insert(j);
            i += 1;
        }
    }
    fermer(i, j, &mut da, &mut db, &mut regions);
    regions
}

/// Construit le gabarit de réponse pour `question` à partir du souvenir
/// (`q_souvenir`, `r_souvenir`). `rare(mot)` dit si un mot est spécifique
/// (peu fréquent dans l'ensemble des réponses).
pub fn construire(question: &str, q_souvenir: &str, r_souvenir: &str, rare: impl Fn(&str) -> bool) -> Option<Gabarit> {
    let (bq, pq) = analyser(question);
    let (_, pm) = analyser(q_souvenir);
    let (br, pr) = analyser(r_souvenir);
    // Suites perçues (sans ponctuation) et correspondance vers les jetons bruts
    let idx_q: Vec<usize> = (0..pq.len()).filter(|&i| pq[i].is_some()).collect();
    let sq: Vec<String> = idx_q.iter().map(|&i| pq[i].clone().unwrap()).collect();
    let sm: Vec<String> = pm.iter().flatten().cloned().collect();
    let regions = differences(&sm, &sq);
    if regions.is_empty() || regions.len() > 3 {
        return None;
    }
    let changes: usize = regions.iter().map(|(a, b)| a.len().max(b.len())).sum();
    if changes as f32 > 0.75 * sm.len().max(sq.len()) as f32 {
        return None; // trop différent : ce n'est plus une analogie
    }
    // Substitutions : mots retirés (perçus) → mots ajoutés (bruts, tels que tapés)
    // Substitutions positionnelles : (mots retirés, mots ajoutés, rang de
    // l'occurrence) — dans « 3 plus 3 » → « 13 plus 3 », seul le 1er « 3 » change.
    let occurrences = |seq: &[String], motif: &[String], jusqua: usize| {
        (0..jusqua).filter(|&i| i + motif.len() <= seq.len() && seq[i..i + motif.len()] == *motif).count()
    };
    let subs: Vec<(Vec<String>, Vec<String>, usize)> = regions
        .iter()
        .filter(|(a, _)| !a.is_empty())
        .map(|(a, b)| {
            let retire = sm[a.clone()].to_vec();
            let rang = occurrences(&sm, &retire, a.start);
            (retire, b.clone().map(|k| bq[idx_q[k]].clone()).collect(), rang)
        })
        .collect();
    let mut vus = vec![0usize; subs.len()];

    let mut jetons = Vec::new();
    let mut vient_de_sub = Vec::new();
    let mut i = 0;
    let mut appliquee = false;
    'externe: while i < br.len() {
        for (n, (retire, ajoute, rang)) in subs.iter().enumerate() {
            let l = retire.len();
            if i + l <= br.len() && (0..l).all(|k| pr[i + k].as_deref() == Some(retire[k].as_str())) {
                vus[n] += 1;
                if vus[n] - 1 != *rang {
                    continue;
                }
                jetons.extend(ajoute.iter().cloned());
                vient_de_sub.extend(std::iter::repeat(true).take(ajoute.len()));
                i += l;
                appliquee = true;
                continue 'externe;
            }
        }
        jetons.push(br[i].clone());
        vient_de_sub.push(false);
        i += 1;
    }
    let dans_questions: HashSet<&str> = sm.iter().chain(sq.iter()).map(|s| s.as_str()).collect();
    let mut trous = Vec::new();
    for (k, j) in jetons.iter().enumerate() {
        if vient_de_sub[k] {
            continue;
        }
        if let Some(p) = percevoir(j) {
            if !dans_questions.contains(p.as_str()) && rare(&p) {
                trous.push(k);
            }
        }
    }
    // Aucun mot changé n'apparaît dans la réponse : c'est une simple
    // reformulation (« c'est quoi X » / « qu'est-ce que X ») → même réponse.
    if !appliquee {
        trous.clear();
    }
    // Le trou couvre toute l'étendue du premier au dernier mot propre
    // (« Antoine de Saint-Exupéry » est remplacé d'un bloc).
    if let (Some(&a), Some(&b)) = (trous.first(), trous.last()) {
        trous = (a..=b).collect();
    }
    Some(Gabarit { jetons, trous })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capitale() {
        let rare = |m: &str| m == "riga";
        let g = construire("Quelle est la capitale de la Lituanie ?", "Quelle est la capitale de la Lettonie ?", "La capitale de la Lettonie est Riga.", rare).unwrap();
        assert_eq!(g.jetons.join(" "), "La capitale de la Lituanie est Riga .");
        assert_eq!(g.trous, vec![6]);
        let g2 = construire("Combien font 13 plus 3 ?", "Combien font 3 plus 3 ?", "3 plus 3 font 6.", |m| m == "6").unwrap();
        assert_eq!(g2.jetons.join(" "), "13 plus 3 font 6 .");
    }
}

/// Mots « réponse » d'un souvenir : la première suite de mots rares de la
/// réponse absents de la question (« Tokyo », « Émile Zola », « 1802 »).
pub fn reponse_propre(question: &str, reponse: &str, rare: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let pq: HashSet<String> = decouper(question).iter().filter_map(|m| percevoir(m)).collect();
    let mut run: Vec<String> = Vec::new();
    for j in decouper(reponse) {
        let ok = percevoir(&j).is_some_and(|p| !pq.contains(&p) && rare(&p));
        if ok {
            run.push(j);
        } else if !run.is_empty() {
            break;
        }
    }
    if run.is_empty() { None } else { Some(run) }
}

/// Deux questions ont-elles la même forme ? (au plus 2 mots qui changent)
pub fn meme_forme(a: &str, b: &str) -> bool {
    let pa: Vec<String> = decouper(a).iter().filter_map(|m| percevoir(m)).collect();
    let pb: Vec<String> = decouper(b).iter().filter_map(|m| percevoir(m)).collect();
    let r = differences(&pa, &pb);
    r.len() <= 2 && r.iter().map(|(x, y)| x.len().max(y.len())).sum::<usize>() <= 2
}
