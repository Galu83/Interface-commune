//! Bloc C, le thème et les mesures (`docs/ORGANIGRAMME.md`, §3.1) : des valeurs, et une seule
//! décision, celle de suivre Windows.
//!
//! - la palette Fluent claire et sombre, les couleurs d'état, l'accent ([`Palette`]) ;
//! - les 10 couleurs des pastilles ([`couleurs_pastilles`]) et la lettre lisible sur chacune
//!   ([`couleur_lettre`]) ;
//! - la taille du texte et les arrondis ([`TAILLE_TEXTE`], [`ARRONDI_CARTE`]…) ;
//! - les mesures du volet, du petit menu et des Paramètres ([`mesures`]) ;
//! - les glyphes des icônes communes ([`icones`]) ; ce qu'un carré coloré montre, logo ou
//!   lettre ([`marque`]), ce qu'une case d'écran montre, où débranchée et pas vue l'emportent
//!   sur la veille ([`vue_case`]), et le texte lisible sur une zone ([`texte_sur`]) ;
//! - le ton d'un texte ou d'un bandeau, sa couleur et son glyphe ([`Ton`]) ;
//! - l'animation d'ouverture et de fermeture, et sa courbe ([`ouverture`], [`fermeture`],
//!   [`avancer`]) ;
//! - **suivre Windows** : relire le clair ou sombre et l'accent quand Windows prévient, ou toutes
//!   les 2 s si personne ne l'écoute, et changer la palette dès qu'ils changent, sauf thème
//!   imposé (C-90, C-127, [`est_un_message_du_theme`], [`suite_d_une_image`], [`relu`]) ;
//! - ce que veulent dire les valeurs du registre lues par les bords ([`choix_du_registre`],
//!   bloc L) et le choix des polices de Windows 11 ou de Windows 10 ([`polices`], C-92, bloc L).
//!
//! Ce qui n'est pas ici : lire Windows (bloc L), lire les fichiers des polices (bloc L), donner ces
//! couleurs à egui (bloc F, `interface_commune::apparence`). L'instant n'est jamais lu ici : le
//! temps écoulé arrive en paramètre.
//!
//! `interface-commune` reprend ces éléments à leurs chemins d'aujourd'hui (`theme`, `mesures`,
//! `icones`, `apparence::RELECTURE`, `apparence::couleurs_pastilles`, `couleurs::palette`,
//! `pastilles::couleur_lettre`).

mod animation;
mod couleurs;
#[cfg(test)]
mod essais;
#[cfg(test)]
mod essais_pastilles;
mod formes;
pub mod icones;
mod marque;
pub mod mesures;
pub mod polices;
mod registre;
mod relecture;
mod tailles;
mod ton;

pub use animation::{
    FERMETURE_FONDU_MS, Image, OUVERTURE_FONDU_MS, OUVERTURE_OPACITE_DE_DEPART, PAS_MAX, Surface, avancer,
    fermeture, ouverture, ralenti_a_l_arrivee,
};
pub use couleurs::{ChoixWindows, Palette, Rgb, contraste, couleur_lettre, couleurs_pastilles};
pub use formes::couverture;
pub use marque::{
    EtatCase, Marque, OPACITE_DEBRANCHE, VueCase, couleurs_pas_vue, etat_montre, marque, texte_sur, vue_case,
};
pub use registre::choix_du_registre;
pub use relecture::{
    RELECTURE, SuiteDUneImage, est_un_message_du_theme, faut_relire, impose, relu, suite_d_une_image,
};
pub use tailles::{
    ARRONDI_CARTE, ARRONDI_CONTROLE, TAILLE_EXPLICATION, TAILLE_PETIT, TAILLE_SECTION, TAILLE_TEXTE,
    TAILLE_TITRE, TAILLE_TITRE_VOLET,
};
pub use ton::{
    Ton, couleur_du_ton, couleur_glyphe_bandeau, fond_bandeau, glyphe_du_ton, glyphe_sous_ligne,
    style_sous_ligne,
};
