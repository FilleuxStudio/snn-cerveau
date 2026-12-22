//! Taille du cerveau. Tout le reste en découle (règles d'échelle).

#[derive(Clone, Copy, Debug)]
pub struct Params {
    /// Nombre de neurones du tissu.
    pub n: usize,
    /// Synapses sortantes par neurone (synapses totales = n × k_sortie).
    pub k_sortie: usize,
    /// Threads de calcul (cœurs du processeur).
    pub threads: usize,
    pub graine: u64,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            n: 100_000,
            k_sortie: 1_000,
            threads: std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4),
            graine: 42,
        }
    }
}

impl Params {
    /// 80 % de neurones excitateurs (loi de Dale).
    pub fn n_exc(&self) -> usize {
        self.n * 4 / 5
    }
    /// Neurones stimulés par un mot (~1,5 % des excitateurs).
    pub fn k_entree(&self) -> usize {
        (self.n_exc() * 3 / 200).max(8)
    }
    /// Taille des codes creux « k-gagnants » lus par le cortex (1,25 %).
    pub fn k_wta(&self) -> usize {
        (self.n / 80).max(16)
    }
    /// Dimension lue par le cortex : rapide + lente + contexte + biais.
    pub fn dim(&self) -> usize {
        3 * self.n + 1
    }
    /// Échelle des poids en 1/√K : garde la même amplitude de fluctuations
    /// quel que soit le nombre de synapses (réseau équilibré E/I).
    pub fn echelle_poids(&self) -> f32 {
        (50.0 / self.k_sortie as f32).sqrt()
    }
    pub fn synapses(&self) -> usize {
        self.n * self.k_sortie
    }
}
