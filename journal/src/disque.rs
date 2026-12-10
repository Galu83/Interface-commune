//! Le disque, derrière un trait pour l'imiter dans les essais. Il fait ce qu'on lui dit : les
//! décisions sont au cœur (`tenue`).

use std::io;
use std::time::Duration;

use crate::plume::LignePrete;

mod vrai;

pub(crate) use vrai::VraiDisque;

/// Ce que contient un fichier.
pub(crate) enum Lu {
    /// Il n'existe pas.
    Absent,
    /// Du texte.
    Texte(String),
    /// Refusé, trop gros, un lien, ou autre chose que du texte.
    Illisible,
}

/// Le disque. Les noms sont ceux des fichiers du journal, dans son dossier ; tout autre est
/// refusé.
pub(crate) trait Disque: Send + Sync {
    /// Lit un fichier en entier.
    fn lire(&self, nom: &str) -> Lu;
    /// Ouvre un fichier déjà là pour y ajouter des lignes.
    fn ouvrir(&self, nom: &str) -> io::Result<Box<dyn Ouvert>>;
    /// Crée ce fichier s'il n'existe pas, et y écrit notre première ligne s'il est vide.
    fn commencer(&self, nom: &str, logiciel: &'static str) -> io::Result<()>;
    /// Efface ce fichier, s'il existe.
    fn effacer(&self, nom: &str) -> io::Result<()>;
    /// Renomme ce fichier, s'il existe, en remplaçant celui qui a déjà ce nom.
    fn renommer(&self, de: &str, vers: &str) -> io::Result<()>;
    /// Marque ce fichier, s'il existe, de la date de maintenant.
    fn dater(&self, nom: &str) -> io::Result<()>;
    /// Depuis quand ce fichier n'a pas changé ; `None` s'il n'existe pas.
    fn depuis(&self, nom: &str) -> Option<Duration>;
    /// Le fichier du sel.
    fn lire_sel(&self) -> Lu;
    /// Le remplace d'un coup.
    fn garder_sel(&self, texte: &str) -> io::Result<()>;
    /// La déclaration du journal.
    fn lire_declaration(&self) -> Lu;
    /// La remplace d'un coup.
    fn poser_declaration(&self, texte: &str) -> io::Result<()>;
    /// L'efface.
    fn retirer_declaration(&self) -> io::Result<()>;
    /// Le chemin complet du journal, s'il est de l'Unicode.
    fn chemin_du_journal(&self) -> Option<&str>;
}

/// Un fichier ouvert pour y ajouter des lignes.
pub(crate) trait Ouvert: Send {
    /// Sa taille.
    fn taille(&self) -> io::Result<u64>;
    /// Y ajoute une ligne, d'une seule écriture.
    fn ajouter(&mut self, ligne: &LignePrete) -> io::Result<()>;
}
