//! Les chemins réseau : `\\serveur\partage`, `//serveur/partage`, `\\?\UNC\…`.

use super::chemins;
use super::marques::RESEAU;
use crate::texte::{a, avant, debut_de_mot, entre, lettre, separe, suit_mot, tant_que};

pub(super) fn ici(c: &[char], i: usize) -> Option<(usize, String)> {
    if !separe(a(c, i)) {
        return None;
    }
    let remplace = |fin: usize| Some((fin, RESEAU.to_string()));
    // `\\?\UNC\serveur` ne peut être que cela, quoi qu'il y ait devant.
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
    if !peut_commencer(c, i) {
        return None;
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
/// le `:` d'une adresse Web, le `?` d'un préfixe (`\\\\?\\UNC`), les points d'un dossier (`..\\x`)
/// ou le `%` d'une variable (`%NOM%\\x`). Derrière tout autre signe, un chemin peut commencer.
fn peut_commencer(c: &[char], i: usize) -> bool {
    match avant(c, i) {
        ':' => {
            let x = avant(c, i - 1);
            let lecteur = x.is_ascii_alphabetic() && i >= 2 && debut_de_mot(c, i - 2);
            let adresse = lettre(x) && a(c, i) == '/';
            !lecteur && !adresse
        }
        '?' => {
            // `\??\`, ou `\\?\` : celui-là a deux séparateurs devant.
            let double = avant(c, i - 1) == '?';
            let devant = if double { i - 2 } else { i - 1 };
            !separe(avant(c, devant)) || (!double && !separe(avant(c, devant - 1)))
        }
        '.' => !points_d_un_dossier(c, i),
        '%' => !chemins::finit_une_variable(c, i),
        x => !separe(x) && !lettre(x),
    }
}

/// Juste avant `i`, `.` ou `..`, seuls au début, derrière un blanc ou un séparateur. Collés à autre
/// chose (`fin.`, `(fin).`), ou plus longs (`...`), les points finissent une phrase.
fn points_d_un_dossier(c: &[char], i: usize) -> bool {
    let debut = if avant(c, i - 1) == '.' { i - 2 } else { i - 1 };
    let devant = avant(c, debut);
    devant == '\0' || devant.is_whitespace() || separe(devant)
}
