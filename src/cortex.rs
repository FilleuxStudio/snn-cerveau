//! Le cortex de lecture : prédit le mot suivant à partir du code creux.
//!
//! Règle d'apprentissage locale à trois facteurs : Δw = -η · activité · erreur.
//!
//! Disposition mémoire pensée pour le M4 (bande passante = goulot) :
//! - les poids sont découpés en BLOCS de 256 mots de vocabulaire ;
//! - dans un bloc, la ligne d'un neurone fait 1 Ko contigu (lecture NEON) ;
//! - seules les lignes des neurones actifs (k-WTA) sont lues ou écrites ;
//! - chaque thread possède ses blocs : parallélisme sans verrou ni `unsafe` ;
//! - un nouveau mot = au pire un nouveau bloc, sans recopier les anciens.
//!   Les blocs sont alloués à zéro de façon paresseuse par le système :
//!   une ligne jamais utilisée ne consomme pas de RAM physique.

use std::thread;

pub const B: usize = 256;

pub struct Cortex {
    pub dim: usize,
    pub vocab: usize,
    pub blocs: Vec<Vec<f32>>, // blocs[b][ligne * B + colonne]
}

fn logits_bloc(bloc: &[f32], x: &[(u32, f32)], z: &mut [f32]) {
    z.fill(0.0);
    for &(i, val) in x {
        let i = i as usize * B;
        let ligne = &bloc[i..i + B];
        for (zc, w) in z.iter_mut().zip(ligne) {
            *zc += val * w;
        }
    }
}

impl Cortex {
    pub fn nouveau(dim: usize) -> Self {
        Cortex {
            dim,
            vocab: 0,
            blocs: Vec::new(),
        }
    }

    pub fn ajuster_vocab(&mut self, vocab: usize) {
        while self.blocs.len() * B < vocab {
            self.blocs.push(vec![0.0; self.dim * B]);
        }
        self.vocab = self.vocab.max(vocab);
    }

    pub fn octets(&self) -> usize {
        self.blocs.len() * self.dim * B * 4
    }

    pub fn probabilites(&self, x: &[(u32, f32)], interdits: &[u32], threads: usize) -> Vec<f32> {
        let nb = self.blocs.len();
        let mut z = vec![0.0f32; nb * B];
        if threads <= 1 || nb < 2 {
            for (bl, zc) in self.blocs.iter().zip(z.chunks_mut(B)) {
                logits_bloc(bl, x, zc);
            }
        } else {
            let par = nb.div_ceil(threads);
            thread::scope(|s| {
                for (bc, zc) in self.blocs.chunks(par).zip(z.chunks_mut(par * B)) {
                    s.spawn(move || {
                        for (bl, zz) in bc.iter().zip(zc.chunks_mut(B)) {
                            logits_bloc(bl, x, zz);
                        }
                    });
                }
            });
        }
        z.truncate(self.vocab);
        for &k in interdits {
            if (k as usize) < z.len() {
                z[k as usize] = f32::NEG_INFINITY;
            }
        }
        softmax(&mut z);
        z
    }

    /// Apprentissage par lot (les jetons d'un lot sont indépendants grâce au
    /// cache des états). Renvoie la surprise moyenne (-log p).
    pub fn entrainer_lot(
        &mut self,
        lot: &[(&[(u32, f32)], u32)],
        taux: f32,
        threads: usize,
    ) -> f32 {
        let (nb, t, vocab) = (self.blocs.len(), lot.len(), self.vocab);
        if t == 0 {
            return 0.0;
        }
        let par = nb.div_ceil(threads.max(1));
        let mut lz: Vec<Vec<f32>> = vec![vec![0.0; t * B]; nb];

        // 1) logits, en parallèle par blocs
        thread::scope(|s| {
            for (bc, lc) in self.blocs.chunks(par).zip(lz.chunks_mut(par)) {
                s.spawn(move || {
                    for (bl, l) in bc.iter().zip(lc.iter_mut()) {
                        for (k, (x, _)) in lot.iter().enumerate() {
                            logits_bloc(bl, x, &mut l[k * B..(k + 1) * B]);
                        }
                    }
                });
            }
        });

        // 2) softmax et erreur (p - cible), écrite à la place des logits
        let mut perte = 0.0;
        let mut z = vec![0.0f32; vocab];
        for (k, &(_, cible)) in lot.iter().enumerate() {
            for (v, zv) in z.iter_mut().enumerate() {
                *zv = lz[v / B][k * B + v % B];
            }
            softmax(&mut z);
            perte -= z[cible as usize].max(1e-9).ln();
            z[cible as usize] -= 1.0;
            for (v, &g) in z.iter().enumerate() {
                lz[v / B][k * B + v % B] = g;
            }
            for v in vocab..nb * B {
                lz[v / B][k * B + v % B] = 0.0;
            }
        }

        // 3) mise à jour locale des seules lignes actives, en parallèle
        let pas: Vec<f32> = lot
            .iter()
            .map(|(x, _)| taux / x.iter().map(|&(_, v)| v * v).sum::<f32>().max(1.0))
            .collect();
        let pas = &pas;
        thread::scope(|s| {
            for (bc, lc) in self.blocs.chunks_mut(par).zip(lz.chunks(par)) {
                s.spawn(move || {
                    for (bl, g) in bc.iter_mut().zip(lc.iter()) {
                        for (k, (x, _)) in lot.iter().enumerate() {
                            let gk = &g[k * B..(k + 1) * B];
                            for &(i, val) in x.iter() {
                                let i = i as usize * B;
                                let a = pas[k] * val;
                                for (w, e) in bl[i..i + B].iter_mut().zip(gk) {
                                    *w -= a * e;
                                }
                            }
                        }
                    }
                });
            }
        });
        perte / t as f32
    }
}

pub fn softmax(z: &mut [f32]) {
    let max = z.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mut somme = 0.0;
    for v in z.iter_mut() {
        *v = (*v - max).exp();
        somme += *v;
    }
    for v in z.iter_mut() {
        *v /= somme;
    }
}
