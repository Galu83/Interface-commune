//! Les chemins réseau : `\\serveur\partage`, `//serveur/partage`, `\\?\UNC\…`.

use super::chemins;
use super::marques::RESEAU;
use crate::texte::{a, avant, debut_de_mot, entre, lettre, separe, suit_mot, tant_que};

pub(super) fn ici(c: &[char], i: usize) -> Option<(usize, String)> {
    if !separe(a(c, i)) || !peut_commencer(c, i) {
        return None;
    }
    let remplace = |fin: usize| Some((fin, RESEAU.to_string()));
    let long = chemins::prefixe(c, i);
    if long > 0 {
        let apres = suit_mot(c, i + long, "unc")?;
        let serveur = tant_que(c, apres, separe);
        return if serveur > apres {
            remplace(chemins::fin(c, serveur))
        } else {
            None
        };
    }
    let serveur = tant_que(c, i, separe);
    if serveur - i < 2 || !lettre(a(c, serveur)) {
        return None;
    }
    let fin = tant_que(c, serveur, |x| {
        !separe(x) && !x.is_whitespace() && !r#""'<>|»,;:)]"#.contains(x)
    });
    let partage = tant_que(c, fin, separe);
    if partage > fin && lettre(a(c, partage)) {
        return remplace(chemins::fin(c, partage));
    }
    // `\\serveur` seul en est un ; `//mot` seul, non (un commentaire).
    if entre(c, i, serveur).contains(&'\\') {
        remplace(fin)
    } else {
        None
    }
}

/// Ni au milieu d'un chemin écrit avec des séparateurs doublés (`C:\\dossier\\fichier`), ni après
/// le `:` d'une adresse Web, ni après le `?` ou le `.` d'un préfixe (`\\\\?\\UNC`) ou d'un dossier
/// (`..\\x`). Derrière le `?` ou le `.` qui finit un mot, un chemin peut commencer.
fn peut_commencer(c: &[char], i: usize) -> bool {
    match avant(c, i) {
        ':' => {
            let x = avant(c, i - 1);
            let lecteur = x.is_ascii_alphabetic() && i >= 2 && debut_de_mot(c, i - 2);
            let adresse = lettre(x) && a(c, i) == '/';
            !lecteur && !adresse
        }
        '?' => {
            // `\\?\` ou `\??\` : un séparateur est devant, avant un ou deux `?`.
            let double = avant(c, i - 1) == '?';
            !separe(avant(c, if double { i - 2 } else { i - 1 }))
        }
        '.' => lettre(avant(c, i - 1)),
        x => !separe(x) && !lettre(x) && !matches!(x, '%' | '…'),
    }
}
