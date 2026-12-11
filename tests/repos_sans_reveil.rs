//! C-128 : au repos (volet et petit menu cachés, aucune autre fenêtre), **rien ne réveille la
//! logique** de la fenêtre du volet : ni la sonde des fils (C-126 : le fil des fenêtres se dit au
//! repos, la sonde ne lui demande plus d'image), ni le thème (C-127 : relu sur un message de
//! Windows, plus à heure fixe). Les réveils de la logique sont comptés sur 30 s réelles, après une
//! ouverture et une fermeture du volet, la sonde réglée pour passer toutes les 100 ms
//! (sans le repos de la sonde : 270 réveils de la logique en 30 s, à peu près un par passage).
//!
//! Puis la sonde garde son but : le fil des fenêtres pris dans une image (le logiciel qui ne
//! rend pas son état) est dit bloqué, puis reparti.
//!
//! Le fil des fenêtres est inscrit à la sonde comme le fait `Horloge`
//! (`fenetres::inscrire_le_fil_des_fenetres`), et une écoute de Windows est ouverte comme celle
//! de l'icône (`apparence::ecouter_windows`). Rien n'est vu : la fenêtre est voilée
//! (`volet::observer`) et aucune icône n'est donnée à Windows. Un seul essai dans ce fichier :
//! winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(
    clippy::expect_used,
    reason = "un verrou empoisonné doit arrêter l'essai, aussi hors des `#[test]`"
)]

use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::fenetres::{Demande, Liens, Ouvert, canal, inscrire_le_fil_des_fenetres};
use interface_commune::sonde::{self, Delais};
use interface_commune::theme::Surface;
use interface_commune::volet::{ImageVue, images_dessinees, observer, reveils_de_la_logique, veiller};
use interface_commune::{
    Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, apparence, polices, systeme,
};

/// La durée réelle du repos mesuré.
const MESURE: Duration = Duration::from_secs(30);
/// Le plus long qu'on attend un signe (fenêtre prête, volet ouvert, repos, ligne au journal) :
/// au-delà, l'essai échoue et dit ce qui manque.
const PLAFOND: Duration = Duration::from_secs(10);

fn icone(t: u32, _: bool) -> Vec<u8> {
    vec![255; (t * t * 4) as usize]
}

