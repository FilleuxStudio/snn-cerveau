mod analogie;
mod bench;
mod cerveau;
mod conscience;
mod cortex;
mod discours;
mod donnees;
mod hippocampe;
mod json;
mod lecture;
mod params;
mod reseau;
mod rng;
mod sauvegarde;
mod semantique;
mod tokeniseur;

use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::Instant;

use cerveau::{Cerveau, Source, FATIGUE_FORTE, SEUIL_FATIGUE};
use params::Params;

const FICHIER: &str = "cerveau.snn";
const DOSSIER: &str = "donnees";

struct Options {
    p: Params,
    reinit: bool,
    epoques: usize,
    eval: bool,
    bench: bool,
    bench_max: usize,
    bench_rapide: bool,
    lecture_explicite: bool,
    sans_discours: bool,
}

fn lire_options() -> Options {
    let mut o = Options {
        p: Params::default(),
        reinit: false,
        epoques: 8,
        eval: false,
        bench: false,
        bench_max: 600,
        bench_rapide: false,
        lecture_explicite: false,
        sans_discours: false,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let val = |i: usize| {
            args.get(i + 1)
                .and_then(|v| v.replace('_', "").parse::<usize>().ok())
        };
        match args[i].as_str() {
            "--reinit" => o.reinit = true,
            "--eval" => o.eval = true,
            "--bench" => o.bench = true,
            "--bench-rapide" => {
                o.bench = true;
                o.bench_rapide = true;
            }
            "--k-adaptatif" => o.p.k_adaptatif = true,
            "--bench-max" => {
                o.bench_max = val(i).expect("--bench-max N");
                i += 1;
            }
            "--activite" => {
                let a: f32 = args
                    .get(i + 1)
                    .and_then(|v| v.replace(',', ".").trim_end_matches('%').parse().ok())
                    .expect("--activite PCT");
                o.p.activite = (if a > 1.0 { a / 100.0 } else { a }).clamp(0.005, 0.2);
                i += 1;
            }
            "--prudence" => {
                o.p.prudence = args
                    .get(i + 1)
                    .and_then(|v| v.replace(',', ".").parse::<f32>().ok())
                    .expect("--prudence 0..1")
                    .clamp(0.0, 1.0);
                i += 1;
            }
            "--lecture" => {
                o.p.n_lecture = val(i).expect("--lecture N");
                o.lecture_explicite = true;
                i += 1;
            }
            "--ram" => {
                o.p.ram_max_go = args
                    .get(i + 1)
                    .and_then(|v| v.replace(',', ".").parse().ok())
                    .expect("--ram GO");
                i += 1;
            }
            "--neurones" => {
                o.p.n = val(i).expect("--neurones N");
                i += 1;
            }
            "--synapses" => {
                o.p.k_sortie = val(i).expect("--synapses K (par neurone)");
                i += 1;
            }
            "--threads" => {
                o.p.threads = val(i).expect("--threads T");
                i += 1;
            }
            "--epoques" => {
                o.epoques = val(i).expect("--epoques E");
                i += 1;
            }
            "--graine" => {
                o.p.graine = val(i).expect("--graine G") as u64;
                i += 1;
            }
            "--sans-conscience" => o.p.conscience = false,
            "--sans-discours" => o.sans_discours = true,
            "--sans-semantique" => o.p.semantique = false,
            "--reflexion" => {
                o.p.reflexion = val(i).expect("--reflexion K").max(1);
                i += 1;
            }
            "--auto-eval" => {
                o.p.auto_eval = val(i).expect("--auto-eval N");
                i += 1;
            }
            a => println!("option inconnue ignorée : {a}"),
        }
        i += 1;
    }
    o
}

fn estimation_memoire(p: &Params, vocab: usize, jetons: usize) -> f32 {
    let cortex = vocab.div_ceil(256) * p.octets_par_bloc();
    let caches = jetons * (3 * p.k_wta() + 1) * 4; // cache compact (v5) : 4 octets par entrée
    (p.octets_tissu() + cortex + caches) as f32 / 1e9
}

