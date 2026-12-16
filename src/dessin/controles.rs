//! Les contrôles communs à la façon de Windows 11 : lignes, boutons, interrupteurs, champ de
//! raccourci, titres, cartes, section repliable, bandeau, état, bouton sensible. Repris un à un par
//! [`crate::dessin`].

mod base;
mod cartes;
mod interrupteur;
mod raccourci;
mod sensible;

pub use base::{Genre, bouton, bouton_icone, focus, icone, ligne_de, ligne_menu};
pub(crate) use base::{contour_de_focus, largeur_ligne, ligne, ligne_menu_grasse};
pub use cartes::{
    bandeau, cadre_carte, carte, carte_chevron, carte_info, carte_large, etat, titre_page, titre_section,
};
pub(crate) use cartes::{entete_section, etat_long, place_des_boutons};
pub use interrupteur::{RACCOURCI_PARAMETRES, interrupteur, interrupteur_ecrit, roue_parametres};
pub use raccourci::{Saisie, champ_raccourci, raccourci_de};
pub use sensible::sensible;
pub(crate) use sensible::{brancher, entree_valide, noter_les_refus};
