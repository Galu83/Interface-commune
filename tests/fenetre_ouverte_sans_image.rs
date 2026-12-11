//! C-132 : une fenêtre ouverte et immobile (une fenêtre du logiciel, les Paramètres…) ne fait
//! **aucune image** : la sonde demande son signe de vie au fil des fenêtres par un message vide
//! (`crate::signe`), plus par une image. Les images complètes sont comptées sur 10 s réelles, la
//! sonde réglée pour passer toutes les 100 ms.
//!
//! Le défaut vu par KVMSoft : une fenêtre laissée ouverte était redessinée (avec la fenêtre
//! principale cachée) à chaque passage de la sonde, toutes les 5 s, sans fin.
//!
//! Puis la sonde garde son but, une fenêtre ouverte : le fil qui répond n'est jamais dit bloqué ;
//! pris dans un dessin, il l'est, puis reparti ; un clic ouvre toujours le volet ; la fenêtre
//! fermée, le fil retourne au repos.
//!
//! Rien n'est vu : le volet est voilé (`volet::observer`), la fenêtre est hors des écrans, voilée
//! et ne prend jamais le focus ; aucune icône n'est donnée à Windows. Un seul essai dans ce
//! fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(
    clippy::expect_used,
    reason = "un verrou empoisonné doit arrêter l'essai, aussi hors des `#[test]`"
)]

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::{Cadre, Contenu, Ouverture};
use interface_commune::fenetres::{Demande, Liens, Ouvert, canal, inscrire_le_fil_des_fenetres};
use interface_commune::sonde::{self, Delais};
use interface_commune::theme::Surface;
use interface_commune::volet::{ImageVue, images_dessinees, observer, veiller};
use interface_commune::{
    Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, apparence, polices, systeme,
};

/// La durée réelle mesurée, une fenêtre ouverte.
const MESURE: Duration = Duration::from_secs(10);
/// Le plus long qu'on attend un signe (fenêtre prête, volet ouvert, repos, ligne au journal) :
/// au-delà, l'essai échoue et dit ce qui manque.
const PLAFOND: Duration = Duration::from_secs(10);

fn icone(t: u32, _: bool) -> Vec<u8> {
    vec![255; (t * t * 4) as usize]
}

/// Le logiciel d'essai.
struct Essai {
    identite: Identite,
    journal: Arc<Mutex<Vec<String>>>,
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
    }
    fn action(&self, _: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> Communs {
        Communs::default()
    }
    fn changer(&self, _: &str, _: Valeur) {}
}