/// Ajuste la population de lecture pour que la naissance tienne dans le budget RAM.
/// Le cache des états du tissu (∝ jetons × k) est le poste qui grossit avec les données.
fn ajuster_au_budget(o: &Options, fiches: &[donnees::Fiche]) -> Params {
    let mut p = o.p;
    if p.dim() >= cerveau::DIM_MAX {
        let max = (cerveau::DIM_MAX - 2) / 3;
        println!("   ⚠️ lecture limitée à {max} neurones (format compact du cache)");
        p.n_lecture = max;
    }
    let jetons: usize = fiches
        .iter()
        .map(|f| tokeniseur::decouper(&f.reponse).len() + 1)
        .sum();
    let mut vocab = std::collections::HashSet::new();
    for f in fiches {
        for m in tokeniseur::decouper(&f.reponse) {
            vocab.insert(m);
        }
    }
    let avant = estimation_memoire(&p, vocab.len(), jetons);
    if avant <= p.ram_max_go * 0.95 {
        return p;
    }
    if o.lecture_explicite {
        println!("   ⚠️ mémoire estimée {avant:.1} Go > budget {:.1} Go : la naissance risque de déborder (--lecture imposé).", p.ram_max_go);
        return p;
    }
    let nl0 = p.nl();
    while p.n_lecture > 2_000 && estimation_memoire(&p, vocab.len(), jetons) > p.ram_max_go * 0.95 {
        p.n_lecture = p.nl() * 9 / 10 / 500 * 500;
    }
    println!(
        "   ⚖️ {jetons} jetons à apprendre : lecture réduite de {nl0} à {} neurones pour tenir dans {:.1} Go ({avant:.1} → {:.1} Go estimés).",
        p.nl(),
        p.ram_max_go,
        estimation_memoire(&p, vocab.len(), jetons)
    );
    println!(
        "      (pour garder {nl0} neurones de lecture : --ram {:.0} ou --lecture {nl0})",
        avant.ceil() + 1.0
    );
    p
}

fn naissance(o: &Options) -> Cerveau {
    let fiches: Vec<donnees::Fiche> = donnees::charger_dossier(DOSSIER, false)
        .into_iter()
        .filter(|f| f.split == "train")
        .collect();
    let p = ajuster_au_budget(o, &fiches);
    println!(
        "🧠 Naissance d'un cerveau à impulsions : {} neurones, {} synapses, lecture sur {} neurones (k = {}{}), activité cible {:.1} %, {} threads, budget {:.1} Go{}",
        p.n,
        p.synapses(),
        p.nl(),
        p.k_wta(),
        if p.k_adaptatif { ", adaptatif" } else { "" },
        p.activite * 100.0,
        p.threads,
        p.ram_max_go,
        if p.conscience { format!(", conscience activée (réflexion ≤ {} cycles)", p.reflexion) } else { ", sans conscience (v3)".into() }
    );
    let _ = donnees::charger_dossier(DOSSIER, true); // affiche le détail par fichier
    let t = Instant::now();
    let mut c = Cerveau::nouveau(p);
    println!(
        "   🔗 tissu câblé en {:.1} s ({:.2} Go)",
        t.elapsed().as_secs_f32(),
        p.octets_tissu() as f32 / 1e9
    );
    let phrases: Vec<String> = fiches
        .iter()
        .flat_map(|f| [f.question.clone(), f.reponse.clone()])
        .collect();
    c.maturer(&phrases, 40, true);
    for f in &fiches {
        c.memoriser_cat(&f.question, &f.reponse, &f.categorie);
    }
    let jetons: usize = c
        .hippocampe
        .episodes
        .iter()
        .map(|e| e.reponse.len() + 1)
        .sum();
    println!(
        "   📚 {} souvenirs, {} mots de vocabulaire, {} jetons — mémoire estimée ≈ {:.2} Go",
        c.hippocampe.episodes.len(),
        c.mots.len(),
        jetons,
        estimation_memoire(&p, c.mots.len(), jetons)
    );
    lire_textes(&mut c);
    c.p.semantique = o.p.semantique;
    c.preparer_semantique(DOSSIER);
    let a_ranger = c.nouveaux_souvenirs().len();
    if a_ranger > 0 {
        println!("   😴 J'ai encore {a_ranger} souvenir(s) de la dernière fois à ranger : je dormirai à la fin de notre discussion (ou /dormir).");
    } // avant le sommeil : l'auto-évaluation apprend aussi à se fier au sens et au graphe
    c.dormir(o.epoques, 5, true);
    println!("   ✅ prêt en {:.0} s", t.elapsed().as_secs_f32());
    sauver(&c);
    c
}

