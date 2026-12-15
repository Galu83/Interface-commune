//! Ce qu'un logiciel dit de son journal, une fois, à l'ouverture.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use journal_commun_coeur::tenue::Noms;

use crate::bord::{Bord, BordWindows, Compte};
use crate::{disque, sel};

/// Le nom de fichier le plus long accepté.
const NOM_MAX: usize = 64;

/// Les noms que Windows garde pour lui.
const RESERVES: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9",
    "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// La déclaration du journal (contrat `JOURNAUX_PARTAGES` de KVMSoft).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Declaration {
    /// `<nom>.json`.
    pub(crate) nom: &'static str,
    pub(crate) installe: bool,
}

/// Les réglages d'un journal.
#[derive(Clone)]
pub struct ReglagesDuJournal {
    pub(crate) logiciel: &'static str,
    pub(crate) version: &'static str,
    pub(crate) dossier: PathBuf,
    pub(crate) journal: &'static str,
    pub(crate) copies: &'static [&'static str],
    pub(crate) declaration: Option<Declaration>,
    pub(crate) detaille: Option<u64>,
    pub(crate) bord: Arc<dyn Bord>,
}

/// Le dossier contient le nom de l'utilisateur : il ne s'affiche pas.
impl fmt::Debug for ReglagesDuJournal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReglagesDuJournal")
            .field("logiciel", &self.logiciel)
            .field("journal", &self.journal)
            .finish_non_exhaustive()
    }
}

/// Pourquoi le journal ne s'ouvre pas. Les trois premiers sont des erreurs du code, à corriger avant
/// de livrer ; les deux derniers tiennent à la façon dont le logiciel est lancé, et il continue
/// sans journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refus {
    /// Le dossier n'est pas un chemin complet.
    Dossier,
    /// Ce nom n'est pas un simple nom de fichier (lettres sans accent, chiffres, `.`, `_`, `-`).
    Nom(&'static str),
    /// Deux des fichiers auraient ce nom.
    NomEnDouble(&'static str),
    /// Le logiciel est lancé « en tant qu'administrateur » : il écrirait et effacerait, avec des
    /// droits plus grands que les siens, dans un dossier que tout programme de l'utilisateur
    /// peut changer.
    Eleve,
    /// C'est un service de Windows : de même, et rien de ce qu'il cacherait ne serait à
    /// l'utilisateur.
    Service,
}

impl fmt::Display for Refus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dossier => f.write_str("le dossier du journal doit être un chemin complet"),
            Self::Nom(nom) => write!(f, "« {nom} » n'est pas un nom de fichier simple"),
            Self::NomEnDouble(nom) => write!(f, "« {nom} » désigne deux fichiers du journal"),
            Self::Eleve => f.write_str("pas de journal pour un programme lancé en administrateur"),
            Self::Service => f.write_str("pas de journal pour un service de Windows"),
        }
    }
}

impl std::error::Error for Refus {}

impl ReglagesDuJournal {
    /// Le journal `journal` (un nom de fichier) de ce logiciel, dans son dossier de données.
    /// `version` n'apparaît que dans le rapport.
    pub fn new(
        logiciel: &'static str,
        version: &'static str,
        dossier: impl Into<PathBuf>,
        journal: &'static str,
    ) -> Self {
        Self {
            logiciel,
            version,
            dossier: dossier.into(),
            journal,
            copies: &[],
            declaration: None,
            detaille: None,
            bord: Arc::new(BordWindows::new()),
        }
    }

