//! Les imports d'un fichier source, dépliés : un nom caché dans un import groupé (`use
//! a::{b, c}`) ou renommé (`use a::b as c`) se voit comme s'il était écrit en entier. Partagé
//! par `tests/etages.rs` et `tests/securite.rs`.

/// Une lettre, un chiffre ou `_` : ce qui fait un identifiant.
pub fn est_identifiant(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Les chemins d'un `use`, dépliés : `crate::{a, b::{c, d as e}}` donne `crate::a`, `crate::b::c`
/// et `crate::b::d as e`. Un motif caché dans un import groupé se voit ainsi.
pub fn deplier(chemin: &str) -> Vec<String> {
    let chemin = chemin.split_whitespace().collect::<Vec<_>>().join(" ");
    let (Some(ouverte), Some(fermee)) = (chemin.find('{'), chemin.rfind('}')) else {
        return vec![chemin];
    };
    let prefixe = chemin.get(..ouverte).unwrap_or("");
    let interieur = chemin.get(ouverte + 1..fermee).unwrap_or("");
    let mut parties = Vec::new();
    let (mut profondeur, mut debut) = (0_usize, 0);
    for (i, c) in interieur.char_indices() {
        match c {
            '{' => profondeur += 1,
            '}' => profondeur = profondeur.saturating_sub(1),
            ',' if profondeur == 0 => {
                parties.push(interieur.get(debut..i).unwrap_or(""));
                debut = i + 1;
            }
            _ => {}
        }
    }
    parties.push(interieur.get(debut..).unwrap_or(""));
    parties
        .into_iter()
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .flat_map(|p| deplier(&format!("{prefixe}{p}")))
        .collect()
}

/// Les chemins dépliés de chaque `use` du code (sans commentaires).
pub fn imports(code: &str) -> Vec<String> {
    let mut chemins = Vec::new();
    for (i, _) in code.match_indices("use ") {
        let (avant, suite) = code.split_at(i);
        if avant.chars().last().is_some_and(est_identifiant) {
            continue;
        }
        let instruction = suite.strip_prefix("use ").unwrap_or(suite);
        let instruction = instruction.split_once(';').map_or(instruction, |(u, _)| u);
        chemins.extend(deplier(instruction));
    }
    chemins
}
