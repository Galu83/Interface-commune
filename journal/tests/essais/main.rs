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
mod attentes;
mod compiles;
mod imports;
mod plantages;

use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// La première ligne du journal du programme d'essai, et ses fichiers.
const EN_TETE: &str = "Journal de Essai, format 1";
const JOURNAL: &str = "essai.log";
const FICHIERS: [&str; 3] = ["essai.log.2", "essai.log.1", JOURNAL];

/// Le temps laissé au programme d'essai pour finir ou répondre, quelle que soit la vitesse du PC :
/// une borne contre un blocage, jamais une mesure (comme dans les essais internes, DECISIONS.md
/// n° 24).
const LONGTEMPS: Duration = Duration::from_secs(120);

/// Entre deux regards sur un programme d'essai qui n'a pas encore fini.
const REGARD: Duration = Duration::from_millis(5);

/// Un programme d'essai lancé. Il s'attend `LONGTEMPS` au plus ; au-delà, ou si l'essai échoue
/// avant sa fin, il est arrêté par son handle (jamais par son nom).
struct Lance(Child);

impl Lance {
    /// Attend sa fin, `LONGTEMPS` au plus ; au-delà, l'arrête, et l'essai échoue en le disant.
    fn finir(mut self) -> ExitStatus {
        self.attendre(LONGTEMPS)
    }

    /// Attend sa fin, `duree` au plus ; au-delà, l'arrête, et l'essai échoue en le disant.
    fn attendre(&mut self, duree: Duration) -> ExitStatus {
        let borne = Instant::now() + duree;
        loop {
            if let Some(fin) = self.0.try_wait().unwrap() {
                return fin;
            }
            if Instant::now() >= borne {
                self.arreter();
                panic!("le programme d'essai n'a pas fini en {duree:?} : arrêté");
            }
            std::thread::sleep(REGARD);
        }
    }

    /// L'arrête par son handle, s'il vit encore, et attend qu'il soit arrêté.
    fn arreter(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            self.0.kill().unwrap_or_default();
            self.0.wait().map(|_| ()).unwrap_or_default();
        }
    }
}

impl Drop for Lance {
    fn drop(&mut self) {
        self.arreter();
    }
}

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

    /// Le lance, sans attendre sa fin.
    fn demarrer(&self, arguments: &[&str]) -> Lance {
        Lance(self.programme(arguments).spawn().unwrap())
    }

    /// Le lance et attend sa fin, `LONGTEMPS` au plus.
    fn lancer(&self, arguments: &[&str]) -> bool {
        self.demarrer(arguments).finir().success()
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
