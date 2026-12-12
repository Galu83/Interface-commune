//! Un fichier d'essais que personne ne déclare n'est jamais compilé : ses essais ne tourneraient
//! pas, sans que rien ne le dise. Vrai pour les deux dossiers d'essais de ce paquet ; le cœur a
//! sa propre garde.

use std::fs;
use std::path::Path;

/// Chaque fichier (ou dossier) d'essais a son `mod` dans le fichier qui déclare les autres.
#[test]
fn chaque_fichier_d_essais_est_compile() {
    let dossier = std::env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let journal = Path::new(&dossier);
    for (quels, dossier, declarant) in [
        ("par la façade", "tests/essais", "tests/essais/main.rs"),
        ("internes", "src/essais", "src/essais.rs"),
    ] {
        let declare = fs::read_to_string(journal.join(declarant)).unwrap();
        let mut oublies = Vec::new();
        for entree in fs::read_dir(journal.join(dossier)).unwrap() {
            let chemin = entree.unwrap().path();
            let nom = chemin.file_stem().unwrap().to_str().unwrap().to_string();
            let essais = chemin.is_dir() || chemin.extension().is_some_and(|e| e == "rs");
            if essais && nom != "main" && !declare.lines().any(|l| l.trim() == format!("mod {nom};")) {
                oublies.push(nom);
            }
        }
        assert!(oublies.is_empty(), "essais {quels} jamais compilés : {oublies:?}");
    }
}
