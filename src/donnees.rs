//! Jeux de données : format JSONL normalisé (et ancien format texte).
//!
//! Une fiche par ligne :
//! {"id":"geo-0042","categorie":"géographie",
//!  "question":"Quelle est la capitale du Japon ?",
//!  "reponse":"La capitale du Japon est Tokyo.",
//!  "variantes":["Capitale du Japon ?"],
//!  "source":{"type":"wikidata","id":"Q17","propriete":"P36"},
//!  "licence":"CC0","split":"train"}
//!
//! split = "train" : appris ; "hors" : jamais appris (test d'abstention,
//! puis d'apprentissage en un essai pendant le banc d'essai).
//! Les « variantes » ne sont JAMAIS apprises : elles mesurent la
//! généralisation à des formulations nouvelles.

use std::collections::HashSet;
use std::path::Path;

use crate::json::analyser;
use crate::tokeniseur::percevoir_phrase;

#[derive(Clone, Debug)]
pub struct Fiche {
    pub id: String,
    pub categorie: String,
    pub question: String,
    pub reponse: String,
    pub variantes: Vec<String>,
    pub split: String,
}

fn lire_jsonl(chemin: &Path, erreurs: &mut usize) -> Vec<Fiche> {
    let texte = std::fs::read_to_string(chemin).unwrap_or_default();
    let mut v = Vec::new();
    for (n, ligne) in texte.lines().enumerate() {
        let l = ligne.trim();
        if l.is_empty() || l.starts_with("//") {
            continue;
        }
        match analyser(l) {
            Ok(j) => {
                let (Some(q), Some(r)) = (j.texte_de("question"), j.texte_de("reponse")) else {
                    *erreurs += 1;
                    continue;
                };
                v.push(Fiche {
                    id: j
                        .texte_de("id")
                        .unwrap_or_else(|| format!("{}-{}", chemin.display(), n + 1)),
                    categorie: j.texte_de("categorie").unwrap_or_else(|| "divers".into()),
                    question: q,
                    reponse: r,
                    variantes: j
                        .get("variantes")
                        .map(|x| {
                            x.liste()
                                .iter()
                                .filter_map(|y| y.texte().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default(),
                    split: j.texte_de("split").unwrap_or_else(|| "train".into()),
                });
            }
            Err(e) => {
                *erreurs += 1;
                if *erreurs <= 3 {
                    println!("   ⚠️ {}:{} : {e}", chemin.display(), n + 1);
                }
            }
        }
    }
    v
}

fn lire_txt(chemin: &Path) -> Vec<Fiche> {
    std::fs::read_to_string(chemin)
        .unwrap_or_default()
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .filter_map(|(n, l)| l.split_once(" = ").map(|(q, r)| (n, q, r)))
        .map(|(n, q, r)| Fiche {
            id: format!(
                "{}-{}",
                chemin.file_stem().unwrap_or_default().to_string_lossy(),
                n + 1
            ),
            categorie: "divers".into(),
            question: q.trim().into(),
            reponse: r.trim().into(),
            variantes: vec![],
            split: "train".into(),
        })
        .collect()
}

/// Charge un fichier (.jsonl ou .txt).
pub fn charger_fichier(chemin: &Path) -> Vec<Fiche> {
    let mut e = 0;
    let v = if chemin.extension().is_some_and(|x| x == "jsonl") {
        lire_jsonl(chemin, &mut e)
    } else {
        lire_txt(chemin)
    };
    if e > 0 {
        println!("   ⚠️ {} lignes ignorées dans {}", e, chemin.display());
    }
    v
}

/// Charge tous les fichiers d'un dossier, sans doublons (même question
/// perçue : la première occurrence l'emporte).
pub fn charger_dossier(dossier: &str, verbeux: bool) -> Vec<Fiche> {
    let mut fichiers: Vec<_> = std::fs::read_dir(dossier)
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "jsonl" || x == "txt"))
                .collect()
        })
        .unwrap_or_default();
    fichiers.sort();
    let mut vus = HashSet::new();
    let mut toutes = Vec::new();
    for f in fichiers {
        let v = charger_fichier(&f);
        let avant = toutes.len();
        for fi in v {
            if vus.insert(percevoir_phrase(&fi.question).join(" ")) {
                toutes.push(fi);
            }
        }
        if verbeux {
            println!("   📄 {} : {} fiches", f.display(), toutes.len() - avant);
        }
    }
    toutes
}
