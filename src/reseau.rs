//! Le tissu neuronal à impulsions.
//!
//! Séparation clé pour le parallélisme :
//! - `Tissu` : la structure (synapses, seuils), partagée en lecture seule
//!   par tous les threads ;
//! - `Etat`  : l'activité instantanée (potentiels, traces), une copie par
//!   thread. Plusieurs « pensées » peuvent ainsi être simulées en même temps
//!   sur les cœurs du M4.
//!
//! Le cortex ne lit qu'une population de projection (`n_lecture` neurones
//! excitateurs) : le tissu peut grossir sans que la mémoire du cortex explose.
//!
//! Neurones LIF, loi de Dale (80 % E / 20 % I), seuil adaptatif, période
//! réfractaire, homéostasie, propagation pilotée par événements, et lecture
//! par codes creux « k-gagnants » (k-WTA), comme les cellules de Kenyon du
//! corps pédonculé des insectes (~5 % actives) ou les cellules granulaires
//! du cervelet.

use crate::params::Params;
use crate::rng::{hachage, Rng};

pub const PAS_PAR_MOT: usize = 5;
const COURANT_ENTREE: f32 = 0.9;
const FUITE_V: f32 = 0.80;
const SEUIL_INITIAL: f32 = 1.0;
const ADAPT_INC: f32 = 0.10;
const ADAPT_FUITE: f32 = 0.95;
const REFRACTAIRE: u8 = 2;
const FUITE_RAPIDE: f32 = 0.70;
const FUITE_LENTE: f32 = 0.95;
const ECHELLE_LENTE: f32 = 0.25;
const POIDS_EXC: f32 = 0.16;
const POIDS_INH: f32 = -0.64;

pub struct Tissu {
    pub p: Params,
    cibles: Vec<u32>, // n × k_sortie, à plat (contigu en mémoire)
    /// Poids quantifiés sur 1 octet : w = base(type présynaptique) × (0,5 + q/255).
    /// 5 octets par synapse au lieu de 8 : 200 M de synapses tiennent en 1 Go.
    poids_q: Vec<u8>,
    lut_exc: [f32; 256],
    lut_inh: [f32; 256],
    pub seuil_base: Vec<f32>,
}

pub struct Etat {
    n: usize,
    v: Vec<f32>,
    seuil_adapt: Vec<f32>,
    refract: Vec<u8>,
    entree: Vec<f32>,
    rapide: Vec<f32>,
    lente: Vec<f32>,
    pub compteur: Vec<f32>,
    pointes: Vec<u32>,
    /// Mémoire de travail : empreinte de la question, maintenue pendant
    /// toute la réponse (rôle du cortex préfrontal).
    pub contexte: Vec<(u32, f32)>,
    pub nb_pointes: u64,
    pub nb_pas: u64,
    tmp: Vec<(u32, f32)>,
}

impl Etat {
    pub fn nouveau(n: usize) -> Self {
        Etat {
            n,
            v: vec![0.0; n],
            seuil_adapt: vec![0.0; n],
            refract: vec![0; n],
            entree: vec![0.0; n],
            rapide: vec![0.0; n],
            lente: vec![0.0; n],
            compteur: vec![0.0; n],
            pointes: Vec::with_capacity(n / 8),
            contexte: Vec::new(),
            nb_pointes: 0,
            nb_pas: 0,
            tmp: Vec::with_capacity(n),
        }
    }

    pub fn reinitialiser(&mut self) {
        for x in [
            &mut self.v,
            &mut self.seuil_adapt,
            &mut self.entree,
            &mut self.rapide,
            &mut self.lente,
            &mut self.compteur,
        ] {
            x.fill(0.0);
        }
        self.refract.fill(0);
        self.contexte.clear();
    }
}

/// Garde les k plus grandes valeurs positives, triées par indice.
fn k_gagnants(
    src: &[f32],
    k: usize,
    echelle: f32,
    decalage: u32,
    tmp: &mut Vec<(u32, f32)>,
    sortie: &mut Vec<(u32, f32)>,
) {
    tmp.clear();
    for (i, &x) in src.iter().enumerate() {
        if x > 0.0 {
            tmp.push((i as u32, x));
        }
    }
    if tmp.len() > k {
        tmp.select_nth_unstable_by(k, |a, b| b.1.partial_cmp(&a.1).unwrap());
        tmp.truncate(k);
    }
    tmp.sort_unstable_by_key(|e| e.0);
    sortie.extend(tmp.iter().map(|&(i, x)| (i + decalage, x * echelle)));
}

