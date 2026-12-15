//! Les chemins réseau : `\\serveur\partage`, `//serveur/partage`, `\\?\UNC\…`.

use super::chemins;
use super::marques::RESEAU;
use crate::texte::{a, avant, entre, lettre, separe, suit_mot, tant_que};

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
    if serveur - i < 2 || chemins::lecteur(c, serveur) {
        return None;
    }
    let fin = fin_du_serveur(c, serveur)?;
    let partage = tant_que(c, fin, separe);
    if partage > fin && lettre(a(c, partage)) {
        return remplace(chemins::fin(c, partage));
    }
    // `\\serveur` seul en est un ; `//mot` seul, non (un commentaire).
    if !entre(c, i, serveur).contains(&'\\') {
        return None;
    }
    // Un séparateur plus loin dans la phrase : ce mot n'était que le début d'un nom à blancs.
    if chemins::dans_la_phrase(c, fin) > 0 {
        return remplace(chemins::fin(c, fin));
    }
    remplace(fin)
}

/// Où finit le nom du serveur écrit à `i`, son port avec si un partage suit ; `None` si rien n'y
/// ressemble à un serveur. Une adresse IPv6 s'écrit entre crochets.
fn fin_du_serveur(c: &[char], i: usize) -> Option<usize> {
    let fin = if a(c, i) == '[' {
        let adresse = tant_que(c, i + 1, |x| lettre(x) || matches!(x, ':' | '.' | '%'));
        (adresse > i + 1 && a(c, adresse) == ']').then_some(adresse + 1)?
    } else {
        let nom = tant_que(c, i, |x| matches!(x, '_' | '-'));
        lettre(a(c, nom)).then(|| {
            tant_que(c, nom, |x| {
                !separe(x) && !x.is_whitespace() && !r#""'<>|»,;:)]"#.contains(x)
            })
        })?
    };
    let port = tant_que(c, fin + 1, |x| x.is_ascii_digit());
    Some(if a(c, fin) == ':' && separe(a(c, port)) {
        port
    } else {
        fin
    })
}

/// Ni au milieu d'un mot ou d'un chemin aux séparateurs doublés, ni après le `:` d'une adresse Web,
/// le `?` d'un préfixe (`\\\\?\\UNC`) ou les points d'un dossier (`..\\x`). Derrière tout autre
/// signe, un chemin peut commencer.
fn peut_commencer(c: &[char], i: usize) -> bool {
    match avant(c, i) {
        ':' => !(lettre(avant(c, i - 1)) && entre(c, i, i + 2) == ['/', '/']),
        '?' => {
            // `\??\`, ou `\\?\` : celui-là a deux séparateurs devant.
            let double = avant(c, i - 1) == '?';
            let devant = if double { i - 2 } else { i - 1 };
            !separe(avant(c, devant)) || (!double && !separe(avant(c, devant - 1)))
        }
        '.' => !points_d_un_dossier(c, i),
        x => !separe(x) && !lettre(x),
    }
}

/// Juste avant `i`, `.` ou `..`, seuls au début ou derrière un blanc, ou le `.` du préfixe `\\.\`.
/// Collés à autre chose (`fin.`, `(fin).`), ou plus longs (`...`), les points finissent une phrase.
fn points_d_un_dossier(c: &[char], i: usize) -> bool {
    let deux = avant(c, i - 1) == '.';
    let debut = if deux { i - 2 } else { i - 1 };
    let devant = avant(c, debut);
    let prefixe = !deux && separe(devant) && separe(avant(c, debut - 1));
    devant == '\0' || devant.is_whitespace() || prefixe
}
