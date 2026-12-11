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
//! Rien n'est vu (`fenetre_voilee`). Un seul essai dans ce fichier : winit n'accepte qu'une
//! boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::print_stdout, reason = "l'essai écrit ce qu'il mesure")]

use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::theme::Surface;
use interface_commune::volet::{images_dessinees, reveils_de_la_logique};
use interface_commune::{sonde, systeme};

#[path = "fenetre_voilee/barrage.rs"]
mod barrage;
mod fenetre_voilee;

use barrage::Barrage;
use fenetre_voilee::Montage;

/// La durée réelle du repos mesuré.
const MESURE: Duration = Duration::from_secs(30);

/// Le repos s'installe : la fenêtre est marquée réduite, le fil des fenêtres s'est dit au repos,
/// et egui n'attend plus aucune image.
fn attendre_le_repos(m: &Montage) {
    let contexte = m.liens.contexte.lock().ok().and_then(|c| c.clone());
    assert!(contexte.is_some(), "pas de contexte du volet");
    let contexte = contexte.unwrap_or_default();
    m.attendre("le repos", || {
        sonde::fil_au_repos("fenêtres") == Some(true)
            && systeme::vue_reduite(m.fenetre)
            && !contexte.has_requested_repaint_for(&egui::ViewportId::ROOT)
    });
}

#[test]
fn au_repos_ni_la_sonde_ni_le_theme_ne_reveillent_la_logique() {
    garder_cachees(true);
    let barrage = Barrage::default();
    let pour_le_volet = barrage.clone();
    let m = Montage::lancer(move |_| pour_le_volet.passer());

    // 1. Le volet s'ouvre puis se ferme : sa dernière image est celle où l'apparence
    //    demandait une image 2 s plus tard (avant la correction). Puis le repos s'installe.
    m.ouvrir(Surface::Volet);
    m.fermer();
    attendre_le_repos(&m);

    // 2. Trente secondes de repos réelles : les réveils de la logique sont comptés.
    // Une ligne d'avant vient du démarrage : sur un PC chargé, le volet met du temps à se préparer.
    let bloques_au_repos = m.lignes("ne répond plus");
    let (reveils, images) = (reveils_de_la_logique(), images_dessinees());
    let debut = Instant::now();
    std::thread::sleep(MESURE);
    let duree = debut.elapsed();
    let reveils = reveils_de_la_logique() - reveils;
    let images = images_dessinees() - images;
    let au_repos = sonde::fil_au_repos("fenêtres");
    let bloques_au_repos = m.lignes("ne répond plus") - bloques_au_repos;
    println!(
        "Repos de {} s : {reveils} réveil(s) de la logique, {images} image(s) complète(s), \
         {bloques_au_repos} fil(s) dit(s) bloqué(s).",
        duree.as_secs()
    );

    // 3. La sonde garde son but : le fil pris dans une image est dit bloqué, puis reparti.
    let dites = m.dit_bloque_puis_reparti(&barrage, || m.cliquer(Surface::Volet));

    let toutes = m.finir();
    garder_cachees(false);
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
    assert_eq!(dites, 1, "une seule ligne par blocage : {toutes:#?}");
}
