//! Conscience fonctionnelle (v4) : imitation de MÉCANISMES associés à la
//! conscience, pas d'une expérience vécue.
//!
//! 1. ESPACE DE TRAVAIL GLOBAL (Baars, Dehaene) : les modules (cortex,
//!    hippocampe, lecture, supposition) proposent chacun une réponse. Elles
//!    entrent en compétition ; une seule « s'allume » (ignition) si elle est
//!    à la fois fiable (p̂ ≥ θ) et dominante (poids softmax ≥ 1/2). Sinon :
//!    conflit ou incertitude → réflexion, puis « je ne sais pas ».
//!
//!        wᵢ = exp(β·logit p̂ᵢ) / Σⱼ exp(β·logit p̂ⱼ)
//!
//! 2. MODÈLE DE SOI / MÉTACOGNITION (théories d'ordre supérieur) : pour
//!    chaque module m, une régression logistique estime la probabilité que
//!    SA réponse soit juste, à partir de traits observables de l'état interne :
//!
//!        p̂ = σ(W_m · x),  x = [1, confiance brute, brute², mots inconnus,
//!             accord entre modules, vérification, similarité du souvenir,
//!             rappel par mots-clés, fatigue, compétence dans la catégorie,
//!             reformulation validée, substitution d'un mot rare]
//!
//!    Elle apprend pendant le sommeil (auto-évaluation sur ses souvenirs) et
//!    des retours /bien et /corriger. Surprise sur soi : ε = |y − p̂|.
//!
//! 3. ATTENTION → APPRENTISSAGE : ce qui surprend est rejoué davantage
//!    pendant le sommeil (à budget de calcul égal), voir cerveau.rs.
//!
//! 4. RÉFLEXION : sans ignition, jusqu'à K cycles internes (vérification
//!    des candidats par le cortex, reformulation de la question pour soi-même,
//!    rappel élargi), puis nouvelle compétition.

use std::collections::HashMap;

use crate::tokeniseur::percevoir_phrase;

/// Nombre de traits par candidat.
pub const NT: usize = 15;
pub const MODULES: [&str; 5] = [
    "cortex",
    "hippocampe",
    "lecture",
    "supposition",
    "raisonnement",
];
pub const NM: usize = 5;
pub type Traits = [f32; NT];

