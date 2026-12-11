//! Les mesures communes du volet, du petit menu et des Paramètres (points), écrites une seule
//! fois : tous les logiciels ont le même dessin (règles : interface Windows 11, points 6 et
//! 7). Écrites dans le cœur (`ic_coeur::theme::mesures`, bloc C) et reprises ici.

pub(crate) use ic_coeur::theme::mesures::*;
pub use ic_coeur::theme::mesures::{
    ILLUSTRE_CASES_MAX, LARGEUR_MAX, MENU_ECART, MENU_LIGNE, PARAMETRES_TAILLE, PARAMETRES_TAILLE_MIN,
    PASTILLE_HAUTEUR, PASTILLE_LARGEUR, VOLET_BOUTON, VOLET_TUILE,
};
