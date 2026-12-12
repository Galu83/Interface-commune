//! Le journal commun : le fichier où un logiciel note ce qui lui arrive, tenu à sa place
//! (`docs/ORGANIGRAMME-JOURNAL.md`, `journal/LISEZ-MOI.md`).
//!
//! Noter ne fait jamais attendre : le message est déposé, un fil à part le nettoie et l'écrit.
//! Rien n'atteint le disque sans passer au nettoyage, même pendant un plantage.
//!
//! ```no_run
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! use journal_commun::{Journal, ReglagesDuJournal};
//!
//! let dossier = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
//! let reglages = ReglagesDuJournal::new("Exemple", "1.2.3", dossier.join("Exemple"), "exemple.log")
//!     .copies(&["exemple.log.1"]);
//! let journal = Journal::ouvrir(reglages)?;
//! journal.info("demarrage", "version 1.2.3");
//!
//! // Une fois sûr d'être seul (après le contrôle de la seconde copie) :
//! journal.devenir_principal();
//!
//! // Un nom qui désignerait l'utilisateur ; un message jamais lu au-delà du nettoyage.
//! if let Err(refus) = journal.cacher("Casque de Zoé") {
//!     journal.attention("appareils", format!("un nom n'est pas caché : {refus:?}"));
//! }
//!
//! // « Signaler un problème », jamais sur le fil des fenêtres : un texte que l'utilisateur relit
//! // en entier.
//! let texte = journal.rapport("le son s'est coupé");
//! # drop(texte);
//!
//! // À la fin, surtout avant `process::exit`.
//! journal.arreter();
//! # Ok(())
//! # }
//! ```

#![cfg(windows)]
#![deny(unsafe_code)]

mod bord;
mod disque;
mod ecrivain;
mod fil;
mod journal;
mod noms;
mod partage;
mod plantage;
mod plume;
mod reglages;
mod relecture;
mod sel;

#[cfg(test)]
mod essais;

#[cfg(any(test, feature = "essais"))]
pub use bord::{Bord, Compte};
pub use journal::Journal;
pub use reglages::{Refus, ReglagesDuJournal};

pub use journal_commun_coeur::forme::{Heure, LigneDuJournal, NiveauDeLigne, relire};
#[cfg(any(test, feature = "essais"))]
pub use journal_commun_coeur::nettoyage::DossierDuProfil;
pub use journal_commun_coeur::nettoyage::NomRefuse;
#[cfg(any(test, feature = "essais"))]
pub use journal_commun_coeur::rapport::Windows;
pub use journal_commun_coeur::tenue::DETAILLE_SECONDES;
