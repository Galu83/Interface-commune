//! Les attentes des programmes d'essai : bornées, jamais sans fin.

use std::panic::{AssertUnwindSafe, catch_unwind};

use super::*;

/// Un programme d'essai qui ne finit pas est arrêté par son handle à la borne, et l'essai échoue
/// en le disant, au lieu d'attendre sans fin.
#[test]
fn un_programme_d_essai_qui_ne_finit_pas_est_arrete() {
    let d = Dossier::new("bloque");
    let mut lance = d.demarrer(&["bloque"]);
    let echec = catch_unwind(AssertUnwindSafe(|| lance.attendre(Duration::from_millis(200))));
    let message = echec.unwrap_err();
    let dit = message.downcast_ref::<String>().unwrap();
    assert!(dit.contains("n'a pas fini") && dit.contains("arrêté"), "{dit}");
    // Arrêté pour de bon : sa fin est déjà là.
    assert!(lance.0.try_wait().unwrap().is_some());
}
