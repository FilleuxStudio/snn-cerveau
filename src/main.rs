mod cerveau;
mod cortex;
mod hippocampe;
mod params;
mod reseau;
mod rng;
mod sauvegarde;
mod tokeniseur;

use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::Instant;

use cerveau::{Cerveau, Source, SOMMEIL_AUTO};
use params::Params;

const FICHIER: &str = "cerveau.snn";
const DOSSIER: &str = "donnees";

fn charger_paires(chemin: &str) -> Vec<(String, String)> {
    std::fs::read_to_string(chemin)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once(" = "))
        .map(|(q, r)| (q.trim().to_string(), r.trim().to_string()))
        .collect()
}

fn toutes_les_donnees() -> Vec<(String, String)> {
    let mut fichiers: Vec<_> = std::fs::read_dir(DOSSIER)
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect())
        .unwrap_or_default();
    fichiers.sort();
    let mut paires = Vec::new();
    for f in fichiers {
        let p = charger_paires(&f.to_string_lossy());
        println!("   📄 {} : {} paires", f.display(), p.len());
        paires.extend(p);
    }
    paires
}

struct Options {
    p: Params,
    reinit: bool,
    epoques: usize,
    eval: bool,
}

fn lire_options() -> Options {
    let mut o = Options { p: Params::default(), reinit: false, epoques: 8, eval: false };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let val = |i: usize| args.get(i + 1).and_then(|v| v.replace('_', "").parse::<usize>().ok());
        match args[i].as_str() {
            "--reinit" => o.reinit = true,
            "--eval" => o.eval = true,
            "--neurones" => { o.p.n = val(i).expect("--neurones N"); i += 1; }
            "--synapses" => { o.p.k_sortie = val(i).expect("--synapses K (par neurone)"); i += 1; }
            "--threads" => { o.p.threads = val(i).expect("--threads T"); i += 1; }
            "--epoques" => { o.epoques = val(i).expect("--epoques E"); i += 1; }
            "--graine" => { o.p.graine = val(i).expect("--graine G") as u64; i += 1; }
            a => println!("option inconnue ignorée : {a}"),
        }
        i += 1;
    }
    o
}

fn estimation_memoire(p: &Params, vocab: usize, jetons: usize) -> f32 {
    let synapses = p.synapses() as f32 * 8.0;
    let cortex = p.dim() as f32 * (vocab.div_ceil(256) * 256) as f32 * 4.0;
    let caches = jetons as f32 * (2 * p.k_wta() + p.k_wta() + 1) as f32 * 8.0;
    (synapses + cortex + caches) / 1e9
}

fn naissance(o: &Options) -> Cerveau {
    let p = o.p;
    println!("🧠 Naissance d'un cerveau à impulsions : {} neurones, {} synapses, {} threads", p.n, p.synapses(), p.threads);
    let paires = toutes_les_donnees();
    let t = Instant::now();
    let mut c = Cerveau::nouveau(p);
    println!("   🔗 tissu câblé en {:.1} s", t.elapsed().as_secs_f32());
    let phrases: Vec<String> = paires.iter().flat_map(|(q, r)| [q.clone(), r.clone()]).collect();
    c.maturer(&phrases, 40, true);
    for (q, r) in &paires {
        c.memoriser(q, r);
    }
    let jetons: usize = c.hippocampe.episodes.iter().map(|e| e.reponse.len() + 1).sum();
    println!(
        "   📚 {} souvenirs, {} mots de vocabulaire, {} jetons — mémoire estimée ≈ {:.1} Go",
        c.hippocampe.episodes.len(),
        c.mots.len(),
        jetons,
        estimation_memoire(&p, c.mots.len(), jetons)
    );
    c.dormir(o.epoques, 5, true);
    println!("   ✅ prêt en {:.0} s", t.elapsed().as_secs_f32());
    sauver(&c);
    c
}

fn sauver(c: &Cerveau) {
    let t = Instant::now();
    match c.sauver(FICHIER) {
        Ok(_) => {
            let taille = std::fs::metadata(FICHIER).map(|m| m.len()).unwrap_or(0) as f32 / 1e6;
            println!("💾 sauvegardé dans {FICHIER} ({taille:.0} Mo, {:.1} s)", t.elapsed().as_secs_f32());
        }
        Err(e) => println!("⚠️ sauvegarde impossible : {e}"),
    }
}

