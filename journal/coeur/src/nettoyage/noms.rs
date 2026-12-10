//! Les noms à cacher : le nom de session, le nom du PC, ceux que donne le logiciel.

use super::caches::Nom;
use super::{Caches, Sel, marques};
use crate::texte::{a, debut_de_mot, lettre, suit, tant_que};

pub(super) fn ici(c: &[char], i: usize, caches: &Caches, sel: &Sel) -> Option<(usize, String)> {
    if !lettre(a(c, i)) || !debut_de_mot(c, i) {
        return None;
    }
    let (nom, fin) = caches
        .noms
        .iter()
        .find_map(|nom| Some((nom, ou_finit(c, i, nom)?)))?;
    Some((fin, marques::nom(&sel.empreinte(nom.modele.iter().copied()))))
}

/// Où finit ce nom s'il est écrit à `i`, en mot entier, ou en nom court (`EXEMPL~1`).
fn ou_finit(c: &[char], i: usize, nom: &Nom) -> Option<usize> {
    let entier = suit(c, i, &nom.modele).filter(|fin| !lettre(a(c, *fin)));
    entier.or_else(|| {
        let tilde = suit(c, i, nom.court.as_ref()?)?;
        let fin = tant_que(c, tilde + 1, |x| x.is_ascii_digit());
        (a(c, tilde) == '~' && fin > tilde + 1 && !lettre(a(c, fin))).then_some(fin)
    })
}
