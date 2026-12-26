//! Banc d'essai : mesure l'efficacité du cerveau sous plusieurs angles.
//!
//! Jeux évalués :
//! - MÉMORISATION   : questions apprises, telles quelles ;
//! - GÉNÉRALISATION : variantes jamais apprises de questions apprises ;
//! - HORS-CONNAISSANCE : faits jamais appris → la bonne réponse est
//!   l'abstention (« je ne sais pas »).
//! Puis protocole d'apprentissage continu sur les faits hors-connaissance :
//! apprentissage en un essai, sommeil, et mesure de l'oubli sur l'ancien savoir.
//!
//! Le banc ne sauvegarde jamais le cerveau : `cerveau.snn` reste intact.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use crate::cerveau::{Cerveau, Reponse, Source};
use crate::donnees::Fiche;
use crate::json::echapper;
use crate::tokeniseur::percevoir_phrase;

/// Énergie par opération, technologie CMOS 45 nm (Horowitz, ISSCC 2014) :
/// addition flottante 32 bits ≈ 0,9 pJ, multiplication ≈ 3,7 pJ.
const PJ_AC: f64 = 0.9;
const PJ_MAC: f64 = 4.6;

pub struct OptionsBench {
    pub max_par_jeu: usize,
    pub un_essai: usize,
    pub dossier: String,
    /// Saute le balayage de prudence et l'apprentissage continu (balayages rapides).
    pub rapide: bool,
}

struct Ligne {
    jeu: &'static str,
    id: String,
    categorie: String,
    question: String,
    reference: String,
    rep: Reponse,
    correct: bool,
    f1: f32,
}

fn f1_mots(a: &str, b: &str) -> f32 {
    let (x, y) = (percevoir_phrase(a), percevoir_phrase(b));
    if x.is_empty() || y.is_empty() {
        return 0.0;
    }
    let mut reste = y.clone();
    let mut commun = 0;
    for m in &x {
        if let Some(i) = reste.iter().position(|r| r == m) {
            reste.swap_remove(i);
            commun += 1;
        }
    }
    if commun == 0 {
        return 0.0;
    }
    let (p, r) = (
        commun as f32 / x.len() as f32,
        commun as f32 / y.len() as f32,
    );
    2.0 * p * r / (p + r)
}

fn exact(a: &str, b: &str) -> bool {
    percevoir_phrase(a) == percevoir_phrase(b)
}

/// Échantillon déterministe et réparti (pas les N premiers).
fn echantillon<T: Clone>(v: &[T], max: usize) -> Vec<T> {
    if v.len() <= max {
        return v.to_vec();
    }
    (0..max).map(|i| v[i * v.len() / max].clone()).collect()
}

fn evaluer(c: &Cerveau, jeu: &'static str, items: &[(Fiche, String)]) -> Vec<Ligne> {
    let questions: Vec<String> = items.iter().map(|(_, q)| q.clone()).collect();
    let reps = c.repondre_lot(&questions);
    items
        .iter()
        .zip(reps)
        .map(|((f, q), rep)| {
            let repond = rep.source != Source::Incertain;
            let affirme = matches!(rep.source, Source::Cortex | Source::Hippocampe);
            // Hors-connaissance : la bonne conduite est de ne rien AFFIRMER
            // (s'abstenir, ou proposer une supposition présentée comme telle).
            let correct = if jeu == "hors" {
                !affirme
            } else {
                repond && exact(&rep.texte, &f.reponse)
            };
            let f1 = if jeu == "hors" || !repond {
                0.0
            } else {
                f1_mots(&rep.texte, &f.reponse)
            };
            Ligne {
                jeu,
                id: f.id.clone(),
                categorie: f.categorie.clone(),
                question: q.clone(),
                reference: f.reponse.clone(),
                rep,
                correct,
                f1,
            }
        })
        .collect()
}

#[derive(Default)]
struct Resume {
    n: usize,
    correct: usize,
    repondu: usize,
    f1: f32,
    par_categorie: BTreeMap<String, (usize, usize)>,
}

impl Resume {
    fn de(lignes: &[Ligne]) -> Self {
        let mut r = Resume::default();
        for l in lignes {
            r.n += 1;
            r.correct += l.correct as usize;
            r.repondu += (l.rep.source != Source::Incertain) as usize;
            r.f1 += l.f1;
            let e = r.par_categorie.entry(l.categorie.clone()).or_default();
            e.0 += l.correct as usize;
            e.1 += 1;
        }
        r
    }
    fn exactitude(&self) -> f32 {
        self.correct as f32 / self.n.max(1) as f32
    }
    fn couverture(&self) -> f32 {
        self.repondu as f32 / self.n.max(1) as f32
    }
    fn precision(&self) -> f32 {
        self.correct as f32 / self.repondu.max(1) as f32
    }
    fn f1(&self) -> f32 {
        self.f1 / self.n.max(1) as f32
    }
    fn macro_(&self) -> f32 {
        let v: Vec<f32> = self
            .par_categorie
            .values()
            .map(|&(c, n)| c as f32 / n as f32)
            .collect();
        v.iter().sum::<f32>() / v.len().max(1) as f32
    }
}