/// Le logiciel d'essai. `bloque` : tant qu'il vaut vrai, `etat` (lu à chaque image du volet)
/// ne rend pas la main, comme un logiciel pris dans un verrou.
struct Essai {
    identite: Identite,
    journal: Arc<Mutex<Vec<String>>>,
    bloque: Arc<(Mutex<bool>, Condvar)>,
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
        let (verrou, signal) = &*self.bloque;
        let mut b = verrou.lock().expect("verrou");
        while *b {
            b = signal.wait(b).expect("verrou");
        }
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
fn au_repos_ni_la_sonde_ni_le_theme_ne_reveillent_la_logique() {
    // La sonde passe toutes les 100 ms (5 s d'ordinaire) et dit un fil bloqué après 1 s : sans
    // le repos de la sonde, 300 passages en 30 s, qui réveillaient la logique 270 fois.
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
    // Mode d'essai : rien n'est montré, le clavier reste où il est.
    observer(Some(Box::new(move |i| {
        if let Ok(mut v) = v2.lock() {
            v.push(i);
        }
    })));
    garder_cachees(true);
    let bloque = Arc::new((Mutex::new(false), Condvar::new()));
    let liens = Arc::new(Liens::default());
    let (demandes, reception) = canal();
    let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
        identite: Identite {
            nom: "Essai".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Repos sans réveil.".into(),
            icone,
            logo: None,
        },
        journal: journal.clone(),
        bloque: bloque.clone(),
    });
    let polices = polices::polices().expect("polices");
    let (fini, fin) = mpsc::channel();
    let (l2, li2) = (logiciel.clone(), liens.clone());
    let fil = std::thread::spawn(move || {
        let _surveille = inscrire_le_fil_des_fenetres(&li2);
        let r = veiller(l2, li2, polices, &reception, None);
        let _ = fini.send(());
        r.map(|_| ()).map_err(|e| e.0)
    });
    attendre("la fenêtre principale préparée", &journal, || {
        liens.surface_prete.load(Ordering::Acquire) != 0
    });
    let fenetre = liens.surface_prete.load(Ordering::Acquire);

    // 1. Le volet s'ouvre puis se ferme : sa dernière image est celle où l'apparence
    //    demandait une image 2 s plus tard (avant la correction).
    let e = systeme::ecran_autour(0, 0).expect("un écran").0;
    let icone_px = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
    let ouvrir = || {
        demandes
            .send(Demande::Volet {
                icone: icone_px,
                clic: Instant::now(),
            })
            .expect("demande envoyée");
        // Comme l'icône : la fenêtre prête est montrée tout de suite, encore invisible.
        systeme::reveiller(fenetre);
    };
    ouvrir();
    attendre("le volet ouvert jusqu'au bout", &journal, || {
        vues.lock()
            .map(|v| v.iter().any(|i| i.surface == Surface::Volet && i.finie))
            .unwrap_or(false)
    });
    liens.fermer.store(true, Ordering::Release);
    liens.redessiner();
    attendre("le volet fermé", &journal, || liens.ouvert() == Ouvert::Rien);

    // 2. Le repos s'installe : la fenêtre est marquée réduite, le fil des fenêtres s'est dit au
    //    repos, et egui n'attend plus aucune image.
    let contexte = liens
        .contexte
        .lock()
        .expect("contexte")
        .clone()
        .expect("contexte du volet");
    attendre("le repos", &journal, || {
        sonde::fil_au_repos("fenêtres") == Some(true)
            && systeme::vue_reduite(fenetre)
            && !contexte.has_requested_repaint_for(&egui::ViewportId::ROOT)
    });

    // 3. Trente secondes de repos réelles : les réveils de la logique sont comptés.
    let (reveils, images) = (reveils_de_la_logique(), images_dessinees());
    let debut = Instant::now();
    std::thread::sleep(MESURE);
    let duree = debut.elapsed();
    let reveils = reveils_de_la_logique() - reveils;
    let images = images_dessinees() - images;
    let au_repos = sonde::fil_au_repos("fenêtres");
    let bloques_au_repos = lignes(&journal, "ne répond plus");
    println!(
        "Repos de {} s : {reveils} réveil(s) de la logique, {images} image(s) complète(s), \
         {bloques_au_repos} fil(s) dit(s) bloqué(s).",
        duree.as_secs()
    );

    // 4. La sonde garde son but : le fil des fenêtres pris dans une image est dit bloqué, puis
    //    reparti.
    if let Ok(mut b) = bloque.0.lock() {
        *b = true;
    }
    ouvrir();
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

    liens.fermer.store(true, Ordering::Release);
    liens.redessiner();
    let toutes = journal.lock().map(|j| j.clone()).unwrap_or_default();
    let _ = demandes.send(Demande::Quitter);
    let _ = fin.recv_timeout(Duration::from_secs(5));
    garder_cachees(false);
    observer(None);
    drop(fil);

    assert!(duree >= MESURE, "repos mesuré trop court : {duree:?}");
    assert_eq!(
        reveils,
        0,
        "{reveils} réveil(s) de la logique en {} s de repos (attendu : aucun) : {toutes:#?}",
        duree.as_secs()
    );
    assert_eq!(images, 0, "{images} image(s) complète(s) au repos : {toutes:#?}");
    assert_eq!(
        au_repos,
        Some(true),
        "le fil des fenêtres n'est plus au repos : {toutes:#?}"
    );
    assert_eq!(bloques_au_repos, 0, "le repos pris pour un blocage : {toutes:#?}");
    assert_eq!(
        lignes(&journal, "« fenêtres » ne répond plus"),
        1,
        "une seule ligne par blocage : {toutes:#?}"
    );
}
