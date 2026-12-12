//! Un fichier d'essais que personne ne déclare n'est jamais compilé : ses essais ne tourneraient
//! pas, sans que rien ne le dise. Le journal a sa propre garde, pour ses dossiers d'essais.

use std::fs;
use std::path::Path;

/// Chaque fichier (ou dossier) d'essais a son `mod` dans `main.rs`.
#[test]
fn chaque_fichier_d_essais_est_compile() {
    let dossier = std::env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let essais = Path::new(&dossier).join("tests/essais");
    let declare = fs::read_to_string(essais.join("main.rs")).unwrap();
    let mut oublies = Vec::new();
    for entree in fs::read_dir(&essais).unwrap() {
        let chemin = entree.unwrap().path();
        let nom = chemin.file_stem().unwrap().to_str().unwrap().to_string();
        let essai = chemin.is_dir() || chemin.extension().is_some_and(|e| e == "rs");
        if essai && nom != "main" && !declare.lines().any(|l| l.trim() == format!("mod {nom};")) {
            oublies.push(nom);
        }
    }
    assert!(oublies.is_empty(), "essais du cœur jamais compilés : {oublies:?}");
}
