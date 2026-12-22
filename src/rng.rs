//! Générateur pseudo-aléatoire minimal (SplitMix64) et hachage FNV-1a.
//! Déterministe : la même graine redonne exactement le même cerveau.

#[derive(Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn nouveau(graine: u64) -> Self {
        let mut r = Rng(graine ^ 0x9E37_79B9_7F4A_7C15);
        r.suivant();
        r
    }

    pub fn suivant(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Nombre uniforme dans [0, 1).
    #[allow(dead_code)]
    pub fn uniforme(&mut self) -> f32 {
        (self.suivant() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Entier uniforme dans [0, max).
    pub fn entier(&mut self, max: usize) -> usize {
        (self.suivant() % max as u64) as usize
    }

    pub fn melanger<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.entier(i + 1);
            v.swap(i, j);
        }
    }
}

/// Hachage FNV-1a 64 bits (stable d'une machine à l'autre).
pub fn hachage(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}
