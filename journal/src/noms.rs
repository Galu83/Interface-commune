//! Les noms à cacher sur ce PC. Un fil passager les demande à Windows, les plus lents en dernier ;
//! le fil « journal » les attend, les derniers un court moment seulement.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use crate::bord::ACacher;
use crate::fil;
use crate::partage::{Partage, Savoir};

/// Ce qu'on attend les noms lents (celui d'un domaine qui ne répond pas), au plus. Jamais en
/// production : aucun nom ne s'y fait attendre (`BordWindows::noms_lents`).
pub(crate) const LENTS: Duration = Duration::from_secs(2);
/// Ce qu'on les attend encore quand l'arrêt est demandé : il n'attend lui-même que 200 ms.
pub(crate) const GRACE: Duration = Duration::from_millis(100);

/// Demande à Windows ce qu'il faut cacher, sur un fil à part.
pub(crate) fn demander(partage: &Arc<Partage>) {
    let sien = Arc::clone(partage);
    let lance = fil::lancer("journal-noms", move || {
        let demande = AssertUnwindSafe(|| {
            let bord = sien.bord();
            sien.apprendre(&ACacher::rassembler(bord), Savoir::Rapides);
            sien.apprendre(&ACacher::lents(bord), Savoir::Tout);
        });
        if catch_unwind(demande).is_err() {
            sien.renoncer_aux_noms();
        }
    });
    if lance.is_err() {
        partage.renoncer_aux_noms();
    }
}
