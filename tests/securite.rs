//! Les gardes de sécurité de tout l'espace de travail (`docs/SECURITE.md`) : ce que le code livré
//! ne fait jamais, cherché dans ses sources et dans `Cargo.lock`.
//!
//! - aucun programme lancé, aucune adresse ouverte, aucune bibliothèque chargée par son nom,
//!   aucune élévation demandée ;
//! - aucune porte ouverte aux messages d'un programme aux droits plus faibles (le filtre de
//!   Windows reste tel quel) ;
//! - aucune connexion au réseau (`std::net`), aucune crate qui en ouvrirait une ou qui ouvrirait
//!   une adresse : un lien d'egui (`OpenUrl`) reste sans effet.
//!
//! Les imports sont dépliés (`tests/commun/imports.rs`) : un nom défendu caché dans un import
//! groupé ou renommé (`use std::process::{Command as Lancer}`) se voit aussi.
//!
//! Les essais (`essais.rs`, `essais_…`, dossiers `essais/`) ne sont pas regardés : certains
//! créent une jonction par `cmd`, sans fenêtre.

use std::fs;
use std::path::{Path, PathBuf};

#[path = "commun/imports.rs"]
mod imports_deplies;
use imports_deplies::imports;

const RACINE: &str = env!("CARGO_MANIFEST_DIR");
const VERROU: &str = include_str!("../Cargo.lock");

/// Le code livré : la bibliothèque, son cœur, le journal et son cœur.
const DOSSIERS: [&str; 4] = ["src", "crates/ic-coeur/src", "journal/src", "journal/coeur/src"];

/// Ce que le code livré n'écrit jamais.
const INTERDITS: [&str; 14] = [
    "process::Command",
    "std::net",
    "TcpStream",
    "UdpSocket",
    "TcpListener",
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
        let relatif = chemin.strip_prefix(RACINE).unwrap_or(chemin);
        fautes.extend(
            interdits(&texte)
                .into_iter()
                .map(|motif| format!("{} : « {motif} »", relatif.display())),
        );
    }
    assert!(
        fautes.is_empty(),
        "le code livré ne lance aucun programme, n'ouvre aucune adresse, ne charge aucune \
         bibliothèque par son nom et ne baisse pas le filtre des messages (docs/SECURITE.md) : \
         {fautes:?}"
    );
}

/// Les motifs défendus que porte `texte`, tel qu'écrit ou dans ses imports dépliés.
fn interdits(texte: &str) -> Vec<&'static str> {
    let deplies = imports(texte).join("\n");
    INTERDITS
        .into_iter()
        .filter(|m| texte.contains(m) || deplies.contains(m))
        .collect()
}

/// Un nom défendu se voit aussi dans un import groupé ou renommé.
#[test]
fn un_import_groupe_ou_renomme_ne_cache_rien() {
    assert_eq!(
        interdits("use std::process::{Command as Lancer};"),
        ["process::Command"]
    );
    assert_eq!(
        interdits("use std::{net::{TcpStream as T}, io};"),
        ["std::net", "TcpStream"]
    );
    assert_eq!(
        interdits("use std::{process, io};\nfn f() { process::id(); }"),
        [""; 0]
    );
}

/// Les crates qui ouvriraient une adresse (un lien d'egui) ou une connexion au réseau.
const CRATES_DEFENDUES: [&str; 12] = [
    "webbrowser",
    "open",
    "opener",
    "reqwest",
    "ureq",
    "hyper",
    "curl",
    "isahc",
    "attohttpc",
    "surf",
    "socket2",
    "tungstenite",
];

#[test]
fn aucune_crate_n_ouvre_d_adresse_ni_de_connexion() {
    for nom in CRATES_DEFENDUES {
        let entete = format!("name = \"{nom}\"");
        assert!(
            !VERROU.lines().any(|l| l.trim() == entete),
            "{nom} dans Cargo.lock : il ouvrirait une adresse ou une connexion (docs/SECURITE.md)"
        );
    }
}