impl Tissu {
    pub fn nouveau(p: Params) -> Self {
        let mut rng = Rng::nouveau(p.graine);
        let (n, k) = (p.n, p.k_sortie);
        let e = p.echelle_poids();
        let mut cibles = Vec::with_capacity(n * k);
        let mut poids_q = Vec::with_capacity(n * k);
        for i in 0..n {
            let mut c = 0;
            while c < k {
                let j = rng.entier(n);
                if j != i {
                    cibles.push(j as u32);
                    poids_q.push((rng.suivant() >> 56) as u8);
                    c += 1;
                }
            }
        }
        let lut = |base: f32| std::array::from_fn(|q| base * e * (0.5 + q as f32 / 255.0));
        Tissu {
            p,
            cibles,
            poids_q,
            lut_exc: lut(POIDS_EXC),
            lut_inh: lut(POIDS_INH),
            seuil_base: vec![SEUIL_INITIAL; n],
        }
    }

    pub fn pas(&self, e: &mut Etat) {
        e.pointes.clear();
        let n = e.n;
        for i in 0..n {
            e.seuil_adapt[i] *= ADAPT_FUITE;
            e.rapide[i] *= FUITE_RAPIDE;
            e.lente[i] *= FUITE_LENTE;
            if e.refract[i] > 0 {
                e.refract[i] -= 1;
                e.entree[i] = 0.0;
                continue;
            }
            let v = e.v[i] * FUITE_V + e.entree[i];
            e.entree[i] = 0.0;
            if v >= self.seuil_base[i] + e.seuil_adapt[i] {
                e.v[i] = 0.0;
                e.refract[i] = REFRACTAIRE;
                e.seuil_adapt[i] += ADAPT_INC;
                e.pointes.push(i as u32);
            } else {
                e.v[i] = v;
            }
        }
        // Propagation événementielle : coût ∝ nombre d'impulsions.
        let (k, n_exc) = (self.p.k_sortie, self.p.n_exc());
        for idx in 0..e.pointes.len() {
            let i = e.pointes[idx] as usize;
            e.rapide[i] += 1.0;
            e.lente[i] += 1.0;
            e.compteur[i] += 1.0;
            let lut = if i < n_exc {
                &self.lut_exc
            } else {
                &self.lut_inh
            };
            let (c, q) = (
                &self.cibles[i * k..(i + 1) * k],
                &self.poids_q[i * k..(i + 1) * k],
            );
            for (&j, &qj) in c.iter().zip(q) {
                e.entree[j as usize] += lut[qj as usize];
            }
        }
        e.nb_pointes += e.pointes.len() as u64;
        e.nb_pas += 1;
    }

    pub fn presenter_mot(&self, e: &mut Etat, mot: &str) {
        let motif = motif_entree(mot, &self.p);
        for _ in 0..PAS_PAR_MOT {
            for &i in &motif {
                e.entree[i as usize] += COURANT_ENTREE;
            }
            self.pas(e);
        }
    }

    /// Fige l'empreinte de la question dans la mémoire de travail.
    pub fn fixer_contexte(&self, e: &mut Etat) {
        let mut ctx = Vec::new();
        let nl = self.p.nl();
        let max = e.compteur[..nl]
            .iter()
            .cloned()
            .fold(0.0f32, f32::max)
            .max(1.0);
        k_gagnants(
            &e.compteur[..nl],
            self.p.k_wta(),
            1.0 / max,
            0,
            &mut e.tmp,
            &mut ctx,
        );
        e.contexte = ctx;
    }

    /// Code creux lu par le cortex (indices croissants).
    pub fn caracteristiques(&self, e: &mut Etat, x: &mut Vec<(u32, f32)>) {
        x.clear();
        let (nl, k) = (self.p.nl(), self.p.k_wta());
        let n = nl as u32;
        k_gagnants(&e.rapide[..nl], k, 1.0, 0, &mut e.tmp, x);
        k_gagnants(&e.lente[..nl], k, ECHELLE_LENTE, n, &mut e.tmp, x);
        x.extend(e.contexte.iter().map(|&(i, v)| (i + 2 * n, v)));
        x.push((3 * n, 1.0)); // biais
    }
}

/// Chaque mot active un groupe fixe de neurones excitateurs, dérivé de son
/// hachage : un mot nouveau obtient automatiquement son motif.
pub fn motif_entree(mot: &str, p: &Params) -> Vec<u32> {
    let mut rng = Rng::nouveau(hachage(mot) ^ p.graine.rotate_left(17));
    let k = p.k_entree();
    let mut motif: Vec<u32> = Vec::with_capacity(k);
    let mut vu = std::collections::HashSet::with_capacity(k);
    while motif.len() < k {
        let i = rng.entier(p.n_exc()) as u32;
        if vu.insert(i) {
            motif.push(i);
        }
    }
    motif
}
