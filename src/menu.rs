//! Le petit menu de l'icône (clic droit) : toujours dans le même ordre, avec les mêmes mots et
//! les mêmes icônes dans tous les logiciels (règles : interface Windows 11, point 10).
//!
//! Le calcul vit dans le cœur (`ic_coeur::gestes::menu`, bloc D), avec `Action` ; ce module
//! le reprend à ses chemins.

pub use ic_coeur::gestes::menu::{Action, Choix, LignePetitMenu, lignes, lignes_avec};

// L'ancien nom, gardé pour les logiciels (`docs/MIGRATION.md`, « Les noms d'avant »).
pub use ic_coeur::gestes::menu::LignePetitMenu as Ligne;
