//! Les compteurs de `demo --compteurs`, lus dans son fichier.

use std::time::Duration;

use super::{Banc, Ligne};
use crate::bord::attendre;

fn lire_ligne(texte: &str) -> Option<Ligne> {
    if !texte.starts_with('+') {
        return None;
    }
    let mut l = Ligne::default();
    for mot in texte.split_whitespace() {
        let Some((cle, valeur)) = mot.split_once('=') else {
            continue;
        };
        let Ok(v) = valeur.parse::<u64>() else {
            continue;
        };
        match cle {
            "images" => l.images = v,
            "reveils" => l.reveils = v,
            "gardees" => l.gardees = v,
            "memoire_privee" => l.memoire = v,
            "user" => l.user = v,
            "gdi" => l.gdi = v,
            "poignees" => l.poignees = v,
            _ => {}
        }
    }
    Some(l)
}

impl Banc {
    fn texte(&self) -> String {
        std::fs::read_to_string(&self.compteurs).unwrap_or_default()
    }

    pub(super) fn lignes(&self) -> Vec<Ligne> {
        self.texte().lines().filter_map(lire_ligne).collect()
    }

    pub(super) fn notes(&self) -> Vec<String> {
        self.texte()
            .lines()
            .filter_map(|l| l.strip_prefix("note : ").map(str::to_string))
            .collect()
    }

    pub(super) fn notes_depuis(&self, n: usize, motif: &str) -> usize {
        self.notes().iter().skip(n).filter(|l| l.contains(motif)).count()
    }

    /// Attend la prochaine ligne de compteurs (toutes les 5 s) et la rend.
    pub(super) fn nouvelle_ligne(&self) -> Ligne {
        let n = self.lignes().len();
        attendre(Duration::from_secs(8), || {
            let l = self.lignes();
            if l.len() > n { l.last().copied() } else { None }
        })
        .map(|(l, _)| l)
        .unwrap_or_default()
    }
}
