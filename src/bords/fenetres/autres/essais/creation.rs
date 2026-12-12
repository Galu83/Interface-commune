//! L'attente avant la création d'une fenêtre, décidée à l'heure donnée : ni horloge, ni état
//! partagé, des heures inventées.

use std::time::{Duration as D, Instant};

use ic_coeur::gestes::attentes::APRES_CHANGEMENT_D_AFFICHAGE as REPRISE;

use super::super::registre::FaitsDeCreation;

fn rien() -> FaitsDeCreation {
    FaitsDeCreation {
        creee: false,
        pas_avant: None,
        affichage_change: None,
        destruction: None,
    }
}

#[test]
fn l_attente_se_decide_a_l_heure_donnee() {
    let t0 = Instant::now();
    assert_eq!(rien().attente_a(t0), None, "rien n'attend");
    // Une création ratée : pas de nouvel essai avant son heure.
    let essai = FaitsDeCreation {
        pas_avant: Some(t0 + D::from_millis(700)),
        ..rien()
    };
    assert_eq!(essai.attente_a(t0), Some(D::from_millis(700)));
    assert_eq!(
        essai.attente_a(t0 + D::from_millis(700)),
        None,
        "l'heure est passée"
    );
    // Un changement d'affichage : la reprise, comptée depuis le changement.
    let affichage = FaitsDeCreation {
        affichage_change: Some(t0),
        ..rien()
    };
    let d = D::from_millis(400);
    assert_eq!(affichage.attente_a(t0 + d), Some(REPRISE - d));
    assert_eq!(affichage.attente_a(t0 + REPRISE), None);
    // Le plus long des trois.
    let tous = FaitsDeCreation {
        affichage_change: Some(t0),
        destruction: Some(REPRISE + D::from_millis(500)),
        ..essai
    };
    assert_eq!(tous.attente_a(t0), Some(REPRISE + D::from_millis(500)));
    // Déjà créée : jamais d'attente.
    let creee = FaitsDeCreation { creee: true, ..tous };
    assert_eq!(creee.attente_a(t0), None);
}
