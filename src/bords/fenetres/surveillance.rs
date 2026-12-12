//! Le fil des fenêtres, inscrit à la sonde (`crate::sonde`) : comment elle le réveille quand il
//! n'est pas au repos (C-126), sans image si elle le peut (C-132).

use std::sync::Arc;
#[cfg(windows)]
use std::sync::atomic::Ordering;

use super::liens::Liens;
#[cfg(windows)]
use crate::bords::signe;

/// Le nom du fil des fenêtres pour la sonde ([`inscrire_le_fil_des_fenetres`]).
pub(crate) const FIL_DES_FENETRES: &str = "fenêtres";

/// Inscrit le fil appelant, celui des fenêtres, à la sonde (`crate::sonde`), sous le nom
/// « fenêtres ». Quand il n'est pas au repos (une fenêtre ouverte), la sonde lui demande un signe
/// de vie par un message vide, **sans aucune image** (C-132) ; par une image demandée à la
/// fenêtre du volet si elle n'est pas prête, ou si du travail attend le fil. Au repos (volet et
/// petit menu cachés, aucune autre fenêtre), la fenêtre le dit à chaque réveil
/// (`sonde::au_repos`) : la sonde ne le réveille plus. Gardée tant que le fil vit.
/// Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou
/// disparaître).
pub fn inscrire_le_fil_des_fenetres(liens: &Arc<Liens>) -> crate::sonde::Inscription {
    let pour_reveiller = liens.clone();
    crate::sonde::inscrire(
        FIL_DES_FENETRES,
        Some(Box::new(move || {
            #[cfg(windows)]
            if pour_reveiller.demander_un_signe() && !crate::bords::sonde::fil_attendu(FIL_DES_FENETRES) {
                return;
            }
            // Jamais attendu : la fenêtre qui tient ce verrou est en train de travailler. Copié,
            // le verrou rendu : egui ne s'appelle jamais en le tenant (A12-14).
            let contexte = pour_reveiller.contexte.try_lock().ok().and_then(|c| c.clone());
            if let Some(c) = contexte {
                c.request_repaint();
            }
        })),
    )
}

#[cfg(windows)]
impl Liens {
    /// La fenêtre `h` du volet, prête, répond désormais aux demandes de signe de vie.
    pub(super) fn ecouter_la_surface(&self, h: isize) {
        if signe::ecouter(h) {
            self.surface_a_l_ecoute.store(h, Ordering::Release);
        }
    }

    /// Demande un signe de vie à la fenêtre du volet, sans image. Faux si elle n'est pas prête,
    /// ou n'y répond pas.
    fn demander_un_signe(&self) -> bool {
        let h = self.surface_prete.load(Ordering::Acquire);
        h != 0 && h == self.surface_a_l_ecoute.load(Ordering::Acquire) && signe::demander(h)
    }
}