/// Lit les textes libres de donnees/textes/ (mémoire de lecture).
fn lire_textes(c: &mut Cerveau) {
    let mut fichiers: Vec<_> = std::fs::read_dir(format!("{DOSSIER}/textes"))
        .map(|d| {
            d.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x == "txt"))
                .collect()
        })
        .unwrap_or_default();
    fichiers.sort();
    let mut total = 0;
    for f in &fichiers {
        if let Ok(t) = std::fs::read_to_string(f) {
            total += c.lecture.lire(&titre_texte(f, &t), &t);
        }
    }
    if !fichiers.is_empty() {
        println!(
            "   📖 {} textes lus ({} phrases en mémoire de lecture)",
            fichiers.len(),
            total
        );
    }
}

/// Titre d'un texte : sa première ligne « # Titre — Auteur… », sinon le nom du fichier.
fn titre_texte(chemin: &Path, texte: &str) -> String {
    texte
        .lines()
        .next()
        .and_then(|l| l.strip_prefix("# "))
        .map(|l| l.split(" (").next().unwrap_or(l).trim().to_string())
        .unwrap_or_else(|| {
            chemin
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string()
        })
}

fn sauver(c: &Cerveau) {
    let t = Instant::now();
    match c.sauver(FICHIER) {
        Ok(_) => {
            let taille = std::fs::metadata(FICHIER).map(|m| m.len()).unwrap_or(0) as f32 / 1e6;
            println!(
                "💾 sauvegardé dans {FICHIER} ({taille:.0} Mo, {:.1} s)",
                t.elapsed().as_secs_f32()
            );
        }
        Err(e) => println!("⚠️ sauvegarde impossible : {e}"),
    }
}

