//! Les fenêtres ouvertes, rangées par leur clé ([`Registre`]), et ce que tout fil demande à
//! chacune sans attendre son dessin ([`Marques`], C-133).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::delais::{attente_avant_creation, depuis_le_changement};
use super::fenetre::Fenetre;
use super::garage::Gardee;
use super::ouverture::{Contenu, Ouverture};
use crate::bords::verrou::verrou;

/// Ce que tout fil demande à une fenêtre ouverte, ou lit d'elle, sans la toucher elle-même : le
/// fil des fenêtres l'a en main pendant tout son dessin (C-133).
#[derive(Default)]
pub(super) struct Marques {
    /// Elle doit se fermer, quoi qu'en dise son contenu. Changée sous le registre seulement.
    pub(super) fermer: AtomicBool,
    /// Elle doit passer devant.
    pub(super) devant: AtomicBool,
    /// Elle est montrée.
    pub(super) montree: AtomicBool,
    /// Déjà dessinée, ou fenêtre gardée reprise : sa création n'attend plus rien.
    creee: AtomicBool,
    /// Fenêtre gardée reprise (C-131), pas encore dessinée.
    pub(super) a_reprendre: AtomicBool,
    /// Pas de nouvel essai de création avant cet instant (après une création ratée). Verrou tenu
    /// le temps de lire ou d'écrire l'heure, jamais plus.
    pub(super) pas_avant: Mutex<Option<Instant>>,
}

impl Marques {
    /// Combien de temps la création attend encore avant son nouvel essai (`None` : elle peut
    /// être tentée). Seule une fenêtre jamais dessinée attend : une fenêtre déjà créée est
    /// dessinée à chaque image, egui détruirait celle qui ne l'est pas.
    pub(super) fn attente(&self, maintenant: Instant, destruction: Option<Duration>) -> Option<Duration> {
        if self.creee.load(Ordering::Acquire) {
            return None;
        }
        let essai = verrou(&self.pas_avant).and_then(|t| t.checked_duration_since(maintenant));
        attente_avant_creation(depuis_le_changement(), essai, destruction)
    }

    /// Dans combien de temps la fenêtre principale doit faire une image pour cette fenêtre
    /// (`None` : rien à faire).
    pub(super) fn a_faire_dans(
        &self,
        maintenant: Instant,
        destruction: Option<Duration>,
    ) -> Option<Duration> {
        if self.fermer.load(Ordering::Acquire) {
            return Some(Duration::ZERO);
        }
        if let Some(d) = self.attente(maintenant, destruction) {
            return Some(d);
        }
        (!self.montree.load(Ordering::Acquire) || self.devant.load(Ordering::Acquire))
            .then_some(Duration::ZERO)
    }

    /// Sa fenêtre de Windows est une fenêtre gardée, reprise.
    pub(super) fn reprise(&self) {
        self.creee.store(true, Ordering::Release);
        self.a_reprendre.store(true, Ordering::Release);
    }

    /// Elle est dessinée.
    pub(super) fn dessinee(&self) {
        self.creee.store(true, Ordering::Release);
        self.a_reprendre.store(false, Ordering::Release);
    }
}

/// Une fenêtre ouverte, dans le registre.
pub(super) struct Ouverte {
    pub(super) marques: Marques,
    /// La fenêtre, absente pendant que le fil des fenêtres l'a en main ([`Ouverte::avec`]).
    fenetre: Mutex<Option<Fenetre>>,
}

pub(super) type Partagee = Arc<Ouverte>;

impl Ouverte {
    /// Une fenêtre à ouvrir ; `gardee` : la fenêtre de Windows qu'elle reprend (C-131).
    pub(super) fn neuve(ouverture: Ouverture, contenu: Box<dyn Contenu>, gardee: Option<Gardee>) -> Partagee {
        let marques = Marques::default();
        let mut fenetre = Fenetre::new(ouverture, contenu);
        if let Some(g) = gardee {
            marques.reprise();
            fenetre.reprendre(g);
        }
        Arc::new(Ouverte {
            marques,
            fenetre: Mutex::new(Some(fenetre)),
        })
    }

    /// Prend la fenêtre en main le temps de `faire`, **aucun verrou tenu** : egui et le contenu y
    /// travaillent, et le contenu peut appeler toutes les fonctions publiques d'`AutresFenetres`,
    /// sur sa propre fenêtre aussi (C-133). Par le fil des fenêtres seulement. `None` : elle est
    /// déjà en main (un contenu qui ferait dessiner les fenêtres pendant son propre dessin).
    pub(super) fn avec<R>(&self, faire: impl FnOnce(&mut Fenetre) -> R) -> Option<R> {
        let fenetre = verrou(&self.fenetre).take()?;
        let mut main = EnMain {
            ouverte: self,
            fenetre: Some(fenetre),
        };
        main.fenetre.as_mut().map(faire)
    }

    /// Essais : le verrou de la fenêtre est libre.
    #[cfg(test)]
    pub(super) fn libre(&self) -> bool {
        self.fenetre.try_lock().is_ok()
    }
}

/// Une fenêtre en main ([`Ouverte::avec`]) : rendue à la fin, même si le contenu panique.
struct EnMain<'a> {
    ouverte: &'a Ouverte,
    fenetre: Option<Fenetre>,
}

impl Drop for EnMain<'_> {
    fn drop(&mut self) {
        *verrou(&self.ouverte.fenetre) = self.fenetre.take();
    }
}

/// Les fenêtres ouvertes, par leur clé.
#[derive(Default)]
pub(super) struct Registre {
    pub(super) fenetres: BTreeMap<String, Partagee>,
}

impl Registre {
    /// Ôte cette fenêtre, et pas une autre ouverte depuis sous la même clé. L'appelant en garde
    /// une poignée (`f`) : son contenu n'est jamais détruit ici, sous le verrou du registre.
    pub(super) fn oter(&mut self, cle: &str, f: &Partagee) {
        if self.fenetres.get(cle).is_some_and(|g| Arc::ptr_eq(g, f)) {
            self.fenetres.remove(cle);
        }
    }

    /// Ôte cette fenêtre si elle doit se fermer ; vrai si c'est le cas. Décidé et fait sous le
    /// même verrou : une ouverture de la même clé vient avant (elle la garde ouverte) ou après
    /// (elle en fait une neuve), jamais entre les deux, où elle était perdue (C-133).
    pub(super) fn oter_si_voulu(&mut self, cle: &str, f: &Partagee) -> bool {
        let voulu = f.marques.fermer.load(Ordering::Acquire);
        if voulu {
            self.oter(cle, f);
        }
        voulu
    }
}
