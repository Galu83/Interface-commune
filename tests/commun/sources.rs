//! Les fichiers source du dépôt, pour les essais qui les lisent (`tests/etages.rs`,
//! `tests/boutons_rouges.rs`).

use std::fs;
use std::path::{Path, PathBuf};

/// Tous les fichiers `.rs` sous un dossier (aucun s'il n'existe pas).
pub fn sources(dossier: &Path) -> Vec<PathBuf> {
    let mut trouves = Vec::new();
    let Ok(entrees) = fs::read_dir(dossier) else {
        return trouves;
    };
    for entree in entrees.flatten() {
        let chemin = entree.path();
        if chemin.is_dir() {
            trouves.extend(sources(&chemin));
        } else if chemin.extension().is_some_and(|e| e == "rs") {
            trouves.push(chemin);
        }
    }
    trouves
}
