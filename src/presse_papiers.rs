//! Copier, couper et coller dans les champs de nos fenêtres, avec les autres logiciels (C-142).
//!
//! Sans cela, rien ne sort de nos champs ni n'y entre : egui, sans sa propre bibliothèque de
//! presse-papiers, n'échange qu'avec lui-même. Elle est écartée exprès : elle lit sur le fil des
//! fenêtres, sans limite de temps, et un programme lent y figerait toutes nos fenêtres.
//!
//! Les fenêtres de la bibliothèque ont déjà tout : seul un logiciel qui ouvre sa fenêtre lui-même
//! appelle [`laisser_les_raccourcis`] puis [`brancher`], jamais l'un sans l'autre.
//!
//! Le greffon d'egui et son fil vivent dans `crate::bords::presse_papiers`, ce qui se décide dans
//! le cœur (`ic_coeur::gestes::presse_papiers`) ; repris ici à leur chemin.

pub use crate::bords::presse_papiers::{brancher, laisser_les_raccourcis};
