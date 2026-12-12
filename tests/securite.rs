//! Les gardes de sécurité de tout l'espace de travail (`docs/SECURITE.md`) : ce que le code livré
//! ne fait jamais, cherché dans ses sources et dans `Cargo.lock`.
//!
//! - aucun programme lancé, aucune adresse ouverte, aucune bibliothèque chargée par son nom,
//!   aucune élévation demandée ;
//! - aucune porte ouverte aux messages d'un programme aux droits plus faibles (le filtre de
//!   Windows reste tel quel) ;
//! - aucune crate qui ouvrirait une adresse : un lien d'egui (`OpenUrl`) reste sans effet.
//!
//! Les essais (`essais.rs`, `essais_…`, dossiers `essais/`) ne sont pas regardés : certains
//! créent une jonction par `cmd`, sans fenêtre.

use std::fs;
use std::path::{Path, PathBuf};

const RACINE: &str = env!("CARGO_MANIFEST_DIR");
const VERROU: &str = include_str!("../Cargo.lock");

/// Le code livré : la bibliothèque, son cœur, le journal et son cœur.
const DOSSIERS: [&str; 4] = ["src", "crates/ic-coeur/src", "journal/src", "journal/coeur/src"];

/// Ce que le code livré n'écrit jamais.
const INTERDITS: [&str; 10] = [
    "process::Command",
    "Command::new",
    "CreateProcess",
    "ShellExecute",
    "WinExec",
    "LoadLibrary",
    "ChangeWindowMessageFilter",
    "\"runas\"",
    "webbrowser",
    "open::that",
];

/// Les fichiers `.rs` de ce dossier et de ses sous-dossiers, essais exceptés.
fn sources(dossier: &Path, trouves: &mut Vec<PathBuf>) {
    let Ok(entrees) = fs::read_dir(dossier) else {
        return;
    };
    for entree in entrees.flatten() {
        let chemin = entree.path();
        if entree.file_name().to_string_lossy().starts_with("essais") {
            continue;
        }
        if chemin.is_dir() {
            sources(&chemin, trouves);
        } else if chemin.extension().is_some_and(|e| e == "rs") {
            trouves.push(chemin);
        }
    }
}

#[test]
fn le_code_livre_ne_lance_rien_et_n_ouvre_rien() {
    let mut fichiers = Vec::new();
    for d in DOSSIERS {
        sources(&Path::new(RACINE).join(d), &mut fichiers);
    }
    // Un dossier renommé laisserait l'essai sans rien à lire.
    assert!(fichiers.len() > 100, "{} fichiers seulement", fichiers.len());
    let mut fautes = Vec::new();
    for chemin in &fichiers {
        let texte = fs::read_to_string(chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
        for motif in INTERDITS.iter().filter(|m| texte.contains(**m)) {
            let relatif = chemin.strip_prefix(RACINE).unwrap_or(chemin);
            fautes.push(format!("{} : « {motif} »", relatif.display()));
        }
    }
    assert!(
        fautes.is_empty(),
        "le code livré ne lance aucun programme, n'ouvre aucune adresse, ne charge aucune \
         bibliothèque par son nom et ne baisse pas le filtre des messages (docs/SECURITE.md) : \
         {fautes:?}"
    );
}

#[test]
fn aucune_crate_n_ouvre_d_adresse() {
    for nom in ["webbrowser", "open", "opener"] {
        let entete = format!("name = \"{nom}\"");
        assert!(
            !VERROU.lines().any(|l| l.trim() == entete),
            "{nom} dans Cargo.lock : un lien d'egui ouvrirait une adresse (docs/SECURITE.md)"
        );
    }
}
