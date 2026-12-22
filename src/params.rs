//! Taille du cerveau et budget mémoire. Tout le reste en découle.

#[derive(Clone, Copy, Debug)]
pub struct Params {
    /// Nombre de neurones du tissu.
    pub n: usize,
    /// Synapses sortantes par neurone (synapses totales = n × k_sortie).
    pub k_sortie: usize,
    /// Neurones de projection lus par le cortex (comme les neurones des
    /// couches profondes qui projettent hors d'une aire corticale).
    pub n_lecture: usize,
    /// Threads de calcul.
    pub threads: usize,
    pub graine: u64,
    /// Budget mémoire en Go (alerte si dépassé).
    pub ram_max_go: f32,
    /// Activité cible de l'homéostasie (fraction de neurones actifs par pas).
    pub activite: f32,
    /// Prudence : 0 = suppose dès qu'une analogie existe, 1 = ne suppose jamais.
    pub prudence: f32,
}

impl Default for Params {
    fn default() -> Self {
        Params {
            n: 250_000,
            k_sortie: 1_200,
            n_lecture: 32_000,
            threads: std::thread::available_parallelism().map(|x| x.get()).unwrap_or(4),
            graine: 42,
            ram_max_go: 5.0,
            activite: 0.04,
            prudence: 0.5,
        }
    }
}

/// Octets par synapse : cible (u32) + poids quantifié (u8).
pub const OCTETS_SYNAPSE: usize = 5;

impl Params {
    pub fn n_exc(&self) -> usize {
        self.n * 4 / 5
    }
    /// Population lue par le cortex (≤ n, choisie parmi les excitateurs).
    pub fn nl(&self) -> usize {
        self.n_lecture.min(self.n_exc())
    }
    /// Neurones stimulés par un mot (~1,5 % des excitateurs).
    pub fn k_entree(&self) -> usize {
        (self.n_exc() * 3 / 200).max(8)
    }
    /// Taille des codes creux « k-gagnants » (1,25 % de la population lue).
    pub fn k_wta(&self) -> usize {
        (self.nl() / 80).max(16)
    }
    /// Dimension lue par le cortex : rapide + lente + contexte + biais.
    pub fn dim(&self) -> usize {
        3 * self.nl() + 1
    }
    /// Échelle des poids en 1/√K (réseau équilibré E/I).
    pub fn echelle_poids(&self) -> f32 {
        (50.0 / self.k_sortie as f32).sqrt()
    }
    pub fn synapses(&self) -> usize {
        self.n * self.k_sortie
    }
    pub fn octets_tissu(&self) -> usize {
        self.synapses() * OCTETS_SYNAPSE + self.n * 4
    }
    /// Coût mémoire du cortex pour 256 mots de vocabulaire.
    pub fn octets_par_bloc(&self) -> usize {
        self.dim() * 256 * 4
    }
}