fn afficher_aide() {
    println!(
        "Commandes :
  (texte libre)          poser une question
  /apprendre Q = R       apprendre une nouvelle réponse
  /sens mot = expression expliquer un mot (ex. /sens ok = d'accord)
  /corriger R            corriger ma dernière réponse
  /bien                  confirmer ma dernière réponse
  /dormir                dormir : ranger ce que j'ai appris depuis le dernier sommeil (rapide)
  /dormir complet        rejouer toute ma mémoire (long)
  /lire fichier           .jsonl ou .txt « question = réponse » : apprendre
                         .txt de texte libre (livre, notes…) : lire et retenir les phrases
  /quiz N                me tester sur N souvenirs au hasard
  /pourquoi              expliquer comment j'ai trouvé ma dernière réponse (introspection)
  /conscience            mon modèle de moi-même : compétences, confiance, fatigue
  /contradictions        les contradictions repérées dans mes souvenirs
  /contexte              de quoi on parle : entités, genre, adjectifs, ce que je sais de toi
  /oublie                effacer la mémoire de la conversation
  /proches mot           les mots les plus proches par le sens (vecteurs de sens, v5)
  /genSentance [N] [T]   inventer N questions et y répondre, puis N phrases libres
                         (T = température 0..1, 0,8 par défaut)
  /kill                  effacer toute la mémoire (demande confirmation)
  /stop                  arrêter immédiatement, SANS sauvegarder
  /stats                 état du cerveau
  /sauver                sauvegarder
  /quitter               sauvegarder et quitter"
    );
}

fn afficher_stats(c: &Cerveau) {
    let ep = &c.hippocampe.episodes;
    let conso = ep.iter().filter(|e| e.consolide).count();
    println!(
        "📊 Neurones : {} | synapses : {} ({:.2} Go)",
        c.p.n,
        c.p.synapses(),
        c.p.octets_tissu() as f32 / 1e9
    );
    println!(
        "   Code creux lu : {} neurones actifs sur {} (k-WTA ×3 traces)",
        c.p.k_wta(),
        c.p.n
    );
    println!(
        "   Lecture : {} neurones de projection | vocabulaire : {} mots | cortex : {:.2} Go",
        c.p.nl(),
        c.mots.len(),
        c.cortex.octets() as f32 / 1e9
    );
    println!(
        "   Mémoire estimée : {:.2} Go / budget {:.1} Go — place pour ≈ {} mots nouveaux",
        c.octets_estimes() as f32 / 1e9,
        c.p.ram_max_go,
        c.marge_vocabulaire().max(0)
    );
    println!(
        "   Cache des états : {:.2} Go",
        c.octets_caches() as f32 / 1e9
    );
    println!(
        "   Souvenirs : {} (dont {} consolidés dans le cortex)",
        ep.len(),
        conso
    );
    println!(
        "   Lecture : {} textes, {} phrases en mémoire",
        c.lecture.titres.len(),
        c.lecture.passages.len()
    );
    println!(
        "   Activité : {:.1} % des neurones par pas de temps",
        c.activite * 100.0
    );
    println!(
        "   Nouveaux souvenirs depuis le dernier sommeil : {}",
        c.nouveaux
    );
    println!(
        "   Prudence : {:.2} (0 = suppose souvent, 1 = ne suppose jamais ; --prudence)",
        c.p.prudence
    );
}

/// v5.1 : plus de sieste automatique au milieu de la conversation. Leffy accumule une
/// pression de sommeil ; s'il fatigue beaucoup, il le dit, et il dormira à la fin.
fn sommeil_si_besoin(c: &mut Cerveau) {
    if c.pression >= FATIGUE_FORTE && c.pression - 1.5 < FATIGUE_FORTE {
        println!("snn > 🥱 J'ai appris beaucoup de choses d'un coup, je commence à fatiguer… On continue encore un peu, mais je dormirai bien ce soir ! (/dormir pour une sieste tout de suite)");
    }
}

/// Fin de conversation : s'il a appris quelque chose, Leffy va dormir pour le ranger.
fn dormir_fin_de_conversation(c: &mut Cerveau) -> bool {
    let n = c.nouveaux_souvenirs().len();
    if n == 0 {
        return false;
    }
    let choses = if n == 1 { "une chose".to_string() } else { format!("{n} choses") };
    let humeur = if c.pression >= 2.0 * SEUIL_FATIGUE { "je suis vraiment fatigué" } else { "je suis un peu fatigué" };
    println!("snn > 😴 J'ai appris {choses} pendant notre discussion, {humeur}… je vais dormir un peu pour bien les retenir.");
    let b = c.sommeil_intelligent(true);
    let economie = if b.jetons > 0 { b.jetons_complet as f32 / b.jetons as f32 } else { 0.0 };
    println!(
        "snn > 😊 Bien dormi ! J'ai retenu {}/{} nouvelles choses{}. ({:.1} s, {} voisins vérifiés, sans tout réapprendre : {:.0}× moins de travail qu'un sommeil complet)",
        b.retenus,
        b.appris,
        if b.voisins_perdus > 0 { format!(" ({} anciens souvenirs un peu bousculés, je les rejouerai)", b.voisins_perdus) } else { String::new() },
        b.duree,
        b.voisins,
        economie
    );
    sauver(c);
    true
}

/// Phrases d'au revoir (fin de conversation).
fn au_revoir(cle: &str) -> bool {
    ["au revoir", "bonne nuit", "a plus", "a bientot", "a demain", "bye", "ciao", "salut je pars", "je dois y aller", "je dois partir", "je m en vais", "a la prochaine", "bonne soiree", "a tout a l heure"]
        .iter()
        .any(|f| cle == *f || cle.starts_with(&format!("{f} ")) || cle.ends_with(&format!(" {f}")))
}

fn afficher_reponse(rep: &cerveau::Reponse, ms: f32) {
    if rep.cycles > 1 {
        println!(
            "      💭 (j'ai réfléchi en {} étapes : /pourquoi pour le détail)",
            rep.cycles
        );
    }
    if std::env::var("SNN_DEBUG").is_ok() {
        if let Some((q, s)) = &rep.plus_proche {
            println!("      [debug] souvenir le plus proche : « {q} » ({s:.3})");
        }
    }
    match rep.source {
        Source::Raisonnement => println!(
            "snn > 🧩 {}   [j'ai déduit de mes faits ({}), {:.0} %, {:.0} ms]",
            rep.texte,
            rep.souvenir.as_deref().unwrap_or(""),
            rep.confiance * 100.0,
            ms
        ),
        Source::Cortex => println!(
            "snn > {}   [cortex {:.0} %, {:.0} ms]",
            rep.texte,
            rep.confiance * 100.0,
            ms
        ),
        Source::Hippocampe => {
            let inc = if rep.inconnus.is_empty() {
                String::new()
            } else {
                format!(", mots inconnus ignorés : {}", rep.inconnus.join(", "))
            };
            println!(
                "snn > {}   [j'ai compris « {} » ({:.0} %{inc}), {:.0} ms]",
                rep.texte,
                rep.souvenir.as_deref().unwrap_or(""),
                rep.confiance * 100.0,
                ms
            )
        }
        Source::Lecture => println!(
            "snn > 📖 D'après ce que j'ai lu dans « {} » : « {} »   [lecture {:.0} %, {:.0} ms]",
            rep.souvenir.as_deref().unwrap_or("?"),
            rep.texte,
            rep.confiance * 100.0,
            ms
        ),
        Source::Supposition => {
            let inc = if rep.inconnus.is_empty() {
                String::new()
            } else {
                format!("je ne connais pas « {} », ", rep.inconnus.join(", "))
            };
            println!(
                "snn > 🤔 Je ne suis pas sûr ({inc}je raisonne par analogie avec « {} »), mais je dirais : {}   [supposition {:.0} %, {:.0} ms]",
                rep.analogie.as_deref().unwrap_or(""),
                rep.texte,
                rep.confiance * 100.0,
                ms
            );
            println!("      → /bien si c'est juste, /corriger <réponse> sinon.");
        }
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
            msg += if rep.inconnus.is_empty() {
                " Apprends-moi avec /corriger <réponse>."
            } else {
                " Apprends-moi avec /corriger <réponse>, ou explique un mot avec /sens mot = …"
            };
            println!("{msg}");
        }
    }
}