fn afficher_aide() {
    println!(
        "Commandes :
  (texte libre)          poser une question
  /apprendre Q = R       apprendre une nouvelle réponse
  /corriger R            corriger ma dernière réponse
  /bien                  confirmer ma dernière réponse
  /dormir                consolider la mémoire (rejeu)
  /lire fichier.txt      apprendre un fichier « question = réponse »
  /quiz N                me tester sur N souvenirs au hasard
  /stats                 état du cerveau
  /sauver                sauvegarder
  /quitter               sauvegarder et quitter"
    );
}

fn afficher_stats(c: &Cerveau) {
    let ep = &c.hippocampe.episodes;
    let conso = ep.iter().filter(|e| e.consolide).count();
    println!("📊 Neurones : {} | synapses : {} ({:.2} Go)", c.p.n, c.p.synapses(), c.p.synapses() as f32 * 8.0 / 1e9);
    println!("   Code creux lu : {} neurones actifs sur {} (k-WTA ×3 traces)", c.p.k_wta(), c.p.n);
    println!("   Vocabulaire : {} mots | cortex : {:.2} Go réservés", c.mots.len(), c.cortex.octets() as f32 / 1e9);
    println!("   Cache des états : {:.2} Go", c.octets_caches() as f32 / 1e9);
    println!("   Souvenirs : {} (dont {} consolidés dans le cortex)", ep.len(), conso);
    println!("   Activité : {:.1} % des neurones par pas de temps", c.activite * 100.0);
    println!("   Nouveaux souvenirs depuis le dernier sommeil : {}", c.nouveaux);
}

fn sommeil_si_besoin(c: &mut Cerveau) {
    if c.nouveaux >= SOMMEIL_AUTO {
        println!("   😴 {} nouveaux souvenirs : petite sieste de consolidation...", c.nouveaux);
        let t = Instant::now();
        let (ok, n) = c.dormir(4, 2, false);
        println!("   😊 réveillé ({:.1} s) : {}/{} souvenirs consolidés", t.elapsed().as_secs_f32(), ok, n);
    }
}

fn afficher_reponse(rep: &cerveau::Reponse, ms: f32) {
    if std::env::var("SNN_DEBUG").is_ok() {
        if let Some((q, s)) = &rep.plus_proche {
            println!("      [debug] souvenir le plus proche : « {q} » ({s:.3})");
        }
    }
    match rep.source {
        Source::Cortex => println!("snn > {}   [cortex {:.0} %, {:.0} ms]", rep.texte, rep.confiance * 100.0, ms),
        Source::Hippocampe => println!("snn > {}   [souvenir de « {} » {:.2}, {:.0} ms]", rep.texte, rep.souvenir.as_deref().unwrap_or(""), rep.confiance, ms),
        Source::Incertain => {
            let mut msg = String::from("snn > 🤔 ");
            if !rep.inconnus.is_empty() {
                msg += &format!("Je ne connais pas encore « {} ». ", rep.inconnus.join(", "));
            }
            if rep.texte.is_empty() || (rep.souvenir.is_none() && rep.confiance < 0.15) {
                msg += "Je ne sais pas répondre.";
            } else if let Some(q) = &rep.souvenir {
                msg += &format!("Ça me rappelle « {q} » → « {} ».", rep.texte);
            } else {
                msg += &format!("Ma meilleure idée : « {} ».", rep.texte);
            }
            msg += " Apprends-moi avec /corriger <réponse> (ou /bien si c'est juste).";
            println!("{msg}");
        }
    }
}

