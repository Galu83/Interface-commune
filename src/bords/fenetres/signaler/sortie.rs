//! Ce que la fenêtre « Signaler un problème » demande à Windows, et que les essais imitent
//! ([`Bord`]) : un fil à part, le presse-papiers, la boîte « Enregistrer sous », le disque. Ce qu'on
//! y fait passer (les octets, les marques, le nom) est dans le cœur
//! (`ic_coeur::gestes::signaler::sortie`).

use std::path::{Path, PathBuf};

use crate::bords::fenetres::autres::AutresFenetres;
use crate::bords::systeme::{enregistrer_sous, presse_papiers};

pub(super) type Travail = Box<dyn FnOnce() + Send>;

/// Où enregistrer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Destination {
    Fichier(PathBuf),
    Annulee,
    /// La boîte « Enregistrer sous » n'a pas pu s'ouvrir.
    Refusee,
}

pub(super) trait Bord: Send + Sync {
    /// Fait ce travail sur un fil à part ; `false` : le fil n'a pas pu être lancé.
    fn lancer(&self, nom: &str, travail: Travail) -> bool;
    /// Copie ce texte, marqué « ni historique ni en ligne ».
    fn copier(&self, texte: &str) -> bool;
    /// Demande à l'utilisateur où enregistrer.
    fn destination(&self, proprietaire: Option<isize>, nom: &str, genre: &str) -> Destination;
    fn ecrire(&self, fichier: &Path, octets: &[u8]) -> bool;
    /// Une image de la fenêtre : un travail est fini.
    fn redessiner(&self);
}

/// Le vrai bord.
pub(super) struct BordWindows {
    pub(super) autres: AutresFenetres,
}

impl Bord for BordWindows {
    fn lancer(&self, nom: &str, travail: Travail) -> bool {
        std::thread::Builder::new()
            .name(nom.into())
            .spawn(travail)
            .is_ok()
    }

    fn copier(&self, texte: &str) -> bool {
        presse_papiers::copier(texte)
    }

    fn destination(&self, proprietaire: Option<isize>, nom: &str, genre: &str) -> Destination {
        match enregistrer_sous::demander(proprietaire, nom, genre) {
            Ok(Some(fichier)) => Destination::Fichier(fichier),
            Ok(None) => Destination::Annulee,
            Err(_) => Destination::Refusee,
        }
    }

    fn ecrire(&self, fichier: &Path, octets: &[u8]) -> bool {
        ecrire(fichier, octets)
    }

    fn redessiner(&self) {
        self.autres.redessiner();
    }
}

/// Écrit le fichier choisi (Windows a déjà demandé s'il fallait en remplacer un).
pub(super) fn ecrire(fichier: &Path, octets: &[u8]) -> bool {
    std::fs::write(fichier, octets).is_ok()
}