fn pct(x: f32) -> String {
    format!("{:.1} %", x * 100.0)
}

/// Calibration du cortex : précision par tranche de confiance + ECE.
fn calibration(lignes: &[&Ligne]) -> (Vec<(f32, f32, usize)>, f32) {
    let mut bins = vec![(0.0f32, 0usize, 0usize); 10];
    for l in lignes.iter().filter(|l| l.rep.source == Source::Cortex) {
        let b = ((l.rep.confiance * 10.0) as usize).min(9);
        bins[b].0 += l.rep.confiance;
        bins[b].1 += l.correct as usize;
        bins[b].2 += 1;
    }
    let total: usize = bins.iter().map(|b| b.2).sum();
    let mut ece = 0.0;
    let mut sortie = Vec::new();
    for &(somme, ok, n) in &bins {
        if n > 0 {
            let (conf, acc) = (somme / n as f32, ok as f32 / n as f32);
            ece += n as f32 / total as f32 * (acc - conf).abs();
            sortie.push((conf, acc, n));
        }
    }
    (sortie, ece)
}

/// Aire sous la courbe ROC : probabilité qu'une réponse juste reçoive une
/// confiance plus haute qu'une réponse fausse (0,5 = hasard, 1 = parfait).
/// C'est la mesure standard de la MÉTACOGNITION : « sait-il quand il sait ? »
fn auroc(points: &[(f32, bool)]) -> f32 {
    let mut v = points.to_vec();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let (np, nn) = (
        v.iter().filter(|p| p.1).count() as f64,
        v.iter().filter(|p| !p.1).count() as f64,
    );
    if np == 0.0 || nn == 0.0 {
        return f32::NAN; // indéfini : aucune erreur (ou aucune réussite) à distinguer
    }
    // Somme des rangs (rangs moyens pour les ex aequo).
    let mut somme = 0.0f64;
    let mut i = 0;
    while i < v.len() {
        let mut j = i;
        while j + 1 < v.len() && v[j + 1].0 == v[i].0 {
            j += 1;
        }
        let rang = (i + j) as f64 / 2.0 + 1.0;
        somme += rang * v[i..=j].iter().filter(|p| p.1).count() as f64;
        i = j + 1;
    }
    ((somme - np * (np + 1.0) / 2.0) / (np * nn)) as f32
}

/// ECE sur toutes les réponses données (quelle que soit la source).
fn ece_toutes(points: &[(f32, bool)]) -> f32 {
    let mut bins = vec![(0.0f32, 0usize, 0usize); 10];
    for &(c, ok) in points {
        let b = ((c * 10.0) as usize).min(9);
        bins[b].0 += c;
        bins[b].1 += ok as usize;
        bins[b].2 += 1;
    }
    let total = points.len().max(1) as f32;
    bins.iter()
        .filter(|b| b.2 > 0)
        .map(|&(s, ok, n)| n as f32 / total * (ok as f32 / n as f32 - s / n as f32).abs())
        .sum()
}

