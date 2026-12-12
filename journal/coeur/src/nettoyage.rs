//! Le nettoyage : retirer d'un message tout ce qui mènerait à l'utilisateur ou à son matériel.
//!
//! Les règles passent toujours dans le même ordre (un fichier chacune) : appareils Windows,
//! chemins réseau, dossiers et chemins, adresses, numéros, noms ; puis seulement le message trop
//! long est coupé. Dans le doute, on remplace.
//!
//! [`Nettoye`] ne se fabrique qu'ici, et [`crate::composer`] n'accepte que lui : écrire une ligne
//! qui n'est pas nettoyée ne se compile pas.

mod adresses;
mod appareils;
mod caches;
mod chemins;
pub(crate) mod marques;
mod noms;
mod numeros;
mod plantage;
mod reseau;

pub use caches::{Caches, DossierDuProfil, NOMS_MAX, NomRefuse, Sel};
pub use plantage::{plantage, sans_citations};

use crate::texte::{couper, remplacer, visibles};

/// Le message le plus long gardé, en caractères (coupé **après** le nettoyage) : la ligne la plus
/// longue, qu'il ne peut pas dépasser.
pub const MESSAGE_MAX: usize = crate::forme::LIGNE_MAX;

/// Le texte le plus long donné au nettoyage, en octets (64 Kio) : voir [`borner`].
pub const ENTREE_MAX: usize = 64 * 1024;

/// Les passages au plus : ce que retire une règle peut en découvrir une autre ; presque toujours,
/// le deuxième passage ne trouve plus rien.
const PASSAGES: usize = 4;

/// Un message nettoyé. Seul ce module sait en fabriquer un : le compilateur empêche d'écrire au
/// journal une ligne qui n'est pas passée par lui.
///
/// ```compile_fail
/// let n = journal_commun_coeur::Nettoye("pas nettoyé".to_string()); // refusé : champ privé
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Nettoye(String);

impl Nettoye {
    /// Le texte nettoyé.
    pub fn texte(&self) -> &str {
        &self.0
    }

    /// La ligne qui remplace un message de plantage quand les noms à cacher manquent : le fichier
    /// du code (sans son dossier) et la ligne, rien de ce que dit le message.
    pub fn plantage_seul(fichier: &str, ligne: u32) -> Nettoye {
        Nettoye(plantage::lieu(fichier, ligne))
    }

    /// Le bilan d'une erreur répétée (`fois` s'ajoute à un message déjà nettoyé).
    pub(crate) fn repete(&self, fois: u64) -> Nettoye {
        Nettoye(couper(&format!("répété {fois} fois : {}", self.0), MESSAGE_MAX))
    }

    /// La ligne qui dit combien de plantages ont été passés sous silence.
    pub(crate) fn plantages(combien: u64) -> Nettoye {
        Nettoye(if combien > 1 {
            format!("{combien} autres plantages, non notés")
        } else {
            "1 autre plantage, non noté".to_string()
        })
    }

    /// La ligne qui dit combien de lignes n'ont pas pu être écrites.
    pub(crate) fn perdues(lignes: u64) -> Nettoye {
        Nettoye(if lignes > 1 {
            format!("{lignes} lignes perdues")
        } else {
            "1 ligne perdue".to_string()
        })
    }
}

/// Un texte de 64 Kio au plus, coupé à un blanc : ce que l'appelant fait, sans attendre, avant de
/// déposer un message. Jamais au milieu d'un mot : la moitié d'un nom ou d'un numéro ne se
/// reconnaîtrait plus. Un mot seul plus long que cela n'est pas gardé.
pub fn borner(texte: &str) -> &str {
    if texte.len() <= ENTREE_MAX {
        return texte;
    }
    let fin = (0..=ENTREE_MAX)
        .rev()
        .find(|n| texte.is_char_boundary(*n))
        .unwrap_or(0);
    texte
        .get(..fin)
        .and_then(|debut| debut.rsplit_once(char::is_whitespace))
        .map_or("(texte trop long, non gardé)", |(garde, _)| garde)
}

/// Le message nettoyé : `caches` dit les dossiers et les noms de ce PC à remplacer, `sel` entre
/// dans les empreintes. Nettoyer un message déjà nettoyé ne change plus rien.
pub fn nettoyer(texte: &str, caches: &Caches, sel: &Sel) -> Nettoye {
    let mut propre = visibles(texte);
    for _ in 0..PASSAGES {
        let passe = un_passage(&propre, caches, sel);
        if passe == propre {
            break;
        }
        propre = passe;
    }
    Nettoye(couper(&propre, MESSAGE_MAX))
}

/// Toutes les règles, une fois, dans l'ordre de l'organigramme.
fn un_passage(texte: &str, caches: &Caches, sel: &Sel) -> String {
    let t = remplacer(texte, |c, i| appareils::ici(c, i, sel));
    let t = remplacer(&t, reseau::ici);
    let t = remplacer(&t, |c, i| {
        chemins::dossier_connu(c, i, caches).or_else(|| chemins::ici(c, i))
    });
    let t = remplacer(&t, adresses::ici);
    let t = remplacer(&t, |c, i| numeros::ici(c, i, sel));
    remplacer(&t, |c, i| noms::ici(c, i, caches, sel))
}
