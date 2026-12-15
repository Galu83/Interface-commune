//! Les scènes du programme d'essai (Windows seulement : le journal n'existe que là).
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::thread::spawn;
use std::time::{Duration, Instant};

use journal_commun::{Bord, Compte, DossierDuProfil, Heure, Journal, Refus, ReglagesDuJournal, Windows};
use journal_commun_coeur::tenue::declaration;

/// Le temps laissé au disque, quelle que soit la vitesse du PC.
const LONGTEMPS: Duration = Duration::from_secs(120);

/// Un message plein de données privées inventées.
const PRIVE: &str = r"Exemple sur POSTE-INVENTE, C:\Users\exemple\lettre.txt";

// ÉTAT GLOBAL : le secours plante sur son propre fil ; la scène le compte depuis le sien.
/// Combien de fois le secours a planté.
static SECOURS: AtomicU32 = AtomicU32::new(0);

// ÉTAT GLOBAL : posé par le fil de la scène, attendu par celui qui demande les noms.
/// Le plantage de la scène « rattrape » est passé, et le signal qui le dit.
static RATTRAPE: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// Le PC inventé.
struct Pc {
    depart: Instant,
    dossier: PathBuf,
    scene: String,
}

impl Bord for Pc {
    fn heure(&self) -> Heure {
        let secours = std::thread::current().name() == Some("journal-plantage");
        if secours && self.scene == "secours-plante" {
            SECOURS.fetch_add(1, Ordering::SeqCst);
            panic!("le secours plante aussi");
        }
        Heure::new(2001, 2, 3, 4, 5, 6, 7).unwrap()
    }
    fn secondes(&self) -> u64 {
        1_000_000
    }
    fn ecoule(&self) -> Duration {
        self.depart.elapsed()
    }
    fn dossiers(&self) -> Vec<(PathBuf, DossierDuProfil)> {
        vec![(PathBuf::from(r"C:\Users\exemple"), DossierDuProfil::Profil)]
    }
    fn noms(&self) -> Vec<String> {
        assert!(self.scene != "journal-plante", "le fil des noms plante");
        if self.scene == "sans-noms" {
            loop {
                std::thread::park();
            }
        }
        if self.scene == "rattrape" {
            // `LONGTEMPS` au plus : sinon le fil des noms plante en le disant, et l'essai échoue.
            let passe = RATTRAPE.0.lock().unwrap();
            let (passe, attente) = RATTRAPE
                .1
                .wait_timeout_while(passe, LONGTEMPS, |passe| !*passe)
                .unwrap();
            drop(passe);
            assert!(
                !attente.timed_out(),
                "le plantage rattrapé n'est pas venu en {LONGTEMPS:?}"
            );
        }
        vec!["Exemple".into(), "POSTE-INVENTE".into()]
    }
    fn noms_lents(&self) -> Vec<String> {
        Vec::new()
    }
    fn compte(&self) -> Compte {
        if self.scene == "eleve" {
            Compte::Eleve
        } else {
            Compte::Utilisateur
        }
    }
    fn windows(&self) -> Windows {
        Windows::Onze
    }
    fn hasard(&self) -> Option<[u8; 16]> {
        None
    }
    fn declarations(&self) -> Option<PathBuf> {
        Some(self.dossier.join(declaration::DOSSIER))
    }
}

