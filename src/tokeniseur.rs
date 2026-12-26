//! Découpe le texte en mots (et ponctuation), et recolle les mots en phrase.

/// Découpe en conservant la casse (les réponses gardent « Tokyo »,
/// « Victor Hugo ») ; la perception des questions, elle, ignore la casse.
pub fn decouper(texte: &str) -> Vec<String> {
    let t = texte
        .replace('’', "'")
        .replace(['«', '»'], "\"")
        .replace('+', " plus ")
        .replace(['×', '*'], " fois ");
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
            if "?!.,;:\"()".contains(ch) {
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
    let mut ouvert = false;
    for m in mots {
        if *m == "\"" {
            if ouvert {
                s.push_str(" »");
            } else {
                if !s.is_empty() && !s.ends_with(' ') && !s.ends_with('\'') {
                    s.push(' ');
                }
                s.push_str("« ");
            }
            ouvert = !ouvert;
            continue;
        }
        let colle = matches!(*m, "," | "." | ")");
        if !s.is_empty() && !colle && !s.ends_with('\'') && !s.ends_with('(') && !s.ends_with(' ') {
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
    for ch in mot.chars().flat_map(|c| c.to_lowercase()) {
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
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Mots perçus d'une question (« vas-tu » → « vas », « tu »).
pub fn percevoir_phrase(texte: &str) -> Vec<String> {
    decouper(texte)
        .iter()
        .flat_map(|m| m.split('-').map(String::from).collect::<Vec<_>>())
        .filter_map(|m| percevoir(&m))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aller_retour() {
        let t = "« Les Misérables » a été écrit par Victor Hugo.";
        let m = decouper(t);
        let v: Vec<&str> = m.iter().map(|s| s.as_str()).collect();
        assert_eq!(recoller(&v), t);
        let t2 = "L'adn est la molécule qui porte l'information génétique.";
        let m2 = decouper(t2);
        let v2: Vec<&str> = m2.iter().map(|s| s.as_str()).collect();
        assert_eq!(recoller(&v2), t2);
        assert_eq!(
            percevoir_phrase("Qui a ÉCRIT « Les Misérables » ?"),
            vec!["qui", "a", "ecrit", "les", "miserables"]
        );
        assert_eq!(
            percevoir_phrase("Comment vas-tu ?"),
            vec!["comment", "vas", "tu"]
        );
    }
}
