//! Le lancement du banc, l'ordre des vérifications et leurs verdicts. Chaque vérification est dans
//! son fichier.

mod compteurs;
#[cfg(test)]
mod essais;
mod fenetres;
mod icone;
mod immobile;
mod memoire;
mod signaler;
mod theme;

use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::Duration;

use windows::Win32::Foundation::HANDLE;
use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};

use crate::boite::Uia;
use crate::bord::{self, Mesure, attendre, pause};
use compteurs::Compteurs;

struct Banc {
    demo: Child,
    exe: PathBuf,
    compteurs: Compteurs,
    dossier: PathBuf,
    cachee: isize,
    volet: Option<isize>,
    /// Les fenêtres de `demo` déjà visibles au repos (la fenêtre principale de la boucle, voilée) :
    /// jamais touchées ni comptées.
    au_repos: Vec<isize>,
    /// Les boîtes « Enregistrer sous » ouvertes par un clic sur le bouton (Tab n'y a pas mené).
    ouvertures_au_clic: std::cell::Cell<usize>,
    /// Les ouvertures pendant lesquelles la fenêtre du volet a été vue montrée sous son voile.
    volets_voiles: std::cell::Cell<usize>,
    taille_volet: (i32, i32),
    repos: Duration,
    immobile: Duration,
    ecarts: Vec<String>,
    uia: Option<Uia>,
}

pub fn principal() -> i32 {
    if std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true") {
        println!("banc : refusé hors de GitHub Actions (il prend la souris, le clavier et les réglages)");
        return 2;
    }
    let Some(dossier) = std::env::args().nth(1).map(PathBuf::from) else {
        println!("banc <dossier d'essais>");
        return 2;
    };
    let courtes = std::env::var("BANC_DUREES").as_deref() == Ok("courtes");
    // SAFETY: réglage de ce processus seul, avant toute fenêtre.
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let Some(mut b) = Banc::lancer(&dossier, courtes) else {
        println!("banc : demo ne s'est pas lancé");
        return 1;
    };
    b.c126();
    b.c127();
    b.c123();
    b.c130();
    b.c131();
    b.c137_c138();
    b.c132();
    b.finir();
    println!("--- {} écart(s) ---", b.ecarts.len());
    if courtes {
        println!("durées courtes : passage de mise au point, pas une preuve");
        return 3;
    }
    i32::from(!b.ecarts.is_empty())
}

impl Banc {
    fn lancer(dossier: &Path, courtes: bool) -> Option<Banc> {
        std::fs::create_dir_all(dossier).ok()?;
        let compteurs = dossier.join("compteurs.txt");
        let _ = std::fs::remove_file(&compteurs);
        let exe = std::env::current_exe().ok()?.with_file_name("demo.exe");
        let (l, h) = bord::ecran();
        println!(
            "machine : écran {l}x{h}, Explorateur {}, premier plan sans verrou {}",
            oui(bord::explorateur()),
            oui(bord::sans_verrou_de_premier_plan())
        );
        let demo = Command::new(&exe)
            .arg("--compteurs")
            .arg(&compteurs)
            .spawn()
            .ok()?;
        let pid = demo.id();
        let cachee = attendre(Duration::from_secs(20), || bord::fenetre_cachee(pid));
        let mut b = Banc {
            demo,
            exe,
            compteurs: Compteurs(compteurs),
            dossier: dossier.to_path_buf(),
            cachee: cachee.map(|(f, _)| f.h).unwrap_or_default(),
            volet: None,
            au_repos: Vec::new(),
            ouvertures_au_clic: std::cell::Cell::new(0),
            volets_voiles: std::cell::Cell::new(0),
            taille_volet: (0, 0),
            repos: Duration::from_secs(if courtes { 20 } else { 120 }),
            immobile: Duration::from_secs(if courtes { 20 } else { 600 }),
            ecarts: Vec::new(),
            uia: Uia::new(),
        };
        if b.cachee == 0 {
            b.finir();
            return None;
        }
        // La mise en route (préparation du volet au repos), puis une ligne de compteurs.
        pause(8000);
        // Ce que le départ ne lit pas, les vérifications ne le liront pas non plus, et le diront.
        let _ = b.compteurs.nouvelle_ligne();
        let vues = b.vues();
        if let Err(e) = &vues {
            println!("demo : {e}");
        }
        b.au_repos = vues.iter().flatten().map(|f| f.h).collect();
        println!(
            "demo : en marche, {} fenêtre(s) visible(s) au repos, UIA {}",
            b.au_repos.len(),
            oui(b.uia.is_some())
        );
        Some(b)
    }

    fn pid(&self) -> u32 {
        self.demo.id()
    }

    fn cpu(&self) -> Mesure<f64> {
        bord::processeur(HANDLE(self.demo.as_raw_handle()))
    }

    /// Écrit le verdict d'une vérification. Arrêtée par une mesure absente, elle a pu laisser des
    /// fenêtres ouvertes : elles sont fermées.
    fn verdict(&mut self, code: &str, juge: &Juge) {
        let (ok, ligne) = verdict(code, juge);
        println!("{ligne}");
        if !ok {
            self.ecarts.push(code.to_string());
        }
        if juge.is_err() {
            self.tout_fermer();
        }
    }

    fn finir(&mut self) {
        if self.cachee != 0 {
            bord::fermer(self.cachee);
        }
        let fini = attendre(Duration::from_secs(10), || self.demo.try_wait().ok().flatten()).is_some();
        if !fini {
            // Arrêté par son handle.
            let _ = self.demo.kill();
            let _ = self.demo.wait();
        }
        println!(
            "demo : fermé {}",
            if fini { "par sa fenêtre" } else { "par son handle" }
        );
    }
}

/// Ce qu'une vérification a jugé (tenu ou non, et la preuve), ou la mesure qui lui a manqué.
type Juge = Mesure<(bool, String)>;

/// Le verdict et sa ligne au journal : une mesure absente est un écart, jamais un OK.
fn verdict(code: &str, juge: &Juge) -> (bool, String) {
    match juge {
        Ok((true, preuve)) => (true, format!("{code} : OK {preuve}")),
        Ok((false, preuve)) => (false, format!("{code} : ÉCART {preuve}")),
        Err(raison) => (false, format!("{code} : ÉCART mesure absente : {raison}")),
    }
}

fn oui(b: bool) -> &'static str {
    if b { "oui" } else { "non" }
}

fn secondes(d: Option<f64>) -> String {
    d.map_or("jamais".into(), |d| format!("{d:.2} s"))
}