fn main() {
    let o = lire_options();
    let mut c = if !o.reinit && Path::new(FICHIER).exists() {
        let t = Instant::now();
        match Cerveau::charger(FICHIER, o.p.threads) {
            Ok(c) => {
                println!(
                    "🧠 Cerveau rechargé ({} neurones, {} synapses, {} souvenirs) en {:.1} s.",
                    c.p.n,
                    c.p.synapses(),
                    c.hippocampe.episodes.len(),
                    t.elapsed().as_secs_f32()
                );
                if o.p.n != Params::default().n || o.p.k_sortie != Params::default().k_sortie {
                    println!("   (les options de taille ne s'appliquent qu'avec --reinit)");
                }
                c
            }
            Err(e) => {
                println!("⚠️ Lecture de {FICHIER} impossible ({e}), nouveau cerveau.");
                naissance(&o)
            }
        }
    } else {
        naissance(&o)
    };

    if o.eval {
        let t = Instant::now();
        let (ok, n) = c.evaluer();
        println!("🧪 Évaluation : {ok}/{n} souvenirs restitués à l'identique ({:.1} s)", t.elapsed().as_secs_f32());
        for l in c.non_consolides() {
            println!("   ✗ {l}");
        }
        return;
    }

    println!("Parle-moi ! (/aide pour les commandes)\n");
    let stdin = io::stdin();
    let (mut der_q, mut der_r): (Option<String>, Option<String>) = (None, None);

    loop {
        print!("toi > ");
        io::stdout().flush().ok();
        let mut ligne = String::new();
        if stdin.lock().read_line(&mut ligne).unwrap_or(0) == 0 {
            break;
        }
        let ligne = ligne.trim();
        if ligne.is_empty() {
            continue;
        }
        if let Some(cmd) = ligne.strip_prefix('/') {
            let (nom, reste) = cmd.split_once(' ').unwrap_or((cmd, ""));
            let reste = reste.trim();
            match nom {
                "aide" | "help" => afficher_aide(),
                "quitter" | "q" => break,
                "stats" => afficher_stats(&c),
                "sauver" => sauver(&c),
                "dormir" => {
                    let t = Instant::now();
                    let (ok, n) = c.dormir(8, 3, true);
                    println!("😊 réveillé ({:.1} s) : {}/{} souvenirs consolidés", t.elapsed().as_secs_f32(), ok, n);
                }
                "apprendre" => match reste.split_once('=') {
                    Some((q, r)) if !q.trim().is_empty() && !r.trim().is_empty() => {
                        let nouveau = c.apprendre(q.trim(), r.trim());
                        println!(
                            "snn > {} (souvenir n° {})",
                            if nouveau { "Compris, je retiens !" } else { "D'accord, je mets à jour." },
                            c.hippocampe.episodes.len()
                        );
                        sommeil_si_besoin(&mut c);
                    }
                    _ => println!("Usage : /apprendre question = réponse"),
                },
                "corriger" => match (&der_q, reste.is_empty()) {
                    (Some(q), false) => {
                        let q = q.clone();
                        c.apprendre(&q, reste);
                        println!("snn > Merci, je retiens : « {q} » → « {reste} »");
                        sommeil_si_besoin(&mut c);
                    }
                    (None, _) => println!("Pose-moi d'abord une question."),
                    (_, true) => println!("Usage : /corriger bonne réponse"),
                },
                "bien" => match (&der_q, &der_r) {
                    (Some(q), Some(r)) => {
                        let (q, r) = (q.clone(), r.clone());
                        c.apprendre(&q, &r);
                        println!("snn > 😊 Merci, je renforce cette réponse.");
                        sommeil_si_besoin(&mut c);
                    }
                    _ => println!("Pose-moi d'abord une question."),
                },
                "lire" => {
                    let paires = charger_paires(reste);
                    if paires.is_empty() {
                        println!("Rien à lire dans « {reste} » (format : question = réponse).");
                    } else {
                        let nouveaux = paires.iter().filter(|(q, r)| c.memoriser(q, r).1).count();
                        println!("📖 {} lignes, {} nouveaux souvenirs. Je dors pour consolider...", paires.len(), nouveaux);
                        let (ok, n) = c.dormir(8, 3, true);
                        println!("😊 {ok}/{n} souvenirs consolidés");
                    }
                }
                "quiz" => {
                    let n = reste.parse::<usize>().unwrap_or(5).min(c.hippocampe.episodes.len());
                    let total = c.hippocampe.episodes.len();
                    for k in 0..n {
                        let i = (k * 7919 + total / 3) % total;
                        let q = c.hippocampe.episodes[i].question.clone();
                        println!("toi > {q}");
                        let t = Instant::now();
                        let rep = c.repondre(&q);
                        afficher_reponse(&rep, t.elapsed().as_secs_f32() * 1000.0);
                    }
                }
                _ => println!("Commande inconnue. /aide pour la liste."),
            }
            continue;
        }
        let t = Instant::now();
        let rep = c.repondre(ligne);
        afficher_reponse(&rep, t.elapsed().as_secs_f32() * 1000.0);
        der_q = Some(ligne.to_string());
        der_r = Some(rep.texte);
    }
    sauver(&c);
    println!("À bientôt !");
}
