//! Un fichier d'essais que personne ne déclare n'est jamais compilé : ses essais ne tourneraient
//! pas, sans que rien ne le dise. Vrai ici, et dans les deux dossiers d'essais du journal.

use std::fs;
use std::path::Path;

/// Chaque fichier (ou dossier) d'essais a son `mod` dans le fichier qui déclare les autres.
#[test]
fn chaque_fichier_d_essais_est_compile() {
    let coeur = Path::new(env!("CARGO_MANIFEST_DIR"));
    let journal = coeur.parent().unwrap();
    for (quels, dossier, declarant) in [
        (
            "du cœur",
            coeur.join("tests/essais"),
            coeur.join("tests/essais/main.rs"),
        ),
        (
            "du journal",
            journal.join("tests/essais"),
            journal.join("tests/essais/main.rs"),
        ),
        (
            "internes du journal",
            journal.join("src/essais"),
            journal.join("src/essais.rs"),
        ),
    ] {
        let declare = fs::read_to_string(declarant).unwrap();
        let mut oublies = Vec::new();
        for entree in fs::read_dir(&dossier).unwrap() {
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