    /// Les noms des anciens journaux gardés, du plus récent au plus vieux (un ou deux).
    #[must_use]
    pub fn copies(mut self, copies: &'static [&'static str]) -> Self {
        self.copies = copies;
        self
    }

    /// Le logiciel dit où est son journal, dans `<nom>.json`, au dossier des déclarations
    /// ([`DOSSIER`](journal_commun_coeur::tenue::declaration::DOSSIER)) ; `installe` :
    /// `false` pour une copie d'essai, qui ne se déclare pas. Le retirer à la désinstallation
    /// reste à l'installateur.
    #[must_use]
    pub fn declarer(mut self, nom: &'static str, installe: bool) -> Self {
        self.declaration = Some(Declaration { nom, installe });
        self
    }

    /// Le mode détaillé, tel que les réglages du logiciel l'ont gardé : allumé à `depuis`
    /// (secondes depuis 1970), ou éteint. Il s'éteint seul au bout de 24 h.
    #[must_use]
    pub fn detaille(mut self, depuis: Option<u64>) -> Self {
        self.detaille = depuis;
        self
    }

    /// Dans un essai (fonctionnalité `essais`) : des valeurs imposées, à la place de celles de ce PC.
    #[cfg(any(test, feature = "essais"))]
    #[must_use]
    pub fn bord(mut self, bord: impl Bord) -> Self {
        self.bord = Arc::new(bord);
        self
    }

    /// Les fichiers que le journal a le droit de toucher ; ou pourquoi il ne s'ouvre pas.
    pub(crate) fn accepter(&self) -> Result<Noms, Refus> {
        let noms = self.noms()?;
        match self.bord.compte() {
            Compte::Utilisateur => Ok(noms),
            Compte::Eleve => Err(Refus::Eleve),
            Compte::Service => Err(Refus::Service),
        }
    }

    /// Les fichiers que le journal a le droit de toucher.
    fn noms(&self) -> Result<Noms, Refus> {
        if !Path::new(&self.dossier).is_absolute() {
            return Err(Refus::Dossier);
        }
        if let Some(d) = self.declaration.filter(|d| !simple(d.nom)) {
            return Err(Refus::Nom(d.nom));
        }
        let noms = Noms::new(self.journal, self.copies);
        let mut pris = vec![
            noms.ancien().to_ascii_lowercase(),
            noms.detaille().to_ascii_lowercase(),
            sel::FICHIER.to_string(),
            sel::PROVISOIRE.to_string(),
            disque::ADOPTE.to_string(),
            disque::ADOPTE_PROVISOIRE.to_string(),
        ];
        for nom in [self.journal].into_iter().chain(self.copies.iter().copied()) {
            if !simple(nom) {
                return Err(Refus::Nom(nom));
            }
            let bas = nom.to_ascii_lowercase();
            if pris.contains(&bas) {
                return Err(Refus::NomEnDouble(nom));
            }
            pris.push(bas);
        }
        Ok(noms)
    }
}

/// Un simple nom de fichier : ni dossier, ni flux (`:`), ni nom que Windows lirait autrement.
fn simple(nom: &str) -> bool {
    let bas = nom.to_ascii_lowercase();
    let tronc = bas.split('.').next().unwrap_or_default();
    nom.len() <= NOM_MAX
        && !nom.starts_with('.')
        && !nom.ends_with('.')
        && nom.chars().any(|x| x.is_ascii_alphanumeric())
        && nom
            .chars()
            .all(|x| x.is_ascii_alphanumeric() || matches!(x, '.' | '_' | '-'))
        && !RESERVES.contains(&tronc)
}

#[cfg(test)]
mod essais {
    use super::*;

    fn noms(dossier: &str, journal: &'static str, copies: &'static [&'static str]) -> Result<(), Refus> {
        ReglagesDuJournal::new("Exemple", "1", dossier, journal)
            .copies(copies)
            .noms()
            .map(|_| ())
    }

    /// Rien ne s'écrit ni ne s'efface hors du dossier, ni sous deux noms confondus.
    #[test]
    fn les_noms_sont_de_simples_noms_de_fichier() {
        let ici = r"C:\Exemple";
        assert_eq!(noms(ici, "log.txt", &["log.old.txt", "log.2"]), Ok(()));
        assert_eq!(noms("Exemple", "log.txt", &[]), Err(Refus::Dossier));
        for mauvais in [
            "",
            "..",
            ".",
            r"..\log.txt",
            "a/log.txt",
            "C:log.txt",
            "log.txt:flux",
            "log.txt.",
            "nul.txt",
            "journal é.txt",
        ] {
            assert_eq!(noms(ici, mauvais, &[]), Err(Refus::Nom(mauvais)));
        }
        assert_eq!(noms(ici, "a", &["..\\b"]), Err(Refus::Nom("..\\b")));
        for double in [
            "LOG.txt",
            "log.txt-ancien",
            "log.txt-detaille",
            "journal-sel",
            "journal-adopte",
            "Journal-Adopte-neuf",
        ] {
            let copies: &'static [&'static str] = Box::leak(Box::new([double]));
            assert_eq!(noms(ici, "log.txt", copies), Err(Refus::NomEnDouble(double)));
        }
        let declare = ReglagesDuJournal::new("Exemple", "1", ici, "log.txt").declarer(r"..\x", true);
        assert_eq!(declare.noms(), Err(Refus::Nom(r"..\x")));
    }
}
