//! Les gardes de sécurité de tout l'espace de travail (`docs/SECURITE.md`) : ce que le code livré
//! ne fait jamais, cherché dans ses sources et dans `Cargo.lock`.
//!
//! - aucun programme lancé, aucune adresse ouverte, aucune bibliothèque chargée par son nom,
//!   aucune élévation demandée ;
//! - aucune porte ouverte aux messages d'un programme aux droits plus faibles (le filtre de
//!   Windows reste tel quel) ;
//! - aucune connexion au réseau (`std::net`), aucune crate qui en ouvrirait une ou qui ouvrirait
//!   une adresse : un lien d'egui (`OpenUrl`) reste sans effet ;
//! - pas de pont des lecteurs d'écran (la fonction `accesskit` d'eframe) tant que `docs/ETAT.md`,
//!   « le lecteur d'écran », ne l'a pas permis.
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

/// Les crates qui ouvriraient une adresse (un lien d'egui) ou une connexion au réseau. `tokio`
/// et `mio` portent le réseau asynchrone : `tokio` n'en a que s'il prend `mio` (et `socket2`).
const CRATES_DEFENDUES: [&str; 14] = [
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
    "tokio",
    "mio",
];

/// Une crate défendue que `Cargo.lock` peut porter quand même, pourquoi, et ce qu'elle peut
/// prendre au plus : avec une autre dépendance, elle redevient défendue.
struct CratePermise {
    nom: &'static str,
    seules_dependances: &'static [&'static str],
    raison: &'static str,
}

const CRATES_PERMISES: [CratePermise; 1] = [CratePermise {
    nom: "tokio",
    seules_dependances: &["pin-project-lite"],
    raison: "winit la tire pour le web seulement (par wasm-bindgen-futures) : jamais compilée \
             pour Windows (`cargo tree -i tokio` n'y trouve rien) ; sans `mio` ni `socket2`, \
             elle n'a ni réseau ni entrées-sorties",
}];

/// Les dépendances (leur nom seul) de **chaque** version de la crate `nom` dans ce `Cargo.lock`,
/// un bloc par version ; vide si elle n'y est pas. Une seconde version, tirée par une autre
/// crate, y est lue comme la première.
fn dependances(verrou: &str, nom: &str) -> Vec<Vec<String>> {
    let entete = format!("name = \"{nom}\"");
    let mut blocs = Vec::new();
    let mut lignes = verrou.lines();
    while let Some(ligne) = lignes.next() {
        if ligne.trim() != entete {
            continue;
        }
        let mut dans_la_liste = false;
        let mut trouvees = Vec::new();
        for ligne in lignes
            .by_ref()
            .take_while(|l| !l.trim().is_empty() && l.trim() != "[[package]]")
        {
            let ligne = ligne.trim();
            if ligne.starts_with("dependencies = [") {
                dans_la_liste = true;
            } else if dans_la_liste && ligne.starts_with(']') {
                dans_la_liste = false;
            } else if dans_la_liste {
                let nom = ligne.trim_matches(|c| c == '"' || c == ',');
                trouvees.push(nom.split_whitespace().next().unwrap_or("").to_string());
            }
        }
        blocs.push(trouvees);
    }
    blocs
}

#[test]
fn aucune_crate_n_ouvre_d_adresse_ni_de_connexion() {
    for nom in CRATES_DEFENDUES {
        let versions = dependances(VERROU, nom);
        if versions.is_empty() {
            continue;
        }
        let permise = CRATES_PERMISES.iter().find(|p| p.nom == nom);
        let Some(permise) = permise else {
            panic!("{nom} dans Cargo.lock : il ouvrirait une adresse ou une connexion (docs/SECURITE.md)");
        };
        // Chaque version de la crate doit tenir la règle, pas seulement la première.
        for prises in &versions {
            let de_trop: Vec<_> = prises
                .iter()
                .filter(|d| !permise.seules_dependances.contains(&d.as_str()))
                .collect();
            assert!(
                de_trop.is_empty(),
                "{nom} n'est permise que sans autre dépendance que {:?} ({}) ; elle prend aussi \
                 {de_trop:?}",
                permise.seules_dependances,
                permise.raison
            );
        }
    }
}

/// Les crates du pont des lecteurs d'écran dans ce verrou : toute `accesskit_…` (`accesskit_winit`,
/// `accesskit_windows`). `accesskit` seule n'en est pas : ce sont les types qu'egui compile toujours.
fn ponts_des_lecteurs_d_ecran(verrou: &str) -> Vec<&str> {
    verrou
        .lines()
        .filter_map(|l| l.trim().strip_prefix("name = \"")?.strip_suffix('"'))
        .filter(|nom| nom.starts_with("accesskit_"))
        .collect()
}

/// Le pont activé, tout programme de la session pourrait lire nos fenêtres et y demander des clics.
#[test]
fn le_pont_des_lecteurs_d_ecran_n_est_pas_active() {
    assert_eq!(
        ponts_des_lecteurs_d_ecran(VERROU),
        [""; 0],
        "la fonction `accesskit` d'eframe est activée : pas avant l'accord écrit dans docs/ETAT.md, « le \
         lecteur d'écran »"
    );
    let avec = "name = \"accesskit\"\nname = \"accesskit_windows\"\r\nname = \"accesskit_winit\"\n \"accesskit_x\",\n";
    assert_eq!(
        ponts_des_lecteurs_d_ecran(avec),
        ["accesskit_windows", "accesskit_winit"]
    );
}

/// La lecture de `Cargo.lock` trouve les dépendances de chaque version d'une crate, et
/// seulement les siennes.
#[test]
fn les_dependances_se_lisent_dans_le_verrou() {
    let verrou = "[[package]]\nname = \"tokio\"\nversion = \"1.0.0\"\ndependencies = [\n \"mio\",\n \
                  \"pin-project-lite 0.2.1\",\n]\n\n[[package]]\nname = \"zz\"\ndependencies = [\n \
                  \"socket2\",\n]\n\n[[package]]\nname = \"tokio\"\nversion = \"2.0.0\"\ndependencies = [\n \
                  \"socket2\",\n]\n";
    assert_eq!(
        dependances(verrou, "tokio"),
        vec![
            vec!["mio".to_string(), "pin-project-lite".to_string()],
            vec!["socket2".to_string()]
        ]
    );
    assert!(dependances(verrou, "absente").is_empty());
}
