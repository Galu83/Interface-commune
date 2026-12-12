//! Un dossier d'essai à soi, effacé quand l'essai finit, même en échec : sa garde l'efface en
//! disparaissant (`Drop`), panique comprise.

use std::path::{Path, PathBuf};

#[path = "dossier.rs"]
mod dossier;

/// Le dossier `.local/essais/<nom>-<numéro du processus>` du dépôt, vide au départ, effacé à la
/// fin de l'essai.
pub struct DossierDEssai(PathBuf);

impl DossierDEssai {
    /// Crée le dossier (un reste d'un essai d'avant est d'abord effacé).
    pub fn nouveau(nom: &str) -> DossierDEssai {
        let d = dossier::dossier_des_essais(&format!("{nom}-{}", std::process::id()));
        // Un dossier absent n'est pas une faute : il n'y a rien à effacer.
        std::fs::remove_dir_all(&d).unwrap_or_default();
        std::fs::create_dir_all(&d).expect("dossier d'essai");
        DossierDEssai(d)
    }

    /// Son chemin.
    pub fn chemin(&self) -> &Path {
        &self.0
    }
}

impl Drop for DossierDEssai {
    fn drop(&mut self) {
        // Un reste de dossier (déjà effacé par l'essai, fichier encore ouvert) ne gêne pas.
        std::fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}
