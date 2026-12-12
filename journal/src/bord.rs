//! Ce que le PC dit au journal : l'heure, ce qu'il faut cacher, la version de Windows, le hasard.
//! Derrière un trait, pour que ces valeurs s'imposent dans un essai.

use std::path::{Path, PathBuf};
use std::time::Duration;

use journal_commun_coeur::forme::Heure;
use journal_commun_coeur::nettoyage::{Caches, DossierDuProfil};
use journal_commun_coeur::rapport::Windows;

mod appels;
mod ce_pc;

pub use ce_pc::BordWindows;

/// Le compte sous lequel ce programme tourne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compte {
    /// Celui de l'utilisateur, sans droits de plus.
    Utilisateur,
    /// « En tant qu'administrateur » : élevé par Windows (UAC).
    Eleve,
    /// Un service de Windows.
    Service,
}

/// Ce que le PC dit au journal : [`BordWindows`] pour de vrai, des valeurs imposées dans un
/// essai. Aucune réponse par défaut : un essai qui l'oublie ne cacherait pas tout.
pub trait Bord: Send + Sync + 'static {
    /// L'heure locale.
    fn heure(&self) -> Heure;

    /// Les secondes depuis 1970.
    fn secondes(&self) -> u64;

    /// Le temps écoulé depuis un départ quelconque ; il ne recule pas. Toute attente bornée du
    /// journal (un verrou, un fil, les noms) se mesure à lui : rien d'autre ne lit l'horloge.
    fn ecoule(&self) -> Duration;

    /// Les dossiers du profil, à cacher. Leurs autres écritures (chemin court, chemin réel d'un
    /// lien) sont cherchées par le journal.
    fn dossiers(&self) -> Vec<(PathBuf, DossierDuProfil)>;

    /// Les noms à cacher d'office, ceux que Windows connaît tout de suite.
    fn noms(&self) -> Vec<String>;

    /// Ceux qui peuvent se faire attendre longtemps (un domaine injoignable).
    fn noms_lents(&self) -> Vec<String>;

    /// Le compte sous lequel ce programme tourne.
    fn compte(&self) -> Compte;

    /// La version de Windows.
    fn windows(&self) -> Windows;

    /// Seize octets au hasard, que personne ne peut deviner.
    fn hasard(&self) -> Option<[u8; 16]>;

    /// Le dossier des déclarations (contrat `JOURNAUX_PARTAGES`).
    fn declarations(&self) -> Option<PathBuf>;
}

/// Ce qu'il faut cacher sur ce PC.
pub(crate) struct ACacher {
    dossiers: Vec<(String, DossierDuProfil)>,
    noms: Vec<String>,
}

impl ACacher {
    /// Interroge le PC.
    pub(crate) fn rassembler(bord: &dyn Bord) -> Self {
        let dossiers = bord.dossiers().into_iter().flat_map(|(chemin, quoi)| {
            formes(&chemin)
                .into_iter()
                .filter_map(move |forme| Some((forme.to_str()?.to_string(), quoi)))
        });
        Self {
            dossiers: dossiers.collect(),
            noms: bord.noms(),
        }
    }

    /// De même, pour les noms qui se font attendre.
    pub(crate) fn lents(bord: &dyn Bord) -> Self {
        Self {
            dossiers: Vec::new(),
            noms: bord.noms_lents(),
        }
    }

    /// Les ajoute à ce qui est déjà caché.
    pub(crate) fn verser(&self, caches: &mut Caches) {
        for (chemin, quoi) in &self.dossiers {
            caches.dossier(chemin, *quoi);
        }
        for nom in &self.noms {
            // Un nom trop court ou trop courant ne désigne personne : rien à faire de ce refus.
            caches.nom_du_pc(nom).unwrap_or_default();
        }
    }
}

/// Un dossier sous toutes ses écritures : telle quelle, courte (`EXEMPL~1`), et la vraie si l'un
/// des dossiers du chemin est un lien.
pub(crate) fn formes(chemin: &Path) -> Vec<PathBuf> {
    let reel = std::fs::canonicalize(chemin).map(|c| sans_prefixe(&c));
    let mut formes = vec![chemin.to_path_buf()];
    formes.extend(reel);
    let courts: Vec<PathBuf> = formes.iter().filter_map(|f| appels::chemin_court(f)).collect();
    formes.extend(courts);
    formes
}

/// Le chemin, sans le `\\?\` que Windows met devant un chemin réel.
fn sans_prefixe(chemin: &Path) -> PathBuf {
    let Some(texte) = chemin.to_str() else {
        return chemin.to_path_buf();
    };
    match texte.strip_prefix(r"\\?\UNC\") {
        Some(reseau) => PathBuf::from(format!(r"\\{reseau}")),
        None => PathBuf::from(texte.strip_prefix(r"\\?\").unwrap_or(texte)),
    }
}

/// Un nom, et chacun de ses mots s'il en a plusieurs.
pub(crate) fn avec_ses_mots(nom: &str) -> Vec<String> {
    let mots: Vec<&str> = nom
        .split(|x: char| !x.is_alphanumeric())
        .filter(|m| !m.is_empty())
        .collect();
    let plusieurs = mots.len() > 1;
    let mots = mots.into_iter().filter(|_| plusieurs).map(str::to_string);
    [nom.to_string()].into_iter().chain(mots).collect()
}

/// Un nom de domaine (`exemple.corp`), et chacun de ses mots sauf le dernier, que bien d'autres
/// domaines portent aussi.
pub(crate) fn avec_ses_domaines(domaine: &str) -> Vec<String> {
    let parents = domaine.rsplit_once('.').map_or("", |(debut, _)| debut);
    let mots = parents.split('.').filter(|m| !m.is_empty());
    [domaine].into_iter().chain(mots).map(str::to_string).collect()
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn un_domaine_se_cache_entier_et_mot_par_mot() {
        assert_eq!(avec_ses_domaines("EXEMPLE"), ["EXEMPLE"]);
        assert_eq!(
            avec_ses_domaines("poste.exemple.corp"),
            ["poste.exemple.corp", "poste", "exemple"]
        );
    }

    #[test]
    fn un_nom_se_cache_entier_et_mot_par_mot() {
        assert_eq!(
            avec_ses_mots("Hélène Inventée-Durand"),
            ["Hélène Inventée-Durand", "Hélène", "Inventée", "Durand"]
        );
        assert_eq!(avec_ses_mots("exemple"), ["exemple"]);
    }

    #[test]
    fn le_prefixe_d_un_chemin_reel_part() {
        let sans = |c: &str| sans_prefixe(Path::new(c)).to_str().unwrap().to_string();
        assert_eq!(sans(r"\\?\C:\Users\exemple"), r"C:\Users\exemple");
        assert_eq!(sans(r"\\?\UNC\serveur\partage"), r"\\serveur\partage");
        assert_eq!(sans(r"C:\Users\exemple"), r"C:\Users\exemple");
    }
}
