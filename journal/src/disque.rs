//! Le disque, derrière un trait pour l'imiter dans les essais. Il fait ce qu'on lui dit : les
//! décisions sont au cœur (`tenue`).

use std::io;
use std::time::Duration;

use crate::plume::LignePrete;

mod vrai;

pub(crate) use vrai::VraiDisque;

/// Le fichier qui dit que les copies d'avant l'adoption sont effacées.
pub(crate) const ADOPTE: &str = "journal-adopte";
/// Celui qui le remplace d'un coup.
pub(crate) const ADOPTE_PROVISOIRE: &str = "journal-adopte-neuf";

/// Ce que contient un fichier.
pub(crate) enum Lu {
    /// Il n'existe pas.
    Absent,
    /// Du texte.
    Texte(String),
    /// Trop gros, un lien, ou autre chose que du texte : il n'est pas à nous.
    Etranger,
    /// On n'a pas pu le lire : un autre programme le tient.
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
    /// Reprend un fichier dont la dernière ligne n'a pas de fin, comme
    /// [`reprendre`](journal_commun_coeur::tenue::reprendre) le décide.
    fn reprendre(&self, nom: &str, logiciel: &'static str) -> io::Result<()>;
    /// Efface ce fichier, s'il existe.
    fn effacer(&self, nom: &str) -> io::Result<()>;
    /// Renomme ce fichier, s'il existe, en remplaçant celui qui a déjà ce nom.
    fn renommer(&self, de: &str, vers: &str) -> io::Result<()>;
    /// Marque ce fichier, s'il existe, de cette date (secondes depuis 1970, celles du bord).
    fn dater(&self, nom: &str, secondes: u64) -> io::Result<()>;
    /// Depuis quand ce fichier n'a pas changé, à cette date (secondes depuis 1970, celles du
    /// bord) ; `None` s'il n'existe pas.
    fn depuis(&self, nom: &str, maintenant: u64) -> Option<Duration>;
    /// Le fichier du sel.
    fn lire_sel(&self) -> Lu;
    /// Le crée, s'il n'existe pas encore (sinon, une erreur) : deux lancements qui le créent en
    /// même temps n'en gardent qu'un. Personne ne le lit à moitié écrit.
    fn creer_sel(&self, texte: &str) -> io::Result<()>;
    /// Le remplace d'un coup.
    fn garder_sel(&self, texte: &str) -> io::Result<()>;
    /// Les copies d'avant l'adoption ont-elles été effacées ?
    fn adopte(&self) -> bool;
    /// Elles viennent de l'être.
    fn adopter(&self) -> io::Result<()>;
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
    /// Sa dernière ligne a-t-elle sa fin ? (S'il est vide, oui.)
    fn bien_fini(&self) -> io::Result<bool>;
    /// Y ajoute une ligne, d'une seule écriture.
    fn ajouter(&mut self, ligne: &LignePrete) -> io::Result<()>;
}
