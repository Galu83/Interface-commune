//! Le rapport de « Signaler un problème » : un texte que l'utilisateur relit en entier. Rien de
//! détaillé, aucune ligne qui n'est pas à nous ; chaque ligne repasse au nettoyage, et l'heure
//! devient le temps écoulé : ni fuseau, ni horaires.

use crate::forme::{Heure, Ligne, relire};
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
    /// Les dernières lignes ordinaires du journal, de la plus vieille à la plus récente.
    pub lignes: &'a [String],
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
        let lignes: Vec<Ligne<'_>> = self.lignes.iter().filter_map(|l| relire(l)).collect();
        if lignes.is_empty() {
            texte.push_str("(aucune)\n");
        }
        let mut ecoule = Ecoule::default();
        for l in lignes.iter().skip(lignes.len().saturating_sub(LIGNES_MAX)) {
            // L'auteur vient du fichier, comme le reste : il repasse aussi.
            let dit = propre(&format!("{} : {}", l.auteur, l.message));
            let ligne = format!("{} [{}] {dit}", ecoule.jusqu_a(l.heure), l.niveau.nom());
            texte.push_str(&couper(&ligne, LARGEUR_MAX));
            texte.push('\n');
        }
        texte
    }
}

/// Le temps écoulé depuis la première ligne.
#[derive(Default)]
struct Ecoule {
    premiere: Option<i64>,
    secondes: i64,
}

impl Ecoule {
    /// `+HH:MM:SS` : jamais moins que la ligne d'avant, même si l'heure du PC a reculé.
    fn jusqu_a(&mut self, heure: Heure) -> String {
        let ici = heure.secondes();
        let premiere = *self.premiere.get_or_insert(ici);
        self.secondes = self.secondes.max(ici - premiere);
        let s = self.secondes;
        format!("+{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    }
}