pub fn sigmoide(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

fn logit(p: f32) -> f32 {
    let p = p.clamp(1e-4, 1.0 - 1e-4);
    (p / (1.0 - p)).ln()
}

/// Clé de comparaison de deux réponses (mêmes mots perçus = même réponse).
pub fn cle(t: &str) -> String {
    percevoir_phrase(t).join(" ")
}

/// Une proposition d'un module pour l'espace de travail.
#[derive(Clone, Debug)]
pub struct Candidat {
    pub module: usize,
    pub texte: String,
    pub ids: Option<Vec<u32>>,
    pub brut: f32,
    /// Question du souvenir rappelé, ou titre du livre cité.
    pub souvenir: Option<String>,
    /// Question qui a servi de modèle à une supposition.
    pub analogie: Option<String>,
    pub episode: Option<usize>,
    pub categorie: String,
    /// Question vue par le module (l'originale ou la reformulation).
    pub question_vue: String,
    pub verif: Option<f32>,
    /// Le module d'analogie a validé une simple reformulation (aucun mot important perdu).
    pub paraphrase: bool,
    /// 1 si un mot rare de la question a été REMPLACÉ par un autre dans le
    /// souvenir rappelé (signature d'un « faux ami » : même forme, autre sujet).
    pub substitution: f32,
    /// Trouvé pendant la réflexion en ne gardant que les mots-clés de la question.
    pub mots_cles: bool,
    /// Trouvé par le SENS de la question (vecteurs de sens, v5), pas par ses mots exacts.
    pub semantique: bool,
    pub traits: Traits,
    pub fiabilite: f32,
    /// Cycle de réflexion où le candidat est apparu (1 = premier jet).
    pub cycle: usize,
}

impl Candidat {
    pub fn nouveau(
        module: usize,
        texte: String,
        brut: f32,
        question_vue: &str,
        cycle: usize,
    ) -> Self {
        Candidat {
            module,
            texte,
            ids: None,
            brut: brut.clamp(0.0, 1.0),
            souvenir: None,
            analogie: None,
            episode: None,
            categorie: String::new(),
            question_vue: question_vue.to_string(),
            verif: None,
            paraphrase: false,
            substitution: 0.0,
            mots_cles: false,
            semantique: false,
            traits: [0.0; NT],
            fiabilite: 0.0,
            cycle,
        }
    }
}

/// Contexte commun à tous les candidats d'une question.
pub struct Contexte {
    pub frac_inconnus: f32,
    pub sim_hippo: f32,
    pub fatigue: f32,
}

/// Métacognition : une régression logistique par module.
#[derive(Clone)]
pub struct Metacognition {
    pub w: [[f32; NT]; NM],
}

impl Default for Metacognition {
    /// A priori proche des seuils de la v3 (le système part de ses anciennes
    /// règles fixes, puis les remplace par ce qu'il apprend de lui-même).
    fn default() -> Self {
        let mut w = [[0.0; NT]; NM];
        // biais, brut, brut², inconnus, a_inconnus, accord, verif, verif_dispo, sim, mots-clés, fatigue, compétence,
        // paraphrase, substitution, sémantique
        w[0] = [
            -2.2, 4.5, 0.0, -3.0, -2.5, 1.0, 1.5, -0.75, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0,
        ];
        w[1] = [
            -6.5, 8.0, 0.0, -1.0, -0.5, 1.0, 1.5, -0.75, 0.0, -1.5, 0.0, 0.5, 3.0, -3.0, -1.0,
        ];
        w[2] = [
            -5.0, 6.0, 0.0, -0.5, 0.0, 1.0, 1.0, -0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ];
        w[3] = [
            -3.0, 3.0, 0.0, -0.5, 0.0, 1.0, 1.5, -0.75, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ];
        // raisonnement sur le graphe de faits : fiable a priori (faits appris, chaîne explicite)
        w[4] = [
            -1.0, 4.5, 0.0, -0.5, 0.0, 1.0, 0.5, -0.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ];
        Metacognition { w }
    }
}

impl Metacognition {
    pub fn fiabilite(&self, m: usize, x: &Traits) -> f32 {
        sigmoide(self.w[m].iter().zip(x).map(|(a, b)| a * b).sum())
    }

    /// Descente de gradient (log-vraisemblance). Renvoie la surprise |y − p̂|.
    pub fn apprendre(&mut self, m: usize, x: &Traits, y: f32, taux: f32) -> f32 {
        let p = self.fiabilite(m, x);
        let g = y - p;
        for (w, xi) in self.w[m].iter_mut().zip(x) {
            *w += taux * (g * xi - 1e-4 * *w);
        }
        g.abs()
    }
}

/// Calcule les traits et la fiabilité de chaque candidat.
pub fn evaluer(
    cands: &mut [Candidat],
    ctx: &Contexte,
    meta: &Metacognition,
    competence: impl Fn(&str) -> f32,
) {
    let cles: Vec<String> = cands.iter().map(|c| cle(&c.texte)).collect();
    let n = cands.len();
    for i in 0..n {
        let accord = (0..n)
            .filter(|&j| j != i && cands[j].module != cands[i].module && cles[j] == cles[i])
            .count() as f32;
        let c = &mut cands[i];
        let comp = if c.categorie.is_empty() {
            0.5
        } else {
            competence(&c.categorie)
        };
        c.traits = [
            1.0,
            c.brut,
            c.brut * c.brut,
            ctx.frac_inconnus,
            (ctx.frac_inconnus > 0.0) as u8 as f32,
            (accord / 2.0).min(1.0),
            c.verif.unwrap_or(0.0),
            c.verif.is_some() as u8 as f32,
            ctx.sim_hippo,
            c.mots_cles as u8 as f32,
            ctx.fatigue,
            comp,
            c.paraphrase as u8 as f32,
            c.substitution,
            c.semantique as u8 as f32,
        ];
        c.fiabilite = meta.fiabilite(c.module, &c.traits);
    }
}

/// Fusionne les candidats identiques (même réponse perçue) en gardant le plus fiable.
pub fn fusionner(cands: Vec<Candidat>) -> Vec<Candidat> {
    let mut sortie: Vec<Candidat> = Vec::new();
    for c in cands {
        let k = cle(&c.texte);
        if k.is_empty() {
            continue;
        }
        match sortie.iter_mut().find(|s| cle(&s.texte) == k) {
            Some(s) if s.fiabilite >= c.fiabilite => {}
            Some(s) => *s = c,
            None => sortie.push(c),
        }
    }
    sortie
}

pub struct Decision {
    pub gagnant: Option<usize>,
    pub ignition: bool,
    pub poids: Vec<f32>,
}

/// Compétition dans l'espace de travail global.
pub fn competition(cands: &[Candidat], beta: f32, theta: f32) -> Decision {
    if cands.is_empty() {
        return Decision {
            gagnant: None,
            ignition: false,
            poids: Vec::new(),
        };
    }
    let z: Vec<f32> = cands.iter().map(|c| beta * logit(c.fiabilite)).collect();
    let m = z.iter().cloned().fold(f32::MIN, f32::max);
    let e: Vec<f32> = z.iter().map(|x| (x - m).exp()).collect();
    let s: f32 = e.iter().sum();
    let poids: Vec<f32> = e.iter().map(|x| x / s).collect();
    let g = (0..cands.len())
        .max_by(|&a, &b| cands[a].fiabilite.partial_cmp(&cands[b].fiabilite).unwrap())
        .unwrap();
    let ignition = cands[g].fiabilite >= theta && poids[g] > 0.5;
    Decision {
        gagnant: Some(g),
        ignition,
        poids,
    }
}

/// Ce qui s'est passé pendant la dernière réponse (pour l'introspection).
#[derive(Clone)]
pub struct Trace {
    pub question: String,
    pub reformulee: Option<String>,
    pub candidats: Vec<Candidat>,
    pub gagnant: Option<usize>,
    pub ignition: bool,
    pub cycles: usize,
    pub poids: Vec<f32>,
}

/// Le modèle que Leffy se fait de lui-même.
#[derive(Clone, Default)]
pub struct ModeleDeSoi {
    pub meta: Metacognition,
    /// Compétence estimée par catégorie (moyenne glissante, nombre d'essais).
    pub competence: HashMap<String, (f32, u32)>,
    /// Surprise moyenne sur soi-même |y − p̂| (auto-évaluations).
    pub surprise: f32,
    /// Justesse moyenne lors des auto-évaluations.
    pub justesse: f32,
    pub n_quiz: u64,
    /// (ignitions, réponses) depuis le démarrage.
    pub ignitions: (u64, u64),
    /// Contradictions repérées pendant le sommeil : (question, réponse A, réponse B).
    pub contradictions: Vec<(String, String, String)>,
    pub derniere: Option<Trace>,
    /// Comment la mémoire de conversation a compris la dernière phrase (v4.5).
    pub contexte: Vec<String>,
}

impl ModeleDeSoi {
    pub fn competence(&self, cat: &str) -> f32 {
        self.competence.get(cat).map_or(0.5, |c| c.0)
    }

    pub fn noter(&mut self, cat: &str, ok: bool) {
        if cat.is_empty() {
            return;
        }
        let e = self.competence.entry(cat.to_string()).or_insert((0.5, 0));
        let a = (1.0 / (e.1 as f32 + 1.0)).max(0.05);
        e.0 += a * (ok as u8 as f32 - e.0);
        e.1 += 1;
    }

    /// Retour de l'utilisateur sur la dernière réponse (/bien, /corriger).
    pub fn retour(&mut self, juste: bool) -> Option<f32> {
        let t = self.derniere.as_ref()?;
        let g = t.gagnant?;
        let c = t.candidats[g].clone();
        let s = self
            .meta
            .apprendre(c.module, &c.traits, juste as u8 as f32, 0.3);
        self.noter(&c.categorie, juste);
        self.surprise = 0.9 * self.surprise + 0.1 * s;
        Some(s)
    }

    /// Réponse à « pourquoi ? » : décrit l'état interne RÉEL de la dernière réponse.
    pub fn introspection(&self) -> String {
        let Some(t) = &self.derniere else {
            return "Je n'ai encore rien répondu : pose-moi d'abord une question.".into();
        };
        let mut s = String::new();
        if !self.contexte.is_empty() {
            s += &format!(
                "D'après notre conversation, j'ai compris : {}. ",
                self.contexte.join(" ; ")
            );
        }
        s += &format!("Pour « {} » : ", t.question);
        if t.cycles > 1 {
            s += &format!("J'ai réfléchi en {} étapes. ", t.cycles);
            if let Some(r) = &t.reformulee {
                s += &format!("Je me suis reformulé la question : « {r} ». ");
            }
        }
        let mut ordre: Vec<usize> = (0..t.candidats.len()).collect();
        ordre.sort_by(|&a, &b| {
            t.candidats[b]
                .fiabilite
                .partial_cmp(&t.candidats[a].fiabilite)
                .unwrap()
        });
        for (rang, &i) in ordre.iter().take(3).enumerate() {
            let c = &t.candidats[i];
            let qui = match c.module {
                0 => "mon cortex a produit".to_string(),
                1 if c.semantique => format!(
                    "le sens de ta question m'a rappelé « {} »",
                    c.souvenir.clone().unwrap_or_default()
                ),
                1 => format!(
                    "ma mémoire (hippocampe) m'a rappelé « {} »",
                    c.souvenir.clone().unwrap_or_default()
                ),
                4 => format!(
                    "j'ai raisonné sur mes faits ({})",
                    c.souvenir.clone().unwrap_or_default()
                ),
                2 => format!(
                    "je me suis souvenu d'une lecture ({})",
                    c.souvenir.clone().unwrap_or_default()
                ),
                _ => format!(
                    "j'ai supposé par analogie avec « {} »",
                    c.analogie.clone().unwrap_or_default()
                ),
            };
            let verif = c.verif.map_or(String::new(), |v| {
                format!(", vérifiée par le cortex à {:.0} %", v * 100.0)
            });
            s += &format!(
                "{}{qui} → « {} » (signal {:.0} %{verif} ; j'estime avoir raison à {:.0} %). ",
                if rang == 0 { "" } else { "Autre piste : " },
                c.texte,
                c.brut * 100.0,
                c.fiabilite * 100.0
            );
        }
        if t.candidats.is_empty() {
            s += "Aucun de mes modules n'a proposé de réponse. ";
        }
        if t.ignition {
            if let Some(g) = t.gagnant {
                let c = &t.candidats[g];
                s += &format!(
                    "Cette réponse a gagné ma compétition interne ({:.0} % du poids).",
                    t.poids[g] * 100.0
                );
                if !c.categorie.is_empty() {
                    if let Some(&(comp, n)) = self.competence.get(&c.categorie) {
                        if n >= 5 {
                            s += &format!(" En « {} », je suis juste environ {:.0} % du temps quand je me teste.", c.categorie, comp * 100.0);
                        }
                    }
                }
            }
        } else if t.candidats.len() > 1 && t.poids.iter().cloned().fold(0.0, f32::max) < 0.5 {
            s += "Mes pistes se contredisaient : aucune ne l'a emporté, alors j'ai préféré douter.";
        } else {
            s += "Aucune piste n'était assez sûre : j'ai préféré ne pas l'affirmer.";
        }
        s
    }

    /// État du modèle de soi (/conscience).
    pub fn etat(&self, fatigue: f32) -> String {
        let mut s = String::from("🪞 Modèle de soi\n");
        s += &format!(
            "   Auto-évaluations : {} questions · justesse {:.0} % · surprise moyenne sur moi-même {:.2}\n",
            self.n_quiz,
            self.justesse * 100.0,
            self.surprise
        );
        if self.ignitions.1 > 0 {
            s += &format!(
                "   Réponses « conscientes » (ignition) : {}/{} ({:.0} %)\n",
                self.ignitions.0,
                self.ignitions.1,
                100.0 * self.ignitions.0 as f32 / self.ignitions.1 as f32
            );
        }
        s += &format!(
            "   Fatigue (souvenirs depuis le dernier sommeil) : {:.0} %\n",
            fatigue * 100.0
        );
        let mut comp: Vec<(&String, &(f32, u32))> =
            self.competence.iter().filter(|c| c.1 .1 >= 5).collect();
        comp.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
        if !comp.is_empty() {
            let f = |v: &[(&String, &(f32, u32))]| {
                v.iter()
                    .map(|(k, c)| format!("{k} {:.0} %", c.0 * 100.0))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            s += &format!("   Je suis fort en : {}\n", f(&comp[..comp.len().min(4)]));
            if comp.len() > 4 {
                s += &format!(
                    "   Je dois progresser en : {}\n",
                    f(&comp[comp.len() - comp.len().min(4)..])
                );
            }
        }
        for (m, nom) in MODULES.iter().enumerate() {
            let w = &self.meta.w[m];
            s += &format!("   Confiance apprise en mon {nom} : poids du signal {:+.1}, de l'accord {:+.1}, de la vérification {:+.1}\n", w[1], w[5], w[6]);
        }
        if !self.contradictions.is_empty() {
            s += &format!(
                "   🤔 {} contradictions repérées dans mes souvenirs (/contradictions)\n",
                self.contradictions.len()
            );
        }
        s
    }
}

/// Mots de remplissage qu'on retire en se reformulant la question.
const REMPLISSAGE_DEBUT: &[&str] = &[
    "dis-moi",
    "dis",
    "moi",
    "au",
    "fait",
    "salut",
    "bonjour",
    "bonsoir",
    "coucou",
    "hé",
    "he",
    "eh",
    "leffy",
    "alors",
    "bon",
    "bah",
    "ben",
    "franchement",
    "écoute",
    "tiens",
    "oh",
    "ah",
    "euh",
    "voilà",
    "ok",
    "honnêtement",
    "excuse-moi",
    "sinon",
    "et",
    "rapidement",
    "aide-moi",
    "donc",
    "dis-moi,",
    "stp",
    "svp",
];
const REMPLISSAGE_FIN: &[&str] = &[
    "stp",
    "svp",
    "s'il te plaît",
    "s'il te plait",
    "merci",
    "tu sais",
    "leffy",
    "déjà",
    "haha",
    "quoi",
    "tu vois",
    "voilà",
];

/// Reformulation pour soi-même : retire politesses et tics de langage.
/// « Dis-moi Leffy, quelle est la capitale du Japon stp ? » → « quelle est la capitale du Japon ? »
pub fn reformuler(q: &str) -> Option<String> {
    let interro = q.trim_end().ends_with('?');
    let mut t = q.trim().trim_end_matches(['?', '!', '.', ' ']).to_string();
    // « … : vraie question »
    if let Some((avant, apres)) = t.split_once(':') {
        if percevoir_phrase(avant).len() <= 5 && percevoir_phrase(apres).len() >= 2 {
            t = apres.trim().to_string();
        }
    }
    loop {
        let avant = t.clone();
        let premier = t.split_whitespace().next().unwrap_or("").to_lowercase();
        let p = premier.trim_end_matches([',', ':']);
        if REMPLISSAGE_DEBUT.contains(&p) && t.split_whitespace().count() > 2 {
            t = t[t.find(char::is_whitespace).unwrap()..]
                .trim_start()
                .to_string();
        }
        let bas = t.to_lowercase();
        for f in REMPLISSAGE_FIN {
            if bas.ends_with(f) && bas.len() > f.len() + 6 {
                t = t[..t.len() - f.len()]
                    .trim_end()
                    .trim_end_matches(',')
                    .trim_end()
                    .to_string();
                break;
            }
        }
        if t == avant {
            break;
        }
    }
    let t = t.trim_start_matches([',', ' ']).to_string();
    let t = if interro { format!("{t} ?") } else { t };
    if cle(&t) == cle(q) || percevoir_phrase(&t).is_empty() {
        None
    } else {
        Some(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reformulation() {
        assert_eq!(
            reformuler("Dis-moi Leffy, quelle est la capitale du Japon stp ?").as_deref(),
            Some("quelle est la capitale du Japon ?")
        );
        assert_eq!(
            reformuler("Petite question : qui a écrit Germinal ?").as_deref(),
            Some("qui a écrit Germinal ?")
        );
        assert_eq!(reformuler("Quelle est la capitale du Japon ?"), None);
    }

    #[test]
    fn ignition_et_conflit() {
        let mut a = Candidat::nouveau(0, "Tokyo".into(), 0.9, "q", 1);
        let mut b = Candidat::nouveau(1, "Kyoto".into(), 0.9, "q", 1);
        a.fiabilite = 0.9;
        b.fiabilite = 0.3;
        assert!(competition(&[a.clone(), b.clone()], 1.0, 0.5).ignition);
        b.fiabilite = 0.9;
        assert!(
            !competition(&[a, b], 1.0, 0.5).ignition,
            "deux pistes fortes et contradictoires : pas d'ignition"
        );
    }
}