/// Vérifie la résolution des références sur les dialogues de test, sans cerveau.
fn tester_discours() {
    let dl = discours::charger_dialogues(&format!("{DOSSIER}/dialogues/dialogues.jsonl"));
    let mut d = discours::Discours {
        lexique: discours::Lexique::charger(&format!("{DOSSIER}/lexique.tsv")),
        actif: true,
        ..Default::default()
    };
    let (mut ok, mut n, mut direct_ok, mut direct_n) = (0, 0, 0, 0);
    for x in &dl {
        d.entites.clear();
        d.faits.clear();
        d.derniere_question = None;
        let mut p = None;
        for t in &x.tours {
            p = Some(d.preparer(t));
        }
        let p = p.unwrap();
        if let Some(q) = &x.attendu_question {
            n += 1;
            let bon = tokeniseur::percevoir_phrase(&p.question) == tokeniseur::percevoir_phrase(q);
            ok += bon as usize;
            if !bon {
                println!(
                    "✗ [{}] {:?}\n    obtenu  : {}\n    attendu : {q}",
                    x.genre, x.tours, p.question
                );
            }
        }
        if let Some(m) = &x.contient {
            direct_n += 1;
            let bon = p
                .reponse_directe
                .as_ref()
                .is_some_and(|r| r.to_lowercase().contains(&m.to_lowercase()));
            direct_ok += bon as usize;
            if !bon {
                println!("✗ [{}] {:?} → {:?}", x.genre, x.tours, p.reponse_directe);
            }
        }
    }
    println!("Références : {ok}/{n} · interlocuteur : {direct_ok}/{direct_n}");
}

