//! Le second processus des essais : un logiciel inventé qui tient son journal. Rien n'est lu sur le
//! PC : l'heure, les noms et les dossiers sont imposés.
//!
//! `journal-essai <dossier> <scène> [arguments]` ; il quitte avec 0 si tout s'est passé comme
//! prévu.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    reason = "un programme d'essai : un plantage est justement ce qu'il essaie"
)]

// Le journal n'existe que sous Windows : ailleurs, ce programme ne fait rien, mais il se construit
// (la CI compile et essaie le paquet sous Linux, DECISIONS.md n° 14).
#[cfg(windows)]
mod scenes;

#[cfg(windows)]
fn main() {
    scenes::main();
}

#[cfg(not(windows))]
fn main() {}