impl Logiciel for Essai {
    fn etat(&self) -> Etat {
        Etat {
            genre: GenreEtat::Pret,
            titre: "Essai".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn quitter(&self) {}
    fn noter(&self, ligne: String) {
        if let Ok(mut j) = self.journal.lock() {
            j.push(ligne);
        }
    }
}

/// Le contenu de la fenêtre ouverte. `bloque` : tant qu'il vaut vrai, son dessin ne rend pas la
/// main, comme un pilote graphique pris dans l'échange des tampons.
struct Immobile {
    montree: Arc<AtomicBool>,
    bloque: Arc<(Mutex<bool>, Condvar)>,
}

impl Contenu for Immobile {
    fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        if let Some(h) = cadre.hwnd {
            // Montrée pour Windows, mais voilée (et hors des écrans) : rien n'est vu.
            systeme::voiler(h, true);
        }
        if cadre.montree {
            self.montree.store(true, Ordering::Release);
        }
        ui.label("Immobile");
        let (verrou, signal) = &*self.bloque;
        let mut b = verrou.lock().expect("verrou");
        while *b {
            b = signal.wait(b).expect("verrou");
        }
    }
}

/// Attend que `vu` soit vrai, au plus [`PLAFOND`] ; sinon l'essai échoue en disant quoi.
fn attendre(quoi: &str, journal: &Mutex<Vec<String>>, vu: impl Fn() -> bool) {
    let debut = Instant::now();
    while !vu() {
        assert!(
            debut.elapsed() < PLAFOND,
            "{quoi} : pas vu en {} s ; journal : {:#?}",
            PLAFOND.as_secs(),
            journal.lock().map(|j| j.clone()).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn lignes(journal: &Mutex<Vec<String>>, texte: &str) -> usize {
    journal
        .lock()
        .map(|j| j.iter().filter(|l| l.contains(texte)).count())
        .unwrap_or(0)
}

#[test]
fn une_fenetre_ouverte_et_immobile_ne_fait_aucune_image() {
    sonde::regler(Delais {
        pas: Duration::from_millis(100),
        blocage: Duration::from_secs(1),
    });
    let journal = Arc::new(Mutex::new(Vec::<String>::new()));
    let pour_la_sonde = journal.clone();
    sonde::brancher_le_journal(move |l| {
        if let Ok(mut j) = pour_la_sonde.lock() {
            j.push(l);
        }
    });
    // Comme la fenêtre cachée de l'icône : le thème est relu sur les messages de Windows.
    let _ecoute = apparence::ecouter_windows();
    let vues: Arc<Mutex<Vec<ImageVue>>> = Arc::default();
    let v2 = vues.clone();
    observer(Some(Box::new(move |i| {
        if let Ok(mut v) = v2.lock() {
            v.push(i);
        }
    })));
    let liens = Arc::new(Liens::default());
    let (demandes, reception) = canal();
    let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
        identite: Identite {
            nom: "Essai".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Fenêtre ouverte sans image.".into(),
            icone,
            logo: None,
        },
        journal: journal.clone(),
    });
    let polices = polices::polices().expect("polices");
    let (fini, fin) = mpsc::channel();
    let li2 = liens.clone();
    let fil = std::thread::spawn(move || {
        let _surveille = inscrire_le_fil_des_fenetres(&li2);
        let r = veiller(logiciel, li2, polices, &reception, None);
        let _ = fini.send(());
        r.map(|_| ()).map_err(|e| e.0)
    });
    attendre("la fenêtre principale préparée", &journal, || {
        liens.surface_prete.load(Ordering::Acquire) != 0
    });
    let principale = liens.surface_prete.load(Ordering::Acquire);

    // 1. Une fenêtre du logiciel, ouverte et immobile.
    let montree = Arc::new(AtomicBool::new(false));
    let bloque = Arc::new((Mutex::new(false), Condvar::new()));
    liens.autres.ouvrir(
        "immobile",
        Ouverture::new("Essai : fenêtre immobile", [300.0, 200.0])
            .place(Some([-30_000, -30_000, 300, 200]))
            .sans_focus()
            .hors_barre_des_taches(),
        Immobile {
            montree: montree.clone(),
            bloque: bloque.clone(),
        },
    );
    attendre("la fenêtre ouverte", &journal, || {
        montree.load(Ordering::Acquire)
    });
    std::thread::sleep(Duration::from_secs(2));

    // 2. Dix secondes sans y toucher : aucune image, et le fil répond à la sonde.
    let images = images_dessinees();
    std::thread::sleep(MESURE);
    let images = images_dessinees() - images;
    let au_repos = sonde::fil_au_repos("fenêtres");
    let bloques = lignes(&journal, "ne répond plus");
    println!(
        "Fenêtre ouverte {} s : {images} image(s) complète(s), {bloques} fil(s) dit(s) bloqué(s).",
        MESURE.as_secs()
    );

    // 3. La sonde garde son but : pris dans un dessin, le fil est dit bloqué, puis reparti.
    if let Ok(mut b) = bloque.0.lock() {
        *b = true;
    }
    liens.redessiner();
    attendre("le fil des fenêtres dit bloqué", &journal, || {
        lignes(&journal, "« fenêtres » ne répond plus") >= 1
    });
    if let Ok(mut b) = bloque.0.lock() {
        *b = false;
    }
    bloque.1.notify_all();
    attendre("le fil des fenêtres dit reparti", &journal, || {
        lignes(&journal, "« fenêtres » repart") >= 1
    });

    // 4. Un clic ouvre toujours le volet, l'autre fenêtre ouverte.
    let e = systeme::ecran_autour(0, 0).expect("un écran").0;
    demandes
        .send(Demande::Volet {
            icone: [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16],
            clic: Instant::now(),
        })
        .expect("demande envoyée");
    systeme::reveiller(principale);
    attendre("le volet ouvert jusqu'au bout", &journal, || {
        vues.lock()
            .map(|v| v.iter().any(|i| i.surface == Surface::Volet && i.finie))
            .unwrap_or(false)
    });
    liens.fermer_la_fenetre();
    attendre("le volet fermé", &journal, || liens.ouvert() == Ouvert::Rien);

    // 5. La fenêtre fermée, le fil retourne au repos.
    liens.autres.fermer("immobile");
    attendre("le retour au repos", &journal, || {
        liens.autres.cles().is_empty()
            && sonde::fil_au_repos("fenêtres") == Some(true)
            && systeme::vue_reduite(principale)
    });

    let toutes = journal.lock().map(|j| j.clone()).unwrap_or_default();
    let _ = demandes.send(Demande::Quitter);
    let _ = fin.recv_timeout(Duration::from_secs(5));
    observer(None);
    drop(fil);

    assert_eq!(
        images,
        0,
        "{images} image(s) en {} s, fenêtre ouverte et immobile (attendu : aucune) : {toutes:#?}",
        MESURE.as_secs()
    );
    assert_eq!(
        au_repos,
        Some(false),
        "une fenêtre ouverte : le fil reste surveillé : {toutes:#?}"
    );
    assert_eq!(bloques, 0, "le fil qui répond est dit bloqué : {toutes:#?}");
    assert_eq!(
        lignes(&journal, "« fenêtres » ne répond plus"),
        1,
        "une seule ligne par blocage : {toutes:#?}"
    );
}
