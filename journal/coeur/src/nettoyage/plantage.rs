//! Le message d'un plantage : où, puis ce qu'il dit, sans les textes qu'il cite (ils peuvent
//! venir de l'utilisateur).

use crate::texte::{a, avant, lettre, separe};

/// Le nom de fichier le plus long gardé.
const FICHIER_MAX: usize = 64;

/// Le texte d'un plantage, à donner au nettoyage comme n'importe quel message : `plantage,
/// fichier.rs:12, message` sans ses textes cités.
pub fn plantage(fichier: &str, ligne: u32, message: &str) -> String {
    format!("{}, {}", lieu(fichier, ligne), sans_citations(message))
}

/// `plantage, fichier.rs:12` : le fichier du code sans son dossier, en lettres simples seulement
/// (cette partie s'écrit même quand les noms à cacher manquent).
pub(super) fn lieu(fichier: &str, ligne: u32) -> String {
    let nom: String = fichier
        .rsplit(separe)
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|x| x.is_ascii_alphanumeric() || matches!(x, '_' | '-' | '.'))
        .take(FICHIER_MAX)
        .collect();
    // Un fichier du code, ou rien : ce nom peut n'être passé que par les règles sans noms à cacher.
    let nom = if nom.ends_with(".rs") {
        nom
    } else {
        "?".to_string()
    };
    format!("plantage, {nom}:{ligne}")
}

/// Le texte, chaque citation vidée (`…`, "…", '…', « … », “…”) ; une citation sans fin coupe le
/// texte. L'apostrophe n'en ouvre une qu'au début d'un mot (« l'icône » n'en est pas une).
pub fn sans_citations(texte: &str) -> String {
    match avant_la_tranche(texte) {
        Some(debut) => vider_les_citations(debut) + "…",
        None => vider_les_citations(texte),
    }
}

/// Ce qui précède le texte que Rust cite quand une tranche tombe mal (« byte index 4 is… of
/// `texte` ») : ce texte peut contenir le signe qui le ferme.
fn avant_la_tranche(texte: &str) -> Option<&str> {
    const TRANCHE: &str = "when slicing ";
    if let Some(n) = texte.find("when slicing `") {
        return texte.get(..n + TRANCHE.len());
    }
    let indice = texte.find("byte index")?;
    let suite = texte.get(indice..)?;
    let (de, _) = suite
        .match_indices(" of ")
        .find(|(n, _)| !suite.get(..*n).is_some_and(|s| s.ends_with(" out")))?;
    texte.get(..indice + de + " of ".len())
}

fn vider_les_citations(texte: &str) -> String {
    let c: Vec<char> = texte.chars().collect();
    let mut sortie = String::with_capacity(texte.len());
    let mut i = 0;
    while let Some(&x) = c.get(i) {
        sortie.push(x);
        i += 1;
        let ferme = match x {
            '`' | '"' => x,
            '«' => '»',
            '“' => '”',
            '\'' if !lettre(avant(&c, i - 1)) && !a(&c, i).is_whitespace() => x,
            _ => continue,
        };
        sortie.push('…');
        let Some(fin) = fin_de_citation(&c, i, ferme) else {
            break;
        };
        sortie.push(ferme);
        i = fin;
    }
    sortie
}

/// Juste après le signe qui ferme une citation.
fn fin_de_citation(c: &[char], i: usize, ferme: char) -> Option<usize> {
    let mut j = i;
    while let Some(&x) = c.get(j) {
        j += 1;
        if x == '\\' && matches!(ferme, '"' | '\'') {
            j += 1; // le signe qui suit est cité
        } else if x == ferme && (ferme != '\'' || !lettre(a(c, j))) {
            return Some(j);
        }
    }
    None
}