pub(crate) fn main() {
    let mut arguments = std::env::args().skip(1);
    let dossier = PathBuf::from(arguments.next().expect("un dossier"));
    let scene = arguments.next().expect("une scène");
    if scene == "crochet-avant" {
        crochet(&dossier, "avant");
    }
    let pc = Pc {
        depart: Instant::now(),
        dossier: dossier.clone(),
        scene: scene.clone(),
    };
    let reglages = ReglagesDuJournal::new("Essai", "1.2.3", &dossier, "essai.log")
        .copies(&["essai.log.1", "essai.log.2"])
        .declarer("essai", true)
        .bord(pc);
    if scene == "eleve" {
        assert_eq!(Journal::ouvrir(reglages).err(), Some(Refus::Eleve));
        return;
    }
    let journal = Journal::ouvrir(reglages).expect("de bons réglages");
    match scene.as_str() {
        "noter" => noter(&journal, arguments),
        "a-la-demande" => a_la_demande(&journal),
        "fil" => {
            journal.info("essai", PRIVE);
            let fil = spawn(|| panic!("index 3 de « le mot dicté » refusé à Exemple"));
            assert!(fil.join().is_err());
            journal.info("essai", "la suite");
        }
        "compose" => compose(&journal),
        "rattrape" => rattrape(&journal),
        "deux-fils" => deux_fils(),
        "rafale" => {
            for _ in 0..47 {
                assert!(spawn(|| panic!("encore")).join().is_err());
            }
        }
        "crochet-avant" => {
            // L'interface commune pose le sien ensuite.
            crochet(&dossier, "apres");
            assert!(spawn(|| panic!("avec trois crochets")).join().is_err());
        }
        "affichage" => {
            assert!(
                spawn(move || journal.info("essai", format!("{}", Plante)))
                    .join()
                    .is_err()
            );
            return;
        }
        "journal-plante" => {
            // Les noms à cacher ne seront jamais connus : rien ne s'écrit, rien ne bloque.
            for _ in 0..3 {
                journal.info("essai", PRIVE);
            }
        }
        "secours-plante" => {
            assert!(spawn(|| panic!("un plantage")).join().is_err());
            // Il n'a pas été rappelé pour son propre plantage, et ainsi de suite.
            assert_eq!(SECOURS.load(Ordering::SeqCst), 1);
            journal.info("essai", "la suite");
        }
        "principal" | "sans-noms" => {
            if scene == "principal" {
                journal.info("essai", "prêt");
                assert!(journal.vider(LONGTEMPS));
            }
            journal.info("essai", "qui attend, un");
            journal.info("essai", "qui attend, deux");
            panic!("index 3 de « le mot dicté » refusé à Exemple");
        }
        "net" => {
            journal.info("essai", "qui attend, un");
            let fil = spawn(|| panic!("le dernier souffle"));
            assert!(fil.join().is_err());
            // Sans arrêt ni disparition : le crochet a déjà tout écrit.
            std::process::exit(0);
        }
        // Ne finit jamais : l'essai qui l'attend doit l'arrêter lui-même.
        "bloque" => loop {
            std::thread::park();
        },
        autre => panic!("scène inconnue : {autre}"),
    }
    assert!(journal.vider(LONGTEMPS));
}

/// Note `<n>` lignes marquées `<marque>`, en principal si `<rang>` le dit.
fn noter(journal: &Journal, mut arguments: impl Iterator<Item = String>) {
    let marque = arguments.next().expect("une marque");
    let n: u32 = arguments.next().expect("un nombre").parse().unwrap();
    if arguments.next().as_deref() == Some("principal") {
        journal.devenir_principal();
    }
    for i in 0..n {
        journal.info("essai", format!("{marque} {i:05} {}", "z".repeat(60)));
        // Jamais plus que la file n'en garde.
        if i % 256 == 255 {
            assert!(journal.vider(LONGTEMPS));
        }
    }
}

/// Note chaque ligne reçue, et le dit quand c'est écrit.
fn a_la_demande(journal: &Journal) {
    for ligne in std::io::stdin().lock().lines() {
        journal.info("essai", ligne.unwrap());
        assert!(journal.vider(LONGTEMPS));
        println!("fait");
        std::io::stdout().flush().unwrap();
    }
}

/// Des plantages dont le message contient un texte de l'utilisateur, sans guillemets.
fn compose(journal: &Journal) {
    // Les noms à cacher sont connus : chaque plantage dit tout ce qu'il peut dire.
    journal.info("essai", "prêt");
    assert!(journal.vider(LONGTEMPS));
    let texte = String::from("tournesol dicté");
    let refus: Result<(), String> = std::hint::black_box(Err(texte.clone()));
    assert!(spawn(move || panic!("phrase refusée : {texte}")).join().is_err());
    assert!(spawn(move || refus.unwrap()).join().is_err());
    assert!(spawn(|| panic!("un message fixe")).join().is_err());
}

/// Un plantage rattrapé pendant que le journal s'ouvre : les noms à cacher n'arrivent qu'après.
fn rattrape(journal: &Journal) {
    journal.info("essai", "un");
    journal.devenir_principal();
    journal.info("essai", PRIVE);
    assert!(std::panic::catch_unwind(|| panic!("plantage rattrapé")).is_err());
    *RATTRAPE.0.lock().unwrap() = true;
    RATTRAPE.1.notify_all();
    journal.info("essai", "la suite");
}

/// Deux fils qui plantent en même temps.
fn deux_fils() {
    let depart = Arc::new(Barrier::new(2));
    let fils = [1, 2].map(|n| {
        let depart = Arc::clone(&depart);
        spawn(move || {
            depart.wait();
            panic!("le fil {n} plante");
        })
    });
    for fil in fils {
        assert!(fil.join().is_err());
    }
}

/// Un crochet de plantage, comme en pose l'interface commune : il garde le précédent, et laisse un
/// fichier à son nom.
fn crochet(dossier: &std::path::Path, nom: &'static str) {
    let temoin = dossier.join(format!("crochet-{nom}"));
    let ancien = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        std::fs::write(&temoin, "appelé").unwrap();
        ancien(info);
    }));
}

/// Une chose qui plante quand on l'écrit, pendant qu'on prépare un message.
struct Plante;

impl std::fmt::Display for Plante {
    fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        panic!("pendant une mise en file")
    }
}
