//! Le dessin des fenêtres attend la fin d'un réveil de Windows.
//!
//! Au sortir d'une veille, Windows peut reprendre sans personne devant le PC (réveil
//! automatique : réseau, minuterie) et l'écran reste éteint ; le pilote graphique, lui, se
//! remet en route. Une image OpenGL faite à ce moment (la fenêtre principale réveillée pour
//! ouvrir, fermer ou redessiner une autre fenêtre) a bloqué le fil des fenêtres dans
//! `SwapBuffers` pendant plus d'une minute. Ici :
//! - pendant la veille et tant que l'écran est éteint, aucune image complète n'est demandée ;
//! - à la reprise (ou quand l'écran se rallume), le dessin attend encore
//!   [`APRES_REVEIL`](ic_coeur::gestes::attentes::APRES_REVEIL).
//!
//! Les demandes ne sont pas perdues : elles sont reprises par un réveil différé. Une ligne au
//! journal dit combien de temps le dessin a attendu.
//!
//! Le fil de l'icône signale la veille et l'écran (`WM_POWERBROADCAST`) ; la sonde signale
//! aussi une reprise qu'elle constate (un long trou dans sa boucle), au cas où Windows n'aurait
//! rien envoyé.
//!
//! La décision (attendre ou dessiner, combien, la ligne du journal) est dans le cœur
//! ([`ReveilDeWindows`]) ; ici, seulement l'état partagé et l'heure.

use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use ic_coeur::gestes::attentes::ReveilDeWindows;

use crate::bords::verrou::verrou;

// ÉTAT GLOBAL : la veille et l'écran sont signalés par le fil de l'icône (WM_POWERBROADCAST) et
// par la sonde, et lus par toutes les boucles de fenêtres, sans poignée commune entre eux.
static ETAT: Mutex<ReveilDeWindows<Instant>> = Mutex::new(ReveilDeWindows::new());

fn etat() -> MutexGuard<'static, ReveilDeWindows<Instant>> {
    verrou(&ETAT)
}

/// Windows va se mettre en veille. Depuis le fil de l'icône.
pub fn veille() {
    etat().veille();
}

/// Windows sort de veille. Depuis le fil de l'icône, ou la sonde.
pub fn reveil() {
    etat().reveil(Instant::now());
}

/// L'écran s'allume ou s'éteint. Depuis le fil de l'icône.
pub fn ecran(allume: bool) {
    etat().ecran(allume, Instant::now());
}

/// Une image complète (OpenGL, `SwapBuffers`) peut-elle se faire maintenant ? `None` : oui ;
/// `Some(d)` : la remettre à dans `d`.
pub fn attente_avant_dessin() -> Option<Duration> {
    let mut ligne = None;
    let r = etat().demande(Instant::now(), &mut |l| ligne = Some(l));
    if let Some(l) = ligne {
        crate::sonde::noter(l);
    }
    r.err()
}
