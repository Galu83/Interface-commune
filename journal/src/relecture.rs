//! Les dernières lignes, relues dans les fichiers au moment du rapport : ce qu'un autre programme
//! vient d'écrire y est, ce qu'il vient d'effacer n'y est plus.

use journal_commun_coeur::forme::relire;
use journal_commun_coeur::rapport::LIGNES_MAX;
use journal_commun_coeur::tenue::{ContenuLu, Noms, reconnaitre};

use crate::disque::{Disque, Lu};

/// Les dernières lignes ordinaires, de la plus vieille à la plus récente ; `None` si le journal ne
/// se lit pas, ou si toutes ses lignes n'ont pas été nettoyées.
pub(crate) fn dernieres(disque: &dyn Disque, noms: &Noms, logiciel: &'static str) -> Option<Vec<String>> {
    let mut lignes = les_notres(disque, noms.journal(), logiciel)?;
    // Il vient peut-être de tourner.
    if lignes.len() < LIGNES_MAX
        && let Some(copie) = noms.copies().first()
        && let Some(mut avant) = les_notres(disque, copie, logiciel)
    {
        avant.append(&mut lignes);
        lignes = avant;
    }
    Some(lignes.split_off(lignes.len().saturating_sub(LIGNES_MAX)))
}

/// Les lignes d'un fichier, s'il est à nous.
fn les_notres(disque: &dyn Disque, nom: &str, logiciel: &'static str) -> Option<Vec<String>> {
    let texte = match disque.lire(nom) {
        Lu::Absent => return Some(Vec::new()),
        Lu::Texte(t) => t,
        Lu::Etranger | Lu::Illisible => return None,
    };
    match reconnaitre(&texte, logiciel) {
        ContenuLu::Rien => Some(Vec::new()),
        ContenuLu::ANous => {
            let lignes = texte.lines().filter(|l| relire(l).is_some());
            Some(lignes.map(str::to_string).collect())
        }
        ContenuLu::Inconnu | ContenuLu::Illisible => None,
    }
}
