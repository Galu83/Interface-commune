//! Les essais par la façade, avec de vrais fichiers et un second processus (`journal-essai`).

#![cfg(windows)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "des essais : un plantage est justement ce qui les fait échouer"
)]

mod a_plusieurs;
mod compiles;
mod imports;
mod plantages;

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// La première ligne du journal du programme d'essai, et ses fichiers.
const EN_TETE: &str = "Journal de Essai, format 1";
const JOURNAL: &str = "essai.log";
const FICHIERS: [&str; 3] = ["essai.log.2", "essai.log.1", JOURNAL];

/// Un dossier d'essai neuf, effacé à la fin. Il est pris dans le dossier de compilation
/// (`CARGO_TARGET_TMPDIR`) : rien ne reste dans le dépôt, même si un essai s'arrête avant d'avoir
/// rangé. Son chemin porte le nom de la session : il ne s'affiche pas.
struct Dossier(PathBuf);

impl Dossier {
    fn new(nom: &str) -> Self {
        let essais = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("journal");
        let d = essais.join(format!("{nom}-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        Self(d)
    }

    /// Le programme d'essai, dans ce dossier.
    fn programme(&self, arguments: &[&str]) -> Command {
        let mut c = Command::new(env!("CARGO_BIN_EXE_journal-essai"));
        c.arg(&self.0)
            .args(arguments)
            // Un plantage y est affiché : ce qu'il dit n'intéresse pas cet essai.
            .stderr(Stdio::null());
        c
    }

    /// Le lance et attend sa fin.
    fn lancer(&self, arguments: &[&str]) -> bool {
        self.programme(arguments).status().unwrap().success()
    }

    /// Les lignes d'un fichier du journal, sans sa première.
    fn lignes(&self, nom: &str) -> Vec<String> {
        let Ok(texte) = fs::read_to_string(self.0.join(nom)) else {
            return Vec::new();
        };
        let mut lignes = texte.lines().map(str::to_string);
        assert_eq!(lignes.next().as_deref(), Some(EN_TETE), "{nom}");
        lignes.collect()
    }

    /// Les lignes du journal, sans leur heure.
    fn journal(&self) -> Vec<String> {
        let lignes = self.lignes(JOURNAL);
        lignes.iter().map(|l| l.chars().skip(24).collect()).collect()
    }
}

impl Drop for Dossier {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap_or_default();
    }
}
