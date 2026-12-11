//! Le repos des fils surveillés (C-126) : un fil qui attend son prochain message le dit
//! ([`au_repos`]), la surveillance ne le réveille plus et ne le dit pas bloqué ; un message
//! traité pendant cette attente est surveillé ([`traitement`]). À l'inverse, un fil que du
//! travail attend ([`attendre_le_fil`]) n'est plus tenu pour au repos, et répondre à un message
//! vide ([`signe_de_vie`], C-132) ne suffit plus. Quand un signe de vie compte se décide dans le
//! cœur (`ic_coeur::gestes::sonde::signe_compte`).

use std::sync::Arc;
use std::sync::atomic::Ordering;

use ic_coeur::gestes::sonde as coeur;

use super::{COURANT, FILS, Fil};
use crate::bords::ignorer::ignorer;
use crate::bords::verrou::verrou;

impl Fil {
    /// Le fil traite ses messages, sans faire un tour de sa boucle : il n'est pas bloqué. Sans
    /// effet sur son repos.
    pub(super) fn signe(&self) {
        let attendu = self.attendu.load(Ordering::SeqCst);
        if coeur::signe_compte(attendu, || self.etat().imbriquee.is_some()) {
            self.battements.fetch_add(1, Ordering::Release);
        }
    }

    /// Le fil va attendre son prochain message : c'est aussi un signe de vie (il compte comme
    /// un battement). Pas de repos si du travail vient d'arriver : la surveillance le réveille.
    pub(super) fn reposer(&self) {
        self.battements.fetch_add(1, Ordering::Release);
        self.au_repos.store(true, Ordering::SeqCst);
        // Relu après : `attendre` écrit dans l'ordre inverse, l'un des deux voit l'autre.
        if self.attendu.load(Ordering::SeqCst) {
            self.au_repos.store(false, Ordering::SeqCst);
        }
    }

    /// Du travail l'attend : il n'est plus au repos, sans battre pour autant (ce n'est pas un
    /// signe de vie) ; il y retourne à sa prochaine attente.
    pub(super) fn attendre(&self) {
        self.attendu.store(true, Ordering::SeqCst);
        self.au_repos.store(false, Ordering::SeqCst);
    }

    pub(super) fn est_au_repos(&self) -> bool {
        self.au_repos.load(Ordering::Acquire)
    }
}

/// Le fil inscrit sous ce nom, s'il y en a un.
fn fil_nomme(nom: &str) -> Option<Arc<Fil>> {
    verrou(&FILS).iter().find(|f| f.nom == nom).cloned()
}

/// Le fil appelant va attendre son prochain message (`GetMessageW`, la boucle d'eframe au
/// repos…) et n'a rien d'autre à faire : jusqu'à son prochain [`battement`](super::battement),
/// la surveillance ne le dit pas bloqué et ne le réveille pas. À appeler **juste avant**
/// l'attente, jamais avant un travail : un blocage pendant ce travail ne serait pas vu. Sans
/// effet pour un fil non inscrit.
pub fn au_repos() {
    COURANT.with(|c| {
        if let Some(f) = c.borrow().as_ref() {
            f.reposer();
        }
    });
}

/// Le fil inscrit sous ce nom est-il au repos ([`au_repos`]) ? `None` : aucun fil de ce nom.
/// Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou
/// disparaître).
pub fn fil_au_repos(nom: &str) -> Option<bool> {
    fil_nomme(nom).map(|f| f.est_au_repos())
}

/// Le fil inscrit sous ce nom : au repos ou non, et sa dernière étape (`None` : aucun fil de
/// ce nom). Pour le journal.
pub(crate) fn etat_du_fil_nomme(nom: &str) -> Option<(bool, &'static str)> {
    fil_nomme(nom).map(|f| (f.est_au_repos(), f.etat().etape))
}

/// Le fil appelant répond à ses messages (un message vide de la surveillance) : il n'est pas
/// bloqué, sans avoir fait un tour de sa boucle. Ne change pas son repos ; ne compte pas si du
/// travail l'attend ([`attendre_le_fil`]). Sans effet pour un fil non inscrit.
pub(crate) fn signe_de_vie() {
    // `try_with` : appelé par Windows, peut-être pendant la fin du fil.
    ignorer(
        COURANT.try_with(|c| {
            if let Ok(c) = c.try_borrow()
                && let Some(f) = c.as_ref()
            {
                f.signe();
            }
        }),
        "le fil se termine : plus rien à signaler",
    );
}

/// Du travail attend le fil inscrit sous ce nom (une demande vient de lui être envoyée) : la
/// surveillance ne le tient plus pour au repos ; elle le réveille à chaque tour et le dit bloqué
/// (avec sa dernière étape) s'il ne bat pas dans le délai, comme un fil au travail. Sans cela,
/// un fil au repos qui ne reprenait pas (pris dans une attente, ou jamais réveillé) restait
/// invisible : rien au journal. Il retourne au repos de lui-même à sa prochaine attente
/// ([`au_repos`]). Sans effet si aucun fil n'a ce nom.
pub(crate) fn attendre_le_fil(nom: &str) {
    if let Some(f) = fil_nomme(nom) {
        f.attendre();
    }
}

/// Du travail attend-il le fil inscrit sous ce nom ([`attendre_le_fil`]), pas encore repris ?
pub(crate) fn fil_attendu(nom: &str) -> bool {
    fil_nomme(nom).is_some_and(|f| f.attendu.load(Ordering::Acquire))
}

/// Garde de [`traitement`] : remet le fil au repos quand elle est lâchée, s'il y était.
#[must_use = "le fil retourne au repos quand cette valeur est lâchée"]
pub(crate) struct Traitement {
    fil: Option<Arc<Fil>>,
}

/// Un message traité **pendant l'attente** du fil (un message envoyé par un autre fil, que
/// Windows fait traiter au fond de `GetMessageW`, sans passer par la boucle) : le fil quitte le
/// repos le temps du traitement (un blocage y est vu), puis y retourne. Sans effet si le fil
/// n'est pas au repos (message tiré par sa boucle, boucle imbriquée…).
pub(crate) fn traitement() -> Traitement {
    let fil = COURANT
        .try_with(|c| c.borrow().clone())
        .ok()
        .flatten()
        .filter(|f| f.est_au_repos());
    if let Some(f) = &fil {
        f.battre();
    }
    Traitement { fil }
}

impl Drop for Traitement {
    fn drop(&mut self) {
        if let Some(f) = self.fil.take() {
            f.reposer();
        }
    }
}
