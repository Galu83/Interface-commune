//! Le signal d'un changement d'affichage de Windows ([`affichage_change`]) et le temps écoulé
//! depuis. Les attentes elles-mêmes (création ratée, affichage changé, destruction récente) se
//! décident dans le cœur : `ic_coeur::gestes::attentes`.

use std::sync::Mutex;

use crate::bords::verrou::verrou;

/// L'heure du dernier changement d'affichage de Windows.
// ÉTAT GLOBAL : signal posé par le fil de l'icône (message de Windows), qui n'a aucune poignée
// vers les fenêtres de la boucle.
static AFFICHAGE_CHANGE: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// Windows vient de changer l'affichage (`WM_DISPLAYCHANGE`) : les fenêtres pas encore créées
/// attendent [`APRES_CHANGEMENT_D_AFFICHAGE`](ic_coeur::gestes::attentes::APRES_CHANGEMENT_D_AFFICHAGE).
/// À appeler depuis le fil de l'icône.
pub(crate) fn affichage_change() {
    *verrou(&AFFICHAGE_CHANGE) = Some(std::time::Instant::now());
}

/// Le temps écoulé depuis le dernier changement d'affichage signalé par
/// `affichage_change` (`None` : aucun depuis le lancement).
pub fn depuis_le_changement() -> Option<std::time::Duration> {
    dernier_changement().map(|t| t.elapsed())
}

/// L'heure du dernier changement d'affichage signalé par `affichage_change` (`None` : aucun
/// depuis le lancement) : un fait, que la décision compare à l'heure qu'elle reçoit.
pub(super) fn dernier_changement() -> Option<std::time::Instant> {
    *verrou(&AFFICHAGE_CHANGE)
}
