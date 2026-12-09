//! C-131, essai long (environ 1 min 30) : une autre fenêtre ouverte puis fermée sans cesse ne
//! fait plus monter la mémoire privée du logiciel.
//!
//! Après la mise en route du pilote OpenGL (80 ouvertures de la fenêtre vide, 40 des
//! Paramètres), la pente de la mémoire privée sur les ouvertures suivantes (80 et 60) reste sous
//! **20 Ko par ouverture** (le seuil de l'essai d'endurance de KVMSoft). Mesuré avant la
//! correction : +187 Ko par ouverture pour la fenêtre vide et +185 Ko pour les
//! Paramètres, sans fin ; après : plat (moins de 1 Ko par ouverture) une fois la mise en route
//! passée.
//!
//! Hors de la suite ordinaire (trop long) ; à lancer ainsi :
//!
//! ```text
//! cargo test --test fuite_autres_fenetres_endurance -- --ignored --nocapture
//! ```
//!
//! Un seul essai dans ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::expect_used, clippy::panic)]

mod fuite;

use fuite::Boucle;

/// La pente au-delà de laquelle la mémoire fuit (octets par ouverture).
const SEUIL: f64 = 20.0 * 1024.0;

#[test]
#[ignore = "essai long (environ 1 min 30) : cargo test --test fuite_autres_fenetres_endurance -- --ignored --nocapture"]
fn la_memoire_reste_plate_apres_la_mise_en_route() {
    let boucle = Boucle::lancer();
    let vide = boucle.serie_vide(80, 80);
    vide.ecrire("fenêtre vide", 80);
    let parametres = boucle.serie_parametres(40, 60);
    parametres.ecrire("Paramètres", 60);
    boucle.quitter();

    for (nom, serie) in [("fenêtre vide", &vide), ("Paramètres", &parametres)] {
        assert!(
            serie.par_ouverture < SEUIL,
            "{nom} : la mémoire privée monte de {:.1} Ko par ouverture (seuil : {:.0} Ko) ; relevés : {:?}",
            serie.par_ouverture / 1024.0,
            SEUIL / 1024.0,
            serie.releves
        );
    }
}
