//! Les noms à cacher : le nom de session, le nom du PC, ceux que donne le logiciel.

use super::caches::Nom;
use super::{Caches, Sel, adresses, chemins, marques, numeros};
use crate::texte::{a, avant, debut_de_mot, entre, lettre, mal_lu, suit, tant_que};

pub(super) fn ici(c: &[char], i: usize, caches: &Caches, sel: &Sel) -> Option<(usize, String)> {
    let commence = lettre(a(c, i)) || mal_lu::ici(c, i);
    if !commence || !(debut_de_mot(c, i) || apres_un_signe_code(c, i)) {
        return None;
    }
    let (nom, fin) = caches
        .noms
        .iter()
        .find_map(|nom| Some((nom, ou_finit(c, i, nom)?)))?;
    Some((fin, marques::nom(&sel.empreinte(nom.modele.iter().copied()))))
}

/// Derrière un `%20` (ou un autre signe) d'adresse Web.
fn apres_un_signe_code(c: &[char], i: usize) -> bool {
    let Some(debut) = i.checked_sub(3) else {
        return false;
    };
    let chiffres: String = entre(c, debut + 1, i).iter().collect();
    avant(c, debut + 1) == '%'
        && u8::from_str_radix(&chiffres, 16).is_ok_and(|o| o.is_ascii() && !o.is_ascii_alphanumeric())
}

/// Où finit ce nom s'il est écrit à `i`, en mot entier, ou en nom court (`EXEMPL~1`).
fn ou_finit(c: &[char], i: usize, nom: &Nom) -> Option<usize> {
    // Un chemin, une adresse ou une longue suite hexadécimale collés derrière lui n'en font pas un mot
    // plus long.
    let finit = |fin: &usize| {
        !lettre(a(c, *fin))
            || chemins::ecrit_un_lecteur(c, *fin)
            || adresses::ici(c, *fin).is_some()
            || numeros::longue_suite(c, *fin)
    };
    let entier = suit(c, i, &nom.modele).filter(finit);
    entier.or_else(|| {
        let tilde = suit(c, i, nom.court.as_ref()?)?;
        let fin = tant_que(c, tilde + 1, |x| x.is_ascii_digit());
        (a(c, tilde) == '~' && fin > tilde + 1 && !lettre(a(c, fin))).then_some(fin)
    })
}
