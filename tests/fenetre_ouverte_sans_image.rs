//! C-132 : une fenêtre ouverte et immobile (une fenêtre du logiciel, les Paramètres…) ne fait
//! **aucune image** : la sonde demande son signe de vie au fil des fenêtres par un message vide
//! (`bords::signe`), plus par une image. Les images complètes sont comptées sur 10 s réelles, la
//! sonde réglée pour passer toutes les 100 ms.
//!
//! Le défaut d'avant : une fenêtre laissée ouverte était redessinée (avec la fenêtre principale
//! cachée) à chaque passage de la sonde, toutes les 5 s, sans fin.
//!
//! Puis la sonde garde son but, une fenêtre ouverte : le fil qui répond n'est jamais dit bloqué ;
//! pris dans un dessin, il l'est, puis reparti ; un clic ouvre toujours le volet ; la fenêtre
//! fermée, le fil retourne au repos.
//!
//! Rien n'est vu : le volet est voilé (`fenetre_voilee`), la fenêtre est hors des écrans, voilée
//! et ne prend jamais le focus. Un seul essai dans ce fichier : winit n'accepte qu'une boucle de
//! fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::print_stdout, reason = "l'essai écrit ce qu'il mesure")]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use interface_commune::autres_fenetres::{Cadre, Contenu, Ouverture};
use interface_commune::theme::Surface;
use interface_commune::volet::images_dessinees;
use interface_commune::{sonde, systeme};

#[path = "fenetre_voilee/barrage.rs"]
mod barrage;
mod fenetre_voilee;

use barrage::Barrage;
use fenetre_voilee::Montage;

/// La durée réelle mesurée, une fenêtre ouverte.
const MESURE: Duration = Duration::from_secs(10);

/// Le contenu de la fenêtre ouverte ; son dessin passe le barrage.
struct Immobile {
    montree: Arc<AtomicBool>,
    barrage: Barrage,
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
        self.barrage.passer();
    }
}

/// Ouvre une fenêtre du logiciel, immobile, et attend qu'elle soit montrée.
fn ouvrir_la_fenetre(m: &Montage, barrage: &Barrage) {
    let montree = Arc::new(AtomicBool::new(false));
    m.liens.autres.ouvrir(
        "immobile",
        Ouverture::new("Essai : fenêtre immobile", [300.0, 200.0])
            .place(Some([-30_000, -30_000, 300, 200]))
            .sans_focus()
            .hors_barre_des_taches(),
        Immobile {
            montree: montree.clone(),
            barrage: barrage.clone(),
        },
    );
    m.attendre("la fenêtre ouverte", || montree.load(Ordering::Acquire));
    std::thread::sleep(Duration::from_secs(2));
}

#[test]
fn une_fenetre_ouverte_et_immobile_ne_fait_aucune_image() {
    let m = Montage::lancer(|_| {});

    // 1. Une fenêtre du logiciel, ouverte et immobile.
    let barrage = Barrage::default();
    ouvrir_la_fenetre(&m, &barrage);

    // 2. Dix secondes sans y toucher : aucune image, et le fil répond à la sonde.
    // Une ligne d'avant vient du démarrage : sur un PC chargé, le volet met du temps à se préparer.
    let bloques = m.lignes("ne répond plus");
    let images = images_dessinees();
    std::thread::sleep(MESURE);
    let images = images_dessinees() - images;
    let au_repos = sonde::fil_au_repos("fenêtres");
    let bloques = m.lignes("ne répond plus") - bloques;
    println!(
        "Fenêtre ouverte {} s : {images} image(s) complète(s), {bloques} fil(s) dit(s) bloqué(s).",
        MESURE.as_secs()
    );

    // 3. La sonde garde son but : pris dans un dessin, le fil est dit bloqué, puis reparti.
    let dites = m.dit_bloque_puis_reparti(&barrage, || m.liens.redessiner());

    // 4. Un clic ouvre toujours le volet, l'autre fenêtre ouverte.
    m.ouvrir(Surface::Volet);
    m.fermer();

    // 5. La fenêtre fermée, le fil retourne au repos.
    m.liens.autres.fermer("immobile");
    m.attendre("le retour au repos", || {
        m.liens.autres.cles().is_empty()
            && sonde::fil_au_repos("fenêtres") == Some(true)
            && systeme::vue_reduite(m.fenetre)
    });

    let toutes = m.finir();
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
    assert_eq!(dites, 1, "une seule ligne par blocage : {toutes:#?}");
}
