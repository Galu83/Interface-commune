//! « Rechercher un paramètre » : ce qui est tapé est comparé au titre et aux mots de chaque
//! page, et de chaque section repliable ; accents, majuscules, apostrophes et traits d'union
//! sans importance. Tous les mots tapés doivent s'y trouver.

use crate::contrat::Page;

/// Minuscules sans accents ni lettres liées (« œ » : « oe »), pour comparer ce qui est tapé à ce
/// qui est écrit.
pub(crate) fn simplifier(texte: &str) -> String {
    let mut simple = String::with_capacity(texte.len());
    for c in texte.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'â' | 'ä' | 'á' | 'ã' | 'å' => simple.push('a'),
            'æ' => simple.push_str("ae"),
            'ç' => simple.push('c'),
            'é' | 'è' | 'ê' | 'ë' => simple.push('e'),
            'î' | 'ï' | 'í' | 'ì' => simple.push('i'),
            'ñ' => simple.push('n'),
            'ô' | 'ö' | 'ó' | 'õ' | 'ò' => simple.push('o'),
            'œ' => simple.push_str("oe"),
            'ù' | 'û' | 'ü' | 'ú' => simple.push('u'),
            'ÿ' => simple.push('y'),
            '\u{a0}' | '\u{202f}' | '’' | '\'' | '-' => simple.push(' '),
            c => simple.push(c),
        }
    }
    simple
}

/// Les rangs des pages dont le titre ou un mot contient tous les mots tapés. Rien de tapé :
/// rien.
pub fn chercher(pages: &[Page], tape: &str) -> Vec<usize> {
    let mots: Vec<String> = simplifier(tape).split_whitespace().map(str::to_string).collect();
    if mots.is_empty() {
        return Vec::new();
    }
    pages
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            let texte = simplifier(&format!("{} {}", p.titre, p.mots.join(" ")));
            mots.iter().all(|m| texte.contains(m.as_str()))
        })
        .map(|(i, _)| i)
        .collect()
}

/// Les mots tapés dans « Rechercher un paramètre » se trouvent-ils dans le titre ou dans les
/// `mots` d'une section repliable ? Tous les mots tapés doivent s'y trouver (accents et
/// majuscules sans importance, `simplifier`). Rien de tapé : non.
pub fn section_trouvee(tape: &str, titre: &str, mots: &[&str]) -> bool {
    let tape = simplifier(tape);
    let mut tapes = tape.split_whitespace().peekable();
    if tapes.peek().is_none() {
        return false;
    }
    let texte = simplifier(&format!("{titre} {}", mots.join(" ")));
    tapes.all(|m| texte.contains(m))
}
