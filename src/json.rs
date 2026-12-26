//! Lecteur/écrivain JSON minimal (sans dépendance), suffisant pour JSONL.

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum Json {
    Nul,
    Bool(bool),
    Nombre(f64),
    Texte(String),
    Liste(Vec<Json>),
    Objet(Vec<(String, Json)>),
}

impl Json {
    pub fn get(&self, cle: &str) -> Option<&Json> {
        match self {
            Json::Objet(v) => v.iter().find(|(k, _)| k == cle).map(|(_, x)| x),
            _ => None,
        }
    }
    pub fn texte(&self) -> Option<&str> {
        match self {
            Json::Texte(s) => Some(s),
            _ => None,
        }
    }
    pub fn liste(&self) -> &[Json] {
        match self {
            Json::Liste(v) => v,
            _ => &[],
        }
    }
    pub fn texte_de(&self, cle: &str) -> Option<String> {
        self.get(cle).and_then(|x| x.texte()).map(|s| s.to_string())
    }
}

pub fn analyser(s: &str) -> Result<Json, String> {
    let mut p = Analyseur {
        c: s.as_bytes(),
        i: 0,
    };
    let v = p.valeur()?;
    p.blancs();
    if p.i != p.c.len() {
        return Err(format!("caractères en trop à la position {}", p.i));
    }
    Ok(v)
}

struct Analyseur<'a> {
    c: &'a [u8],
    i: usize,
}

impl<'a> Analyseur<'a> {
    fn blancs(&mut self) {
        while self.i < self.c.len() && self.c[self.i].is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn attendre(&mut self, b: u8) -> Result<(), String> {
        self.blancs();
        if self.c.get(self.i) == Some(&b) {
            self.i += 1;
            Ok(())
        } else {
            Err(format!(
                "« {} » attendu à la position {}",
                b as char, self.i
            ))
        }
    }
    fn valeur(&mut self) -> Result<Json, String> {
        self.blancs();
        match self.c.get(self.i) {
            Some(b'{') => {
                self.i += 1;
                let mut v = Vec::new();
                self.blancs();
                if self.c.get(self.i) == Some(&b'}') {
                    self.i += 1;
                    return Ok(Json::Objet(v));
                }
                loop {
                    self.blancs();
                    let k = self.chaine()?;
                    self.attendre(b':')?;
                    v.push((k, self.valeur()?));
                    self.blancs();
                    match self.c.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b'}') => {
                            self.i += 1;
                            return Ok(Json::Objet(v));
                        }
                        _ => return Err(format!("objet mal formé à la position {}", self.i)),
                    }
                }
            }
            Some(b'[') => {
                self.i += 1;
                let mut v = Vec::new();
                self.blancs();
                if self.c.get(self.i) == Some(&b']') {
                    self.i += 1;
                    return Ok(Json::Liste(v));
                }
                loop {
                    v.push(self.valeur()?);
                    self.blancs();
                    match self.c.get(self.i) {
                        Some(b',') => self.i += 1,
                        Some(b']') => {
                            self.i += 1;
                            return Ok(Json::Liste(v));
                        }
                        _ => return Err(format!("liste mal formée à la position {}", self.i)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Texte(self.chaine()?)),
            Some(b't') if self.c[self.i..].starts_with(b"true") => {
                self.i += 4;
                Ok(Json::Bool(true))
            }
            Some(b'f') if self.c[self.i..].starts_with(b"false") => {
                self.i += 5;
                Ok(Json::Bool(false))
            }
            Some(b'n') if self.c[self.i..].starts_with(b"null") => {
                self.i += 4;
                Ok(Json::Nul)
            }
            Some(_) => {
                let d = self.i;
                while self.i < self.c.len()
                    && matches!(
                        self.c[self.i],
                        b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9'
                    )
                {
                    self.i += 1;
                }
                std::str::from_utf8(&self.c[d..self.i])
                    .ok()
                    .and_then(|t| t.parse().ok())
                    .map(Json::Nombre)
                    .ok_or(format!("valeur invalide à la position {d}"))
            }
            None => Err("fin de texte inattendue".into()),
        }
    }
    fn hex4(&mut self) -> Result<u32, String> {
        let t = self.c.get(self.i..self.i + 4).ok_or("\\u incomplet")?;
        self.i += 4;
        u32::from_str_radix(std::str::from_utf8(t).map_err(|e| e.to_string())?, 16)
            .map_err(|e| e.to_string())
    }
    fn chaine(&mut self) -> Result<String, String> {
        self.attendre(b'"')?;
        let mut octets: Vec<u8> = Vec::new();
        loop {
            let b = *self.c.get(self.i).ok_or("chaîne non terminée")?;
            self.i += 1;
            match b {
                b'"' => return String::from_utf8(octets).map_err(|e| e.to_string()),
                b'\\' => {
                    let e = *self.c.get(self.i).ok_or("échappement incomplet")?;
                    self.i += 1;
                    let ch = match e {
                        b'n' => '\n',
                        b't' => '\t',
                        b'r' => '\r',
                        b'b' => '\u{8}',
                        b'f' => '\u{c}',
                        b'u' => {
                            let mut u = self.hex4()?;
                            if (0xD800..0xDC00).contains(&u) && self.c[self.i..].starts_with(b"\\u")
                            {
                                self.i += 2;
                                let bas = self.hex4()?;
                                u = 0x10000 + ((u - 0xD800) << 10) + (bas - 0xDC00);
                            }
                            char::from_u32(u).unwrap_or('\u{FFFD}')
                        }
                        autre => autre as char,
                    };
                    let mut tampon = [0u8; 4];
                    octets.extend_from_slice(ch.encode_utf8(&mut tampon).as_bytes());
                }
                _ => octets.push(b),
            }
        }
    }
}

/// Échappe une chaîne pour l'écrire en JSON.
pub fn echapper(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for ch in s.chars() {
        match ch {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lecture() {
        let j = analyser(r#"{"id":"a1","q":"Qu\u00e9 ?","v":["x","y"],"n":3.5,"b":true,"z":null}"#)
            .unwrap();
        assert_eq!(j.texte_de("q").unwrap(), "Qué ?");
        assert_eq!(j.get("v").unwrap().liste().len(), 2);
    }
}
