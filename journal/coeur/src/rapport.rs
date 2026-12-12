//! Le rapport de « Signaler un problème » : un texte que l'utilisateur relit en entier. Rien de
//! détaillé, aucune ligne qui n'est pas à nous ; chaque ligne repasse au nettoyage, et l'heure
//! devient le temps écoulé : ni fuseau, ni horaires.

use crate::forme::{Heure, LigneDuJournal, relire};
use crate::nettoyage::{Caches, Sel, nettoyer};
use crate::texte::couper;

mod horaires;

/// Les lignes du journal reprises au plus : les dernières.
pub const LIGNES_MAX: usize = 200;

/// Une ligne reprise, en caractères : l'utilisateur doit pouvoir tout relire.
pub const LARGEUR_MAX: usize = 2_000;

/// La version de Windows, sans rien de plus précis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Windows {
    /// Windows 10.
    Dix,
    /// Windows 11.
    Onze,
    /// Une autre, ou inconnue.
    Autre,
}

impl Windows {
    const fn nom(self) -> &'static str {
        match self {
            Self::Dix => "Windows 10",
            Self::Onze => "Windows 11",
            Self::Autre => "Windows",
        }
    }
}

/// Ce dont le rapport est fait.
#[derive(Debug, Clone, Copy)]
pub struct Rapport<'a> {
    /// Le nom du logiciel, fixe dans son code.
    pub logiciel: &'static str,
    /// Sa version.
    pub version: &'static str,
    /// La version de Windows.
    pub windows: Windows,
    /// Ce que l'utilisateur a décrit.
    pub description: &'a str,
    /// Les dernières lignes ordinaires du journal, de la plus vieille à la plus récente ; `None` :
    /// il n'a pas pu être relu, et le rapport le dit.
    pub lignes: Option<&'a [String]>,
}

impl Rapport<'_> {
    /// Le texte que l'utilisateur relira.
    pub fn texte(&self, caches: &Caches, sel: &Sel) -> String {
        let propre = |texte: &str| horaires::masquer(nettoyer(texte, caches, sel).texte());
        let description = propre(self.description);
        let description = match description.trim() {
            "" => "(rien)",
            d => d,
        };
        let mut texte = format!(
            "{} {}\n{}\n\nCe qui s'est passé :\n{description}\n\nLes dernières lignes du journal :\n",
            self.logiciel,
            self.version,
            self.windows.nom(),
        );
        let lignes = self.lignes.unwrap_or_default();
        let lignes: Vec<LigneDuJournal<'_>> = lignes.iter().filter_map(|l| relire(l)).collect();
        if self.lignes.is_none() {
            texte.push_str("(le journal n'a pas pu être relu)\n");
        } else if lignes.is_empty() {
            texte.push_str("(aucune)\n");
        }
        let mut ecoule = Ecoule::default();
        for l in lignes.iter().skip(lignes.len().saturating_sub(LIGNES_MAX)) {
            // L'auteur vient du fichier, comme le reste : il repasse aussi.
            let dit = propre(&format!("{} : {}", l.auteur, l.message));
            if ecoule.avancer(l.heure) {
                texte.push_str("(plus tard)\n");
            }
            let ligne = format!("{} [{}] {dit}", ecoule.dit(), l.niveau.nom());
            texte.push_str(&couper(&ligne, LARGEUR_MAX));
            texte.push('\n');
        }
        texte
    }
}

/// Un silence plus long que cela ne se chiffre pas, en secondes : une nuit, une absence, diraient
/// l'emploi du temps de l'utilisateur.
const SILENCE_MAX: i64 = 3600;

/// Un recul plus petit, en secondes, n'est que l'heure du PC remise juste.
const RECUL: i64 = 60;

/// Le temps écoulé depuis la première ligne, ou depuis le dernier silence.
#[derive(Default)]
struct Ecoule {
    derniere: Option<i64>,
    secondes: i64,
}

impl Ecoule {
    /// Passe à une ligne de cette heure ; `true` : après un long silence ou une heure qui recule,
    /// le compte repart de zéro. Un petit recul ne compte pas.
    fn avancer(&mut self, heure: Heure) -> bool {
        if heure == Heure::INCONNUE {
            return false;
        }
        let ici = heure.secondes();
        let ecart = ici - self.derniere.unwrap_or(ici);
        if ecart < 0 && ecart > -RECUL {
            return false;
        }
        self.derniere = Some(ici);
        let coupe = !(0..=SILENCE_MAX).contains(&ecart);
        self.secondes = if coupe { 0 } else { self.secondes + ecart };
        coupe
    }

    /// `+HH:MM:SS`.
    fn dit(&self) -> String {
        let s = self.secondes;
        format!("+{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
}
