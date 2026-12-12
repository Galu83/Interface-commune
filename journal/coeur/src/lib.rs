//! Le cœur du journal commun (`docs/ORGANIGRAMME-JOURNAL.md`) : ce qui décide, sans jamais
//! toucher au PC. Ni disque, ni horloge, ni variable d'environnement, ni état global : l'heure,
//! les noms à cacher et le sel sont donnés ; ce qu'il y a à faire est rendu.
//!
//! - [`nettoyage`] : retirer d'un message tout ce qui mènerait à l'utilisateur. Lui seul
//!   fabrique un [`Nettoye`] ;
//! - [`forme`] : composer une ligne (d'un [`Nettoye`] seulement) et la relire ;
//! - [`repetitions`] : une même erreur n'est écrite qu'une fois ;
//! - [`tenue`] : que faire des fichiers et de la déclaration ;
//! - [`rapport`] : le texte de « Signaler un problème ».

#![forbid(unsafe_code)]

pub mod forme;
pub mod nettoyage;
pub mod rapport;
pub mod repetitions;
pub mod tenue;
mod texte;

pub use forme::{Heure, LigneDuJournal, NiveauDeLigne, composer, relire};
pub use nettoyage::{Caches, Nettoye, Sel, borner, nettoyer};
pub use rapport::Rapport;
pub use repetitions::Repetitions;