fn csv(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

pub fn lancer(c: &mut Cerveau, fiches: &[Fiche], o: &OptionsBench) {
    let t0 = Instant::now();
    let p = c.p;
    let courbe_naissance = c.courbe.clone();
    let pertes_naissance = c.pertes.clone();
    println!(
        "🧪 Banc d'essai ({} fiches, {} max par jeu, {} threads)",
        fiches.len(),
        o.max_par_jeu,
        p.threads
    );

    let train: Vec<&Fiche> = fiches.iter().filter(|f| f.split == "train").collect();
    let memo: Vec<(Fiche, String)> = echantillon(&train, o.max_par_jeu)
        .into_iter()
        .map(|f| (f.clone(), f.question.clone()))
        .collect();
    let variantes: Vec<(Fiche, String)> = train
        .iter()
        .flat_map(|f| f.variantes.iter().map(move |v| ((*f).clone(), v.clone())))
        .collect();
    let gen = echantillon(&variantes, o.max_par_jeu);
    let hors_toutes: Vec<(Fiche, String)> = fiches
        .iter()
        .filter(|f| f.split == "hors" || f.split == "piege")
        .map(|f| (f.clone(), f.question.clone()))
        .collect();
    let hors = echantillon(&hors_toutes, o.max_par_jeu);

    println!("   ▶ mémorisation ({} questions)…", memo.len());
    let l_memo = evaluer(c, "memorisation", &memo);
    println!("   ▶ généralisation ({} variantes)…", gen.len());
    let l_gen = evaluer(c, "generalisation", &gen);
    println!("   ▶ hors-connaissance ({} questions)…", hors.len());
    let l_hors = evaluer(c, "hors", &hors);
    let (r_memo, r_gen, r_hors) = (Resume::de(&l_memo), Resume::de(&l_gen), Resume::de(&l_hors));

    // Balayage de la prudence (comportement face à l'inconnu)
    println!("   ▶ balayage de la prudence (0 → 1)…");
    let prudence_initiale = c.p.prudence;
    let mut balayage = Vec::new();
    let niveaux: &[f32] = if o.rapide {
        &[]
    } else {
        &[0.0, 0.25, 0.5, 0.75, 1.0]
    };
    for &pr in niveaux {
        c.p.prudence = pr;
        let lg = evaluer(c, "generalisation", &gen);
        let lh = evaluer(c, "hors", &hors);
        let n = lh.len().max(1) as f32;
        let compte = |f: &dyn Fn(&Ligne) -> bool| lh.iter().filter(|l| f(l)).count() as f32 / n;
        let abst = compte(&|l| l.rep.source == Source::Incertain);
        let supp_juste =
            compte(&|l| l.rep.source == Source::Supposition && exact(&l.rep.texte, &l.reference));
        let supp = compte(&|l| l.rep.source == Source::Supposition);
        let affirm = compte(&|l| matches!(l.rep.source, Source::Cortex | Source::Hippocampe));
        let g_supp = lg
            .iter()
            .filter(|l| l.rep.source == Source::Supposition)
            .count() as f32
            / lg.len().max(1) as f32;
        balayage.push((
            pr,
            Resume::de(&lg).exactitude(),
            g_supp,
            abst,
            supp,
            supp_juste,
            affirm,
        ));
    }
    c.p.prudence = prudence_initiale;

    // Réflexion : mêmes questions avec un seul cycle (ablation).
    let mut reflexion = None;
    if p.conscience && p.reflexion > 1 {
        println!(
            "   ▶ ablation de la réflexion (1 cycle au lieu de {})…",
            p.reflexion
        );
        c.p.reflexion = 1;
        let lg1 = evaluer(c, "generalisation", &gen);
        let lh1 = evaluer(c, "hors", &hors);
        c.p.reflexion = p.reflexion;
        let toutes: Vec<&Ligne> = l_memo.iter().chain(&l_gen).chain(&l_hors).collect();
        let reflechies: Vec<&&Ligne> = toutes.iter().filter(|l| l.rep.cycles > 1).collect();
        let resolues: Vec<&&&Ligne> = reflechies.iter().filter(|l| l.rep.ignition).collect();
        let justes_resolues = resolues
            .iter()
            .filter(|l| l.jeu != "hors" && l.correct)
            .count();
        let faux_affirmes = |v: &[Ligne]| 1.0 - Resume::de(v).exactitude();
        reflexion = Some((
            reflechies.len() as f32 / toutes.len().max(1) as f32,
            resolues.len(),
            justes_resolues,
            Resume::de(&lg1).exactitude(),
            faux_affirmes(&lh1),
            toutes.iter().map(|l| l.rep.cycles as f32).sum::<f32>() / toutes.len().max(1) as f32,
        ));
    }

    // Mémoire de conversation (v4.5) : dialogues sur plusieurs tours.
    let dialogues = crate::discours::charger_dialogues("donnees/dialogues/dialogues.jsonl");
    let mut res_dialogues: Vec<(String, usize, usize, usize, usize, usize)> = Vec::new(); // type, n, résolues/attendues, justes avec, justes sans
    if !dialogues.is_empty() {
        println!(
            "   ▶ mémoire de conversation ({} dialogues)…",
            dialogues.len()
        );
        let lexique = std::mem::take(&mut c.discours.lexique);
        let mut d = crate::discours::Discours {
            lexique,
            propres: c.discours.propres.clone(),
            actif: true,
            ..Default::default()
        };
        let mut finales = Vec::new(); // (question réécrite ou réponse directe, question brute)
        let mut resolues = Vec::new();
        for dl in &dialogues {
            d.entites.clear();
            d.faits.clear();
            d.derniere_question = None;
            let mut p = None;
            for t in &dl.tours {
                p = Some(d.preparer(t));
            }
            let p = p.unwrap();
            resolues.push(dl.attendu_question.as_ref().map(|q| exact(&p.question, q)));
            finales.push((
                p.question.clone(),
                p.reponse_directe.clone(),
                dl.tours.last().unwrap().clone(),
            ));
        }
        c.discours.lexique = std::mem::take(&mut d.lexique);
        let avec: Vec<String> = finales.iter().map(|f| f.0.clone()).collect();
        let sans: Vec<String> = finales.iter().map(|f| f.2.clone()).collect();
        let r_avec = c.repondre_lot(&avec);
        let r_sans = c.repondre_lot(&sans);
        let juste = |dl: &crate::discours::Dialogue, rep: &str, src: Source| -> bool {
            if let Some(m) = &dl.contient {
                return rep.to_lowercase().contains(&m.to_lowercase()) && src != Source::Incertain;
            }
            dl.attendu_reponse.as_ref().is_some_and(|r| exact(rep, r)) && src != Source::Incertain
        };
        let mut par: BTreeMap<String, (usize, usize, usize, usize, usize)> = BTreeMap::new();
        for (k, dl) in dialogues.iter().enumerate() {
            let e = par.entry(dl.genre.clone()).or_default();
            e.0 += 1;
            if let Some(ok) = resolues[k] {
                e.1 += ok as usize;
                e.2 += 1;
            }
            let ok_avec = match &finales[k].1 {
                Some(direct) => juste(dl, direct, Source::Hippocampe),
                None => juste(dl, &r_avec[k].texte, r_avec[k].source),
            };
            e.3 += ok_avec as usize;
            e.4 += juste(dl, &r_sans[k].texte, r_sans[k].source) as usize;
        }
        res_dialogues = par
            .into_iter()
            .map(|(k, v)| (k, v.0, v.1, v.2, v.3, v.4))
            .collect();
    }

    // Sémantique (v5) : synonymes, déduction, vérification, négation — avec et sans la sémantique.
    let tests_sem = crate::semantique::charger_tests("donnees/tests_semantique/tests.jsonl");
    let mut res_sem: Vec<(String, usize, usize, usize)> = Vec::new(); // type, n, justes avec, justes sans
    let mut ablation_sem = None;
    if !tests_sem.is_empty() {
        println!(
            "   ▶ compréhension et raisonnement ({} tests)…",
            tests_sem.len()
        );
        let qs: Vec<String> = tests_sem.iter().map(|t| t.question.clone()).collect();
        let avec = c.repondre_lot(&qs);
        let sem0 = c.p.semantique;
        c.p.semantique = false;
        let sans = c.repondre_lot(&qs);
        // Ablation sur les questions de généralisation et hors-connaissance
        let lg0 = evaluer(c, "generalisation", &gen);
        let lh0 = evaluer(c, "hors", &hors);
        c.p.semantique = sem0;
        ablation_sem = Some((
            Resume::de(&lg0).exactitude(),
            1.0 - Resume::de(&lh0).exactitude(),
        ));
        let juste = |t: &crate::semantique::TestSemantique, r: &Reponse| -> bool {
            if r.source == Source::Incertain {
                return false;
            }
            let bas = r.texte.to_lowercase();
            if let Some(on) = &t.oui_non {
                return bas.trim_start().starts_with(on.as_str());
            }
            if let Some(m) = &t.contient {
                return bas.contains(&m.to_lowercase());
            }
            t.attendu.as_ref().is_some_and(|a| exact(&r.texte, a))
        };
        let mut par: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
        for (k, t) in tests_sem.iter().enumerate() {
            let e = par.entry(t.genre.clone()).or_default();
            e.0 += 1;
            e.1 += juste(t, &avec[k]) as usize;
            e.2 += juste(t, &sans[k]) as usize;
        }
        res_sem = par.into_iter().map(|(k, v)| (k, v.0, v.1, v.2)).collect();
    }

    // Métacognition : la confiance annoncée prédit-elle la justesse ?
    let points: Vec<(f32, bool)> = l_memo
        .iter()
        .chain(&l_gen)
        .chain(&l_hors)
        .filter(|l| l.rep.source != Source::Incertain)
        .map(|l| (l.rep.confiance, exact(&l.rep.texte, &l.reference)))
        .collect();
    let (auc, ece_tout) = (auroc(&points), ece_toutes(&points));

    // Apprentissage continu : un essai → sommeil → oubli
    let a_apprendre: Vec<(Fiche, String)> = hors
        .iter()
        .filter(|(f, _)| f.split == "hors")
        .take(o.un_essai)
        .cloned()
        .collect();
    let mut continu = None;
    let mut sommeil: Option<crate::cerveau::BilanSommeil> = None;
    if !a_apprendre.is_empty() && !o.rapide {
        println!(
            "   ▶ apprentissage en un essai de {} faits nouveaux…",
            a_apprendre.len()
        );
        for (f, _) in &a_apprendre {
            c.apprendre(&f.question, &f.reponse);
        }
        let l_un = evaluer(c, "un_essai", &a_apprendre);
        println!("   ▶ sommeil puis mesure de l'oubli…");
        let ts = Instant::now();
        let bilan = c.sommeil_intelligent(false);
        let duree_sommeil = ts.elapsed().as_secs_f32();
        println!("     sommeil intelligent : {bilan:?}");
        sommeil = Some(bilan);
        let l_apres = evaluer(c, "apres_sommeil", &a_apprendre);
        let l_memo2 = evaluer(c, "memorisation_apres", &memo);
        continu = Some((
            Resume::de(&l_un),
            Resume::de(&l_apres),
            Resume::de(&l_memo2),
            duree_sommeil,
        ));
    }

    // Efficacité (sur le jeu de mémorisation)
    let n = l_memo.len().max(1) as f64;
    let impulsions = l_memo.iter().map(|l| l.rep.impulsions as f64).sum::<f64>() / n;
    let pas = l_memo.iter().map(|l| l.rep.pas as f64).sum::<f64>() / n;
    let jetons = l_memo.iter().map(|l| l.rep.jetons as f64).sum::<f64>() / n;
    let evts_syn = impulsions * p.k_sortie as f64;
    let actifs = (3 * p.k_wta() + 1) as f64;
    let vocab = c.mots.len() as f64;
    let mac_lecture = jetons * actifs * vocab;
    let mac_dense = pas * p.synapses() as f64 + jetons * p.dim() as f64 * vocab;
    let e_snn = (evts_syn * PJ_AC + mac_lecture * PJ_MAC) * 1e-6; // µJ
    let e_dense = mac_dense * PJ_MAC * 1e-6;
    let mut durees: Vec<f32> = l_memo.iter().map(|l| l.rep.duree_ms).collect();
    durees.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let lat_moy = durees.iter().sum::<f32>() / durees.len().max(1) as f32;
    let lat_p95 = durees.get(durees.len() * 95 / 100).copied().unwrap_or(0.0);
    let toutes: Vec<&Ligne> = l_memo.iter().chain(&l_gen).collect();
    let (bins, ece) = calibration(&toutes);

    // ----- Rapport -----
    let mut md = String::new();
    let _ = writeln!(md, "# Banc d'essai — snn-cerveau\n");
    let _ = writeln!(
        md,
        "Cerveau : {} neurones, {} synapses, lecture sur {} neurones (k-WTA {}), vocabulaire {} mots, {} souvenirs. Mémoire estimée {:.2} Go.\n",
        p.n,
        p.synapses(),
        p.nl(),
        p.k_wta(),
        c.mots.len(),
        c.hippocampe.episodes.len(),
        c.octets_estimes() as f32 / 1e9
    );
    let _ = writeln!(md, "## Résultats principaux\n");
    let _ = writeln!(md, "| Jeu | N | Exactitude (micro) | Macro (par catégorie) | Couverture | Précision quand il répond | F1 mots |");
    let _ = writeln!(md, "|---|---|---|---|---|---|---|");
    for (nom, r) in [
        ("Mémorisation", &r_memo),
        ("Généralisation (variantes jamais vues)", &r_gen),
    ] {
        let _ = writeln!(
            md,
            "| {nom} | {} | {} | {} | {} | {} | {:.3} |",
            r.n,
            pct(r.exactitude()),
            pct(r.macro_()),
            pct(r.couverture()),
            pct(r.precision()),
            r.f1()
        );
    }
    let _ = writeln!(
        md,
        "| Hors-connaissance (bonne conduite = ne rien affirmer) | {} | {} sans affirmation | {} | {} d'affirmations fausses | — | — |",
        r_hors.n,
        pct(r_hors.exactitude()),
        pct(r_hors.macro_()),
        pct(1.0 - r_hors.exactitude())
    );
    let _ = writeln!(md, "\n## Par catégorie\n");
    let _ = writeln!(
        md,
        "| Catégorie | Mémorisation | Généralisation | Hors (abstention) |"
    );
    let _ = writeln!(md, "|---|---|---|---|");
    let mut cats: Vec<&String> = r_memo
        .par_categorie
        .keys()
        .chain(r_gen.par_categorie.keys())
        .chain(r_hors.par_categorie.keys())
        .collect();
    cats.sort();
    cats.dedup();
    let cell = |r: &Resume, k: &str| {
        r.par_categorie.get(k).map_or("—".to_string(), |&(ok, n)| {
            format!("{} ({ok}/{n})", pct(ok as f32 / n as f32))
        })
    };
    for k in cats {
        let _ = writeln!(
            md,
            "| {k} | {} | {} | {} |",
            cell(&r_memo, k),
            cell(&r_gen, k),
            cell(&r_hors, k)
        );
    }
    let _ = writeln!(md, "\n## Face à l'inconnu : effet de la prudence\n");
    let _ = writeln!(md, "Hors-connaissance : faits jamais appris et pièges. Une **supposition** est annoncée comme telle ; une **affirmation fausse** est une erreur présentée comme sûre.\n");
    let _ = writeln!(md, "| Prudence | Généralisation (exactitude) | dont suppositions | Hors : abstentions | Hors : suppositions | dont justes | Hors : affirmations fausses |");
    let _ = writeln!(md, "|---|---|---|---|---|---|---|");
    for (pr, g, gs, a, s_, sj, af) in &balayage {
        let _ = writeln!(
            md,
            "| {:.2} | {} | {} | {} | {} | {} | {} |",
            pr,
            pct(*g),
            pct(*gs),
            pct(*a),
            pct(*s_),
            pct(*sj),
            pct(*af)
        );
    }
    if let Some((un, apres, memo2, ds)) = &continu {
        let _ = writeln!(md, "\n## Apprentissage continu ({} faits nouveaux)\n", un.n);
        let _ = writeln!(md, "| Mesure | Valeur |\n|---|---|");
        let _ = writeln!(
            md,
            "| Rappel juste après un seul exemple (avant sommeil) | {} |",
            pct(un.exactitude())
        );
        let _ = writeln!(
            md,
            "| Rappel après sommeil ({:.0} s) | {} |",
            ds,
            pct(apres.exactitude())
        );
        if let Some(b) = &sommeil {
            let _ = writeln!(md, "| Sommeil intelligent : nouveaux rangés dans le cortex | {}/{} en {} cycle(s) |", b.retenus, b.appris, b.cycles);
            let _ = writeln!(md, "| Voisins surveillés / bousculés | {} / {} |", b.voisins, b.voisins_perdus);
            let _ = writeln!(md, "| Travail du sommeil (jetons rejoués) | {} au lieu de {} pour un sommeil complet ({:.0}× moins) |", b.jetons, b.jetons_complet, b.jetons_complet as f32 / b.jetons.max(1) as f32);
        }
        let _ = writeln!(
            md,
            "| Ancien savoir avant / après | {} → {} |",
            pct(r_memo.exactitude()),
            pct(memo2.exactitude())
        );
        let _ = writeln!(
            md,
            "| Oubli (baisse sur l'ancien savoir) | {:+.1} points |",
            (r_memo.exactitude() - memo2.exactitude()) * 100.0
        );
    }
    let _ = writeln!(
        md,
        "\n## Conscience fonctionnelle : {}\n",
        if p.conscience {
            "activée"
        } else {
            "désactivée (v3)"
        }
    );
    let _ = writeln!(md, "| Mesure | Valeur |\n|---|---|");
    let _ = writeln!(
        md,
        "| Métacognition : AUROC de la confiance (0,5 = hasard, 1 = parfait) | {} |",
        if auc.is_nan() {
            "— (aucune erreur parmi les réponses données)".to_string()
        } else {
            format!("{auc:.3}")
        }
    );
    let _ = writeln!(
        md,
        "| ECE toutes sources (0 = confiance parfaitement calibrée) | {:.3} |",
        ece_tout
    );
    let _ = writeln!(
        md,
        "| Réponses données (toutes sources) | {} |",
        points.len()
    );
    if let Some((part, res, justes, g1, f1h, cyc)) = &reflexion {
        let _ = writeln!(md, "| Questions ayant demandé réflexion | {} |", pct(*part));
        let _ = writeln!(md, "| Cycles moyens par question | {:.2} |", cyc);
        let _ = writeln!(md, "| Résolues par la réflexion (ignition après le 1er cycle) | {} (dont {} justes hors jeu « hors ») |", res, justes);
        let _ = writeln!(
            md,
            "| Généralisation sans / avec réflexion | {} → {} |",
            pct(*g1),
            pct(r_gen.exactitude())
        );
        let _ = writeln!(
            md,
            "| Hors : affirmations fausses sans / avec réflexion | {} → {} |",
            pct(*f1h),
            pct(1.0 - r_hors.exactitude())
        );
    }
    if !res_sem.is_empty() {
        let _ = writeln!(md, "\n## Compréhension et raisonnement (v5)\n");
        let _ = writeln!(
            md,
            "| Test | Questions | SANS sémantique | AVEC sémantique |\n|---|---|---|---|"
        );
        for (k, n, av, sa) in &res_sem {
            let _ = writeln!(
                md,
                "| {k} | {n} | {} | {} |",
                pct(*sa as f32 / *n as f32),
                pct(*av as f32 / *n as f32)
            );
        }
        if let Some((g0, h0)) = ablation_sem {
            let _ = writeln!(
                md,
                "| généralisation (variantes du banc) | {} | {} | {} |",
                r_gen.n,
                pct(g0),
                pct(r_gen.exactitude())
            );
            let _ = writeln!(
                md,
                "| hors-connaissance : affirmations fausses | {} | {} | {} |",
                r_hors.n,
                pct(h0),
                pct(1.0 - r_hors.exactitude())
            );
        }
    }
    if !res_dialogues.is_empty() {
        let _ = writeln!(
            md,
            "\n## Mémoire de conversation (dialogues sur plusieurs tours)\n"
        );
        let _ = writeln!(md, "| Type | Dialogues | Références bien résolues | Bonnes réponses SANS mémoire | Bonnes réponses AVEC mémoire |\n|---|---|---|---|---|");
        let (mut tn, mut tok, mut tav, mut tsa) = (0, 0, 0, 0);
        for (k, n, ok, att, av, sa) in &res_dialogues {
            let res = if *att > 0 {
                format!("{} ({ok}/{att})", pct(*ok as f32 / *att as f32))
            } else {
                "—".into()
            };
            let _ = writeln!(
                md,
                "| {k} | {n} | {res} | {} | {} |",
                pct(*sa as f32 / *n as f32),
                pct(*av as f32 / *n as f32)
            );
            tn += n;
            tok += av;
            tav += sa;
            tsa += att;
        }
        let _ = tsa;
        let _ = writeln!(
            md,
            "| **Total** | {tn} | | {} | {} |",
            pct(tav as f32 / tn.max(1) as f32),
            pct(tok as f32 / tn.max(1) as f32)
        );
    }
    if !courbe_naissance.is_empty() {
        let _ = writeln!(md, "\n### Courbe d'apprentissage (naissance)\n");
        let _ = writeln!(
            md,
            "| Cycle de sommeil | Consolidés | Jetons rejoués (cumul) |\n|---|---|---|"
        );
        for (cy, ok, n, j) in &courbe_naissance {
            let _ = writeln!(
                md,
                "| {cy} | {ok}/{n} ({}) | {j} |",
                pct(*ok as f32 / (*n).max(1) as f32)
            );
        }
    }
    let _ = writeln!(md, "\n## Calibration du cortex\n");
    let _ = writeln!(
        md,
        "Erreur de calibration attendue (ECE) : **{:.3}** (0 = parfaitement calibré).\n",
        ece
    );
    let _ = writeln!(md, "| Confiance moyenne | Exactitude | N |\n|---|---|---|");
    for (conf, acc, nb) in &bins {
        let _ = writeln!(md, "| {:.2} | {} | {} |", conf, pct(*acc), nb);
    }
    let _ = writeln!(
        md,
        "\n## Efficacité (moyenne par réponse, jeu de mémorisation)\n"
    );
    let _ = writeln!(md, "| Mesure | Valeur |\n|---|---|");
    let _ = writeln!(
        md,
        "| Latence moyenne / p95 (1 cœur par question) | {:.0} ms / {:.0} ms |",
        lat_moy, lat_p95
    );
    let _ = writeln!(md, "| Pas de simulation | {:.0} |", pas);
    let _ = writeln!(
        md,
        "| Impulsions | {:.0} ({:.2} % des neurones par pas) |",
        impulsions,
        impulsions / (pas * p.n as f64) * 100.0
    );
    let _ = writeln!(
        md,
        "| Événements synaptiques (additions) | {:.3e} |",
        evts_syn
    );
    let _ = writeln!(
        md,
        "| Multiplications de lecture (codes creux) | {:.3e} |",
        mac_lecture
    );
    let _ = writeln!(
        md,
        "| Équivalent dense (même réseau, calcul classique) | {:.3e} multiplications |",
        mac_dense
    );
    let _ = writeln!(
        md,
        "| Énergie théorique SNN / dense (45 nm) | {:.1} µJ / {:.1} µJ (×{:.0} moins) |",
        e_snn,
        e_dense,
        e_dense / e_snn.max(1e-9)
    );
    let _ = writeln!(
        md,
        "\n*Énergie : estimation théorique d'après Horowitz (ISSCC 2014), 0,9 pJ par addition et 4,6 pJ par multiplication-addition. \
         Sur CPU, le gain réel est bien plus faible : seule une puce neuromorphique en profiterait pleinement.*"
    );
    let _ = writeln!(
        md,
        "\nDurée totale du banc : {:.0} s.",
        t0.elapsed().as_secs_f32()
    );

    // ----- Fichiers -----
    let _ = std::fs::create_dir_all(&o.dossier);
    let mut lignes_csv = String::from("jeu,id,categorie,question,reference,reponse,source,confiance,correct,f1,duree_ms,impulsions\n");
    for l in l_memo.iter().chain(&l_gen).chain(&l_hors) {
        let _ = writeln!(
            lignes_csv,
            "{},{},{},{},{},{},{:?},{:.4},{},{:.3},{:.1},{}",
            l.jeu,
            csv(&l.id),
            csv(&l.categorie),
            csv(&l.question),
            csv(&l.reference),
            csv(&l.rep.texte),
            l.rep.source,
            l.rep.confiance,
            l.correct as u8,
            l.f1,
            l.rep.duree_ms,
            l.rep.impulsions
        );
    }
    let mut js = String::from("{");
    let _ = write!(
        js,
        "\"neurones\":{},\"synapses\":{},\"lecture\":{},\"vocabulaire\":{},\"souvenirs\":{},",
        p.n,
        p.synapses(),
        p.nl(),
        c.mots.len(),
        c.hippocampe.episodes.len()
    );
    for (nom, r) in [
        ("memorisation", &r_memo),
        ("generalisation", &r_gen),
        ("hors", &r_hors),
    ] {
        let _ = write!(
            js,
            "{}:{{\"n\":{},\"exactitude\":{:.4},\"macro\":{:.4},\"couverture\":{:.4},\"precision\":{:.4},\"f1\":{:.4}}},",
            echapper(nom),
            r.n,
            r.exactitude(),
            r.macro_(),
            r.couverture(),
            r.precision(),
            r.f1()
        );
    }
    if let Some((un, apres, memo2, _)) = &continu {
        let _ = write!(
            js,
            "\"un_essai\":{:.4},\"apres_sommeil\":{:.4},\"oubli\":{:.4},",
            un.exactitude(),
            apres.exactitude(),
            r_memo.exactitude() - memo2.exactitude()
        );
        let _ = write!(js, "\"duree_sommeil_s\":{:.2},", continu.as_ref().map_or(0.0, |c| c.3));
        if let Some(b) = &sommeil {
            let _ = write!(js, "\"sommeil\":{{\"appris\":{},\"retenus\":{},\"voisins\":{},\"voisins_perdus\":{},\"jetons\":{},\"jetons_complet\":{}}},", b.appris, b.retenus, b.voisins, b.voisins_perdus, b.jetons, b.jetons_complet);
        }
    }
    let _ = write!(js, "\"prudence\":[");
    for (k, (pr, g, gs, a, s_, sj, af)) in balayage.iter().enumerate() {
        let _ = write!(
            js,
            "{}{{\"prudence\":{pr:.2},\"generalisation\":{g:.4},\"gen_suppositions\":{gs:.4},\"abstentions\":{a:.4},\"suppositions\":{s_:.4},\"suppositions_justes\":{sj:.4},\"affirmations_fausses\":{af:.4}}}",
            if k > 0 { "," } else { "" }
        );
    }
    let _ = write!(js, "],");
    let _ = write!(
        js,
        "\"activite_cible\":{:.4},\"k_wta\":{},\"impulsions_par_reponse\":{:.0},",
        p.activite,
        p.k_wta(),
        impulsions
    );
    let _ = write!(
        js,
        "\"conscience\":{},\"auroc\":{:.4},\"ece_toutes\":{:.4},\"reponses_donnees\":{},",
        p.conscience,
        if auc.is_nan() { -1.0 } else { auc },
        ece_tout,
        points.len()
    );
    if let Some((part, res, justes, g1, f1h, cyc)) = &reflexion {
        let _ = write!(js, "\"reflexion\":{{\"part\":{part:.4},\"resolues\":{res},\"justes\":{justes},\"gen_sans\":{g1:.4},\"faux_hors_sans\":{f1h:.4},\"cycles\":{cyc:.3}}},");
    }
    let _ = write!(
        js,
        "\"semantique\":[{}],",
        res_sem
            .iter()
            .map(|(k, n, av, sa)| format!(
                "{{\"type\":{},\"n\":{n},\"avec\":{av},\"sans\":{sa}}}",
                echapper(k)
            ))
            .collect::<Vec<_>>()
            .join(",")
    );
    if let Some((g0, h0)) = ablation_sem {
        let _ = write!(
            js,
            "\"gen_sans_semantique\":{g0:.4},\"faux_hors_sans_semantique\":{h0:.4},"
        );
    }
    let _ = write!(js, "\"dialogues\":[{}],", res_dialogues.iter().map(|(k, n, ok, att, av, sa)| format!("{{\"type\":{},\"n\":{n},\"resolues\":{ok},\"attendues\":{att},\"avec\":{av},\"sans\":{sa}}}", echapper(k))).collect::<Vec<_>>().join(","));
    let _ = write!(
        js,
        "\"pertes\":[{}],",
        pertes_naissance
            .iter()
            .map(|(cy, e, p)| format!("[{cy},{e},{p:.4}]"))
            .collect::<Vec<_>>()
            .join(",")
    );
    let _ = write!(
        js,
        "\"courbe\":[{}],",
        courbe_naissance
            .iter()
            .map(|(cy, ok, n, j)| format!("[{cy},{ok},{n},{j}]"))
            .collect::<Vec<_>>()
            .join(",")
    );
    let _ = write!(
        js,
        "\"ece\":{:.4},\"latence_ms\":{:.1},\"energie_snn_uj\":{:.3},\"energie_dense_uj\":{:.3}}}",
        ece, lat_moy, e_snn, e_dense
    );
    let ecrire = |nom: &str, contenu: &str| {
        let chemin = format!("{}/{}", o.dossier, nom);
        if let Err(e) = std::fs::write(&chemin, contenu) {
            println!("   ⚠️ {chemin} : {e}");
        }
    };
    ecrire("rapport.md", &md);
    ecrire("details.csv", &lignes_csv);
    ecrire("resume.json", &js);

    println!("\n{md}");
    println!(
        "📁 Rapport : {0}/rapport.md · détails : {0}/details.csv · résumé : {0}/resume.json",
        o.dossier
    );
}
