//! Découpe le texte en mots (et ponctuation), et recolle les mots en phrase.

pub fn decouper(texte: &str) -> Vec<String> {
    let t = texte.to_lowercase().replace('’', "'");
    let mut sortie = Vec::new();
    let mut courant = String::new();
    for ch in t.chars() {
        if ch.is_alphanumeric() || ch == '-' {
            courant.push(ch);
        } else if ch == '\'' {
            courant.push(ch);
            sortie.push(std::mem::take(&mut courant));
        } else {
            if !courant.is_empty() {
                sortie.push(std::mem::take(&mut courant));
            }
            if "?!.,;:".contains(ch) {
                sortie.push(ch.to_string());
            }
        }
    }
    if !courant.is_empty() {
        sortie.push(courant);
    }
    sortie
}

pub fn recoller(mots: &[&str]) -> String {
    let mut s = String::new();
    for (i, m) in mots.iter().enumerate() {
        if i > 0 && !s.ends_with('\'') && *m != "," && *m != "." {
            s.push(' ');
        }
        s.push_str(m);
    }
    let mut c = s.chars();
    match c.next() {
        Some(p) => p.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

/// Forme « perçue » d'un mot de question : sans accents ni apostrophe, la
/// ponctuation est ignorée. Rend le cerveau tolérant aux fautes de frappe
/// courantes (« ecrit » = « écrit », « c est » = « c'est », « ? » oublié).
pub fn percevoir(mot: &str) -> Option<String> {
    let mut s = String::with_capacity(mot.len());
    for ch in mot.chars() {
        match ch {
            'à' | 'â' | 'ä' => s.push('a'),
            'é' | 'è' | 'ê' | 'ë' => s.push('e'),
            'î' | 'ï' => s.push('i'),
            'ô' | 'ö' => s.push('o'),
            'ù' | 'û' | 'ü' => s.push('u'),
            'ç' => s.push('c'),
            'ÿ' => s.push('y'),
            'œ' => s.push_str("oe"),
            'æ' => s.push_str("ae"),
            '\'' => {}
            c if c.is_alphanumeric() || c == '-' => s.push(c),
            _ => {}
        }
    }
    if s.is_empty() { None } else { Some(s) }
}

/// Mots perçus d'une question.
pub fn percevoir_phrase(texte: &str) -> Vec<String> {
    decouper(texte).iter().filter_map(|m| percevoir(m)).collect()
}