/// Vérifie le raisonnement sur le graphe de faits complet, sans cerveau (rapide).
fn tester_semantique() {
    let g = semantique::Graphe::charger(&format!("{DOSSIER}/graphe.tsv"));
    let tests = semantique::charger_tests(&format!("{DOSSIER}/tests_semantique/tests.jsonl"));
    let mut par: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    for t in tests.iter().filter(|t| t.genre != "synonymes") {
        let r = g.raisonner(&t.question);
        let bas = r
            .as_ref()
            .map(|r| r.texte.to_lowercase())
            .unwrap_or_default();
        let ok = if let Some(on) = &t.oui_non {
            bas.starts_with(on.as_str())
        } else {
            t.contient
                .as_ref()
                .is_some_and(|m| bas.contains(&m.to_lowercase()))
        };
        let e = par.entry(t.genre.clone()).or_default();
        e.0 += ok as usize;
        e.1 += 1;
        if !ok {
            println!("✗ [{}] {} → {:?}", t.genre, t.question, r.map(|r| r.texte));
        }
    }
    println!("Graphe : {} faits", g.taille());
    for (k, (ok, n)) in par {
        println!("   {k:14} {ok}/{n} ({:.1} %)", 100.0 * ok as f32 / n as f32);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--test-semantique") {
        tester_semantique();
        return;
    }
    if std::env::args().any(|a| a == "--test-discours") {
        tester_discours();
        return;
    }
    let o = lire_options();
    let mut c = if !o.reinit && Path::new(FICHIER).exists() {
        let t = Instant::now();
        match Cerveau::charger(FICHIER, o.p.threads, o.p.ram_max_go) {
            Ok(mut c) => {
                c.restaurer_categories(&donnees::charger_dossier(DOSSIER, false));
                println!(
                    "🧠 Cerveau rechargé ({} neurones, {} synapses, {} souvenirs) en {:.1} s.",
                    c.p.n,
                    c.p.synapses(),
                    c.hippocampe.episodes.len(),
                    t.elapsed().as_secs_f32()
                );
                let d = Params::default();
                if o.p.n != d.n || o.p.k_sortie != d.k_sortie || o.p.n_lecture != d.n_lecture {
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

    c.p.semantique = o.p.semantique;
    c.preparer_semantique(DOSSIER);
    c.discours.lexique = discours::Lexique::charger(&format!("{DOSSIER}/lexique.tsv"));
    c.discours.apprendre_propres(&c.mots);
    c.discours.actif = !o.sans_discours;
    c.p.prudence = o.p.prudence;
    c.p.conscience = o.p.conscience;
    c.p.reflexion = o.p.reflexion;
    c.p.auto_eval = o.p.auto_eval;

    if o.bench {
        let fiches = donnees::charger_dossier(DOSSIER, false);
        let ob = bench::OptionsBench {
            max_par_jeu: o.bench_max,
            un_essai: 20,
            dossier: "bench".into(),
            rapide: o.bench_rapide,
        };
        bench::lancer(&mut c, &fiches, &ob);
        return;
    }

    if o.eval {
        let t = Instant::now();
        let (ok, n) = c.evaluer();
        println!(
            "🧪 Évaluation : {ok}/{n} souvenirs restitués à l'identique ({:.1} s)",
            t.elapsed().as_secs_f32()
        );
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
                "quitter" | "q" => {
                    dormir_fin_de_conversation(&mut c);
                    break;
                }
                "stop" => {
                    println!("🛑 Arrêt immédiat, sans sauvegarde (ce qui a été appris depuis la dernière sauvegarde est perdu).");
                    std::process::exit(0);
                }
                "kill" => {
                    print!("⚠️ Effacer TOUTE la mémoire (souvenirs, vocabulaire, lectures) et supprimer {FICHIER} ? Tape « oui » pour confirmer : ");
                    io::stdout().flush().ok();
                    let mut rep = String::new();
                    stdin.lock().read_line(&mut rep).ok();
                    if rep.trim().eq_ignore_ascii_case("oui") {
                        c.effacer_memoire();
                        let _ = std::fs::remove_file(FICHIER);
                        der_q = None;
                        der_r = None;
                        println!("💀 Mémoire effacée. Je ne sais plus rien (le tissu de neurones est conservé).");
                        println!("   Pour réapprendre : /lire donnees/20-culture.jsonl … ou relance avec --reinit pour une naissance complète.");
                    } else {
                        println!("Annulé : ma mémoire est intacte.");
                    }
                }
                "genSentance" | "gensentance" | "gensentence" | "genSentence" | "genphrase" => {
                    let mut args = reste.split_whitespace();
                    let n = args
                        .next()
                        .and_then(|x| x.parse::<usize>().ok())
                        .unwrap_or(5)
                        .clamp(1, 50);
                    let temp = args
                        .next()
                        .and_then(|x| x.replace(',', ".").parse::<f32>().ok())
                        .unwrap_or(0.8)
                        .clamp(0.0, 2.0);
                    if c.hippocampe.episodes.is_empty() {
                        println!("Je n'ai aucun souvenir : apprends-moi d'abord quelque chose.");
                        continue;
                    }
                    println!("🎲 Questions inventées (combinaisons nouvelles de mots connus) et mes réponses :");
                    for _ in 0..n {
                        if let Some((q, inventee)) = c.question_aleatoire() {
                            println!(
                                "toi > {q}{}",
                                if inventee {
                                    "   (question inventée)"
                                } else {
                                    ""
                                }
                            );
                            let t = Instant::now();
                            let rep = c.repondre(&q);
                            afficher_reponse(&rep, t.elapsed().as_secs_f32() * 1000.0);
                        }
                    }
                    println!("✍️ Phrases libres (le cortex tire chaque mot au hasard, température {temp:.1}) :");
                    for _ in 0..n {
                        if let Some((amorce, _)) = c.question_aleatoire() {
                            let phrase = c.generer_libre(&amorce, temp);
                            println!("   « {amorce} » → {phrase}");
                        }
                    }
                }
                "stats" => afficher_stats(&c),
                "pourquoi" => println!(
                    "snn > 💭 {}",
                    if c.p.conscience {
                        c.soi.introspection()
                    } else {
                        "La conscience est désactivée (--sans-conscience).".into()
                    }
                ),
                "contexte" => print!("{}", c.discours.resume()),
                "proches" => {
                    let p = c.memsem.sens.proches(reste, 10);
                    if p.is_empty() {
                        println!("Je n'ai pas de vecteur de sens pour « {reste} ».");
                    } else {
                        println!(
                            "🧭 Mots proches de « {reste} » par le sens : {}",
                            p.iter()
                                .map(|(m, s)| format!("{m} ({s:.2})"))
                                .collect::<Vec<_>>()
                                .join(", ")
                        );
                    }
                }
                "oublie" => {
                    c.discours.entites.clear();
                    c.discours.faits.clear();
                    println!(
                        "snn > D'accord, j'oublie notre conversation et ce que tu m'as dit de toi."
                    );
                }
                "conscience" => print!(
                    "{}",
                    c.soi
                        .etat(c.fatigue())
                ),
                "contradictions" => {
                    if c.soi.contradictions.is_empty() {
                        println!("Je n'ai repéré aucune contradiction dans mes souvenirs (elles sont cherchées pendant le sommeil).");
                    }
                    for (q, a, b) in &c.soi.contradictions {
                        println!("   🤔 « {q} » : « {a} » ou « {b} » ?");
                    }
                }
                "sauver" => sauver(&c),
                "dormir" if reste != "complet" => {
                    if !dormir_fin_de_conversation(&mut c) {
                        println!("snn > Je n'ai rien de nouveau à ranger. (/dormir complet pour rejouer toute ma mémoire)");
                    }
                }
                "dormir" => {
                    let t = Instant::now();
                    let (ok, n) = c.dormir(8, 3, true);
                    println!(
                        "😊 réveillé ({:.1} s) : {}/{} souvenirs consolidés",
                        t.elapsed().as_secs_f32(),
                        ok,
                        n
                    );
                }
                "apprendre" => match reste.split_once('=') {
                    Some((q, r)) if !q.trim().is_empty() && !r.trim().is_empty() => {
                        let nouveau = c.apprendre(q.trim(), r.trim());
                        println!(
                            "snn > {} (souvenir n° {})",
                            if nouveau {
                                "Compris, je retiens !"
                            } else {
                                "D'accord, je mets à jour."
                            },
                            c.hippocampe.episodes.len()
                        );
                        sommeil_si_besoin(&mut c);
                    }
                    _ => println!("Usage : /apprendre question = réponse"),
                },
                "corriger" => match (&der_q, reste.is_empty()) {
                    (Some(q), false) => {
                        let q = q.clone();
                        c.retour(false);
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
                        c.retour(true);
                        c.apprendre(&q, &r);
                        println!("snn > 😊 Merci, je renforce cette réponse.");
                        sommeil_si_besoin(&mut c);
                    }
                    _ => println!("Pose-moi d'abord une question."),
                },
                "lire" if Path::new(reste).extension().is_some_and(|x| x == "pdf") => {
                    println!("Je ne sais pas lire les PDF directement : exportez-le en .txt (Aperçu → Fichier → Exporter en texte), puis /lire fichier.txt");
                }
                "lire"
                    if Path::new(reste).extension().is_some_and(|x| x == "txt")
                        && std::fs::read_to_string(reste)
                            .map(|t| {
                                t.lines().filter(|l| l.contains(" = ")).count() * 2
                                    < t.lines().filter(|l| !l.trim().is_empty()).count()
                            })
                            .unwrap_or(false) =>
                {
                    let t = std::fs::read_to_string(reste).unwrap_or_default();
                    let n = c.lecture.lire(&titre_texte(Path::new(reste), &t), &t);
                    println!("📖 J'ai lu « {reste} » : {n} phrases retenues. Pose-moi des questions dessus !");
                }
                "lire" => {
                    let fiches: Vec<donnees::Fiche> = donnees::charger_fichier(Path::new(reste))
                        .into_iter()
                        .filter(|f| f.split == "train")
                        .collect();
                    if fiches.is_empty() {
                        println!("Rien à lire dans « {reste} » (.jsonl, ou .txt « question = réponse »).");
                    } else {
                        let nouveaux = fiches
                            .iter()
                            .filter(|f| c.memoriser_cat(&f.question, &f.reponse, &f.categorie).1)
                            .count();
                        println!(
                            "📖 {} fiches, {} nouveaux souvenirs. Je dors pour consolider...",
                            fiches.len(),
                            nouveaux
                        );
                        let (ok, n) = c.dormir(8, 3, true);
                        println!("😊 {ok}/{n} souvenirs consolidés");
                    }
                }
                "sens" => match reste.split_once('=') {
                    Some((m, sens)) => match c.apprendre_sens(m, sens) {
                        Ok(_) => println!(
                            "snn > Compris : « {} » veut dire « {} ».",
                            m.trim(),
                            sens.trim()
                        ),
                        Err(e) => println!("snn > Je ne peux pas : {e}."),
                    },
                    None => println!(
                        "Usage : /sens mot = expression connue   (ex. /sens ok = d'accord)"
                    ),
                },
                "quiz" => {
                    let n = reste
                        .parse::<usize>()
                        .unwrap_or(5)
                        .min(c.hippocampe.episodes.len());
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
        let cle_q = tokeniseur::percevoir_phrase(ligne).join(" ");
        if c.p.conscience
            && c.soi.derniere.is_some()
            && [
                "pourquoi",
                "pourquoi ca",
                "pourquoi tu dis ca",
                "pourquoi cette reponse",
                "comment tu sais",
                "comment tu sais ca",
                "comment tu le sais",
                "explique ta reponse",
            ]
            .contains(&cle_q.as_str())
        {
            println!("snn > 💭 {}", c.soi.introspection());
            continue;
        }
        if ["tu es fatigue", "es tu fatigue", "tu n es pas fatigue", "fatigue", "tu as sommeil", "tu veux dormir"].contains(&cle_q.as_str()) {
            let n = c.nouveaux_souvenirs().len();
            if n == 0 {
                println!("snn > Non, je suis en forme : je n'ai rien de nouveau à ranger pour l'instant.");
            } else {
                println!(
                    "snn > {} J'ai {n} nouveau{} souvenir{} à ranger (fatigue {:.0} %) : je dormirai à la fin de notre discussion.",
                    if c.fatigue() >= 1.0 { "Oui, pas mal !" } else { "Un peu." },
                    if n > 1 { "x" } else { "" },
                    if n > 1 { "s" } else { "" },
                    c.fatigue() * 100.0
                );
            }
            continue;
        }
        let t = Instant::now();
        let prep = c.discours.preparer(ligne);
        c.soi.contexte = prep.notes.clone();
        if let Some(r) = prep.reponse_directe {
            println!(
                "snn > {r}   [mémoire de la conversation, {:.0} ms]",
                t.elapsed().as_secs_f32() * 1000.0
            );
            der_q = Some(ligne.to_string());
            der_r = Some(r);
            continue;
        }
        if prep.question != ligne {
            println!("      🔗 je comprends : « {} »", prep.question);
        }
        let rep = c.repondre(&prep.question);
        afficher_reponse(&rep, t.elapsed().as_secs_f32() * 1000.0);
        c.discours.apres_reponse(
            &rep.texte,
            matches!(
                rep.source,
                Source::Cortex | Source::Hippocampe | Source::Lecture
            ),
        );
        if au_revoir(&cle_q) {
            dormir_fin_de_conversation(&mut c);
        }
        let ligne = prep.question.as_str();
        der_q = Some(ligne.to_string());
        der_r = Some(rep.texte);
    }
    sauver(&c);
    println!("À bientôt !");
}
