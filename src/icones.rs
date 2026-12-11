//! Les icônes communes : des caractères de Segoe Fluent Icons (Windows 11), qui existent
//! aussi dans Segoe MDL2 Assets (Windows 10, le repli). Un test vérifie chacune dans les deux
//! polices (`tests/polices.rs`). Écrites dans le cœur (`ic_coeur::theme::icones`, bloc C) et
//! reprises ici.
//!
//! Un logiciel ajoute les siennes dans son propre fichier d'icônes, et les fait vérifier par
//! [`crate::verification`].

pub(crate) use ic_coeur::theme::icones::*;
pub use ic_coeur::theme::icones::{ATTENTION, CHEVRON, ECLAIR, REGLAGES, TOUTES};
