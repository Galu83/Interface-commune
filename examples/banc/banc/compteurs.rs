//! Les compteurs de `demo --compteurs`, lus dans son fichier.

use std::path::PathBuf;
use std::time::Duration;

use crate::bord::{Mesure, attendre};

/// Une ligne de compteurs de `demo --compteurs`. Elle n'existe qu'entière : pas de valeur par
/// défaut, qui passerait pour une mesure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Ligne {
    pub(super) images: u64,
    pub(super) reveils: u64,
    pub(super) gardees: u64,
    pub(super) memoire: u64,
    pub(super) user: u64,
    pub(super) gdi: u64,
    pub(super) poignees: u64,
}

/// Lit une ligne de compteurs (elle commence par « + »).
pub(super) fn lire_ligne(texte: &str) -> Mesure<Ligne> {
    let compte = |cle: &str| {
        texte
            .split_whitespace()
            .find_map(|mot| mot.split_once('=').filter(|(c, _)| *c == cle))
            .and_then(|(_, v)| v.parse::<u64>().ok())
            .ok_or_else(|| format!("compteur « {cle} » non lu"))
    };
    // La bibliothèque écrit 0 quand Windows refuse ces quatre-là (`systeme::ressources`) ; dans
    // `demo`, qui a toujours une fenêtre et une icône, un vrai zéro ne se peut pas.
    let tenu = |cle: &str| match compte(cle)? {
        0 => Err(format!("compteur « {cle} » non mesuré par Windows")),
        v => Ok(v),
    };
    Ok(Ligne {
        images: compte("images")?,
        reveils: compte("reveils")?,
        gardees: compte("gardees")?,
        memoire: tenu("memoire_privee")?,
        user: tenu("user")?,
        gdi: tenu("gdi")?,
        poignees: tenu("poignees")?,
    })
}

/// Les lignes finies d'un texte : la dernière, sans saut de ligne, est en train d'être écrite.
pub(super) fn finies(texte: &str) -> impl Iterator<Item = &str> {
    texte
        .split_inclusive('\n')
        .filter_map(|l| l.strip_suffix('\n'))
        .map(|l| l.trim_end_matches('\r'))
}

/// Le fichier que `demo` tient : une ligne de compteurs toutes les 5 s, et ses notes.
pub(super) struct Compteurs(pub(super) PathBuf);

impl Compteurs {
    fn texte(&self) -> Mesure<String> {
        std::fs::read(&self.0)
            .map(|o| String::from_utf8_lossy(&o).into_owned())
            .map_err(|e| format!("compteurs non lus ({})", e.kind()))
    }

    /// Chaque ligne de compteurs, lue ou non : celles du démarrage, avant toute fenêtre, peuvent
    /// ne pas être mesurées, et personne ne les juge.
    pub(super) fn lignes(&self) -> Mesure<Vec<Mesure<Ligne>>> {
        Ok(finies(&self.texte()?)
            .filter(|l| l.starts_with('+'))
            .map(lire_ligne)
            .collect())
    }

    pub(super) fn notes(&self) -> Mesure<Vec<String>> {
        Ok(finies(&self.texte()?)
            .filter_map(|l| l.strip_prefix("note : ").map(str::to_string))
            .collect())
    }

    pub(super) fn notes_depuis(&self, n: usize, motif: &str) -> Mesure<usize> {
        Ok(self.notes()?.iter().skip(n).filter(|l| l.contains(motif)).count())
    }

    /// Attend la prochaine ligne de compteurs (toutes les 5 s) et la rend.
    pub(super) fn nouvelle_ligne(&self) -> Mesure<Ligne> {
        self.ligne_avant(Duration::from_secs(8))
    }

    /// La première ligne lisible qui vient avant ce délai.
    pub(super) fn ligne_avant(&self, delai: Duration) -> Mesure<Ligne> {
        let n = self.lignes()?.len();
        let mut raison = format!("compteurs non lus (aucune ligne neuve en {} s)", delai.as_secs());
        attendre(delai, || match self.lignes() {
            Ok(l) => match l.get(n..)?.last()? {
                Ok(l) => Some(*l),
                Err(e) => {
                    raison.clone_from(e);
                    None
                }
            },
            Err(e) => {
                raison = e;
                None
            }
        })
        .map(|(l, _)| l)
        .ok_or(raison)
    }
}
