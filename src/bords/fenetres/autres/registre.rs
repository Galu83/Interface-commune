//! Les fenêtres ouvertes, rangées par leur clé ([`Registre`]), et ce que tout fil demande à
//! chacune sans attendre son dessin ([`Marques`], C-133).

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

use ic_coeur::gestes::attentes::attente_avant_creation;
use ic_coeur::gestes::rouverture::Rouverture;
use ic_coeur::gestes::secours::{Fautes, Relance};

use super::delais::dernier_changement;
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
    /// Depuis quand elle est à l'écran (C-141).
    a_l_ecran: ALEcran,
    /// Les fois où son dessin a fait perdre la boucle des fenêtres (C-143). Par le fil des
    /// fenêtres seulement ; verrou tenu le temps d'un échange.
    fautes: Mutex<Fautes<Instant>>,
}

/// Ce que la création d'une fenêtre attend, lu une fois : la décision ([`FaitsDeCreation::attente_a`])
/// ne lit ni l'horloge ni l'état partagé, elle reçoit l'heure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct FaitsDeCreation {
    /// Déjà dessinée, ou fenêtre gardée reprise.
    pub(super) creee: bool,
    /// Pas de nouvel essai de création avant cet instant (après une création ratée).
    pub(super) pas_avant: Option<Instant>,
    /// L'heure du dernier changement d'affichage de Windows.
    pub(super) affichage_change: Option<Instant>,
    /// L'attente due aux fenêtres qui viennent d'être détruites.
    pub(super) destruction: Option<Duration>,
}

impl FaitsDeCreation {
    /// Combien de temps la création attend encore à `maintenant` (`None` : elle peut être
    /// tentée). Une fenêtre déjà créée n'attend jamais ; sinon, le cœur décide
    /// ([`attente_avant_creation`]).
    pub(super) fn attente_a(&self, maintenant: Instant) -> Option<Duration> {
        if self.creee {
            return None;
        }
        let essai = self.pas_avant.and_then(|t| t.checked_duration_since(maintenant));
        let depuis = self
            .affichage_change
            .map(|t| maintenant.saturating_duration_since(t));
        attente_avant_creation(depuis, essai, self.destruction)
    }
}

/// Depuis quand une fenêtre est à l'écran ; `None` : elle n'y est pas (encore). Le fil des
/// fenêtres l'écrit, les poignées la lisent ; verrou tenu le temps d'un échange.
type ALEcran = Arc<Mutex<Option<Instant>>>;

impl Marques {
    /// Combien de temps la création attend encore avant son nouvel essai (`None` : elle peut
    /// être tentée). Seule une fenêtre jamais dessinée attend : une fenêtre déjà créée est
    /// dessinée à chaque image, egui détruirait celle qui ne l'est pas.
    pub(super) fn attente(&self, maintenant: Instant, destruction: Option<Duration>) -> Option<Duration> {
        let faits = FaitsDeCreation {
            creee: self.creee.load(Ordering::Acquire),
            pas_avant: *verrou(&self.pas_avant),
            affichage_change: dernier_changement(),
            destruction,
        };
        faits.attente_a(maintenant)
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

    /// Une image commence, ou la fenêtre se ferme. `montree` : ses images précédentes l'avaient
    /// déjà montrée, et rien ne vient de la cacher ni de la faire passer devant. Vraie deux images
    /// de suite au moins, donc : l'ordre de montrer, donné à la fin d'une image, est alors exécuté
    /// par Windows (C-141).
    pub(super) fn presence(&self, montree: bool) {
        let mut depuis = verrou(&self.a_l_ecran);
        if !montree {
            *depuis = None;
        } else if depuis.is_none() {
            *depuis = Some(Instant::now());
        }
    }

    /// Sa fenêtre de Windows est une fenêtre gardée, reprise.
    pub(super) fn reprise(&self) {
        self.creee.store(true, Ordering::Release);
        self.a_reprendre.store(true, Ordering::Release);
    }

    /// Sa fenêtre de Windows est morte avec sa boucle (C-135) : à créer et à montrer de nouveau.
    pub(super) fn oubliee(&self) {
        self.montree.store(false, Ordering::Release);
        self.creee.store(false, Ordering::Release);
        self.a_reprendre.store(false, Ordering::Release);
        *verrou(&self.pas_avant) = None;
        self.presence(false);
    }

    /// Son dessin fait perdre la boucle des fenêtres (C-143).
    pub(super) fn fautive(&self) {
        verrou(&self.fautes).noter(Instant::now());
    }

    /// La boucle est relancée : que devient-elle (C-143) ?
    pub(super) fn relancer(&self) -> Relance {
        verrou(&self.fautes).relancer()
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
    /// La même clé rouverte alors que cette fenêtre est encore là (C-134). Verrou tenu le temps
    /// d'un échange, sous le registre ou seul ; ce qui en sort est lâché hors de tout verrou.
    pub(super) suite: Mutex<Rouverture<Partagee>>,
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
            suite: Mutex::default(),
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

/// Désigne une fenêtre ouverte, et pas une autre ouverte plus tard sous la même clé.
#[derive(Clone)]
pub(crate) struct Jeton {
    fenetre: Weak<Ouverte>,
    a_l_ecran: ALEcran,
}

impl Jeton {
    pub(super) fn de(f: &Partagee) -> Jeton {
        Jeton {
            fenetre: Arc::downgrade(f),
            a_l_ecran: f.marques.a_l_ecran.clone(),
        }
    }

    /// Depuis quand cette fenêtre est à l'écran ([`crate::toutes_faites::Poignee::montree_depuis`]).
    pub(crate) fn montree_depuis(&self) -> Option<Instant> {
        *verrou(&self.a_l_ecran)
    }
}

/// Les fenêtres ouvertes, par leur clé.
#[derive(Default)]
pub(super) struct Registre {
    pub(super) fenetres: BTreeMap<String, Partagee>,
    /// Les fenêtres fermées par leur poignée ([`AutresFenetres::retirer`](super::AutresFenetres::retirer)),
    /// plus ouvertes pour personne, qui attendent que le fil des fenêtres les range.
    pub(super) partantes: Vec<(String, Partagee)>,
}

impl Registre {
    /// Ôte cette fenêtre, et pas une autre ouverte depuis sous la même clé ; celle demandée
    /// pendant qu'elle se fermait prend sa place (C-134), sous le même verrou : aucune demande ne
    /// tombe entre les deux. L'appelant en garde une poignée (`f`) : son contenu n'est jamais
    /// détruit ici, sous le verrou du registre.
    pub(super) fn oter(&mut self, cle: &str, f: &Partagee) {
        // Fermée aussi par sa poignée au même moment : rangée une seule fois.
        self.partantes.retain(|(_, p)| !Arc::ptr_eq(p, f));
        if self.fenetres.get(cle).is_some_and(|g| Arc::ptr_eq(g, f)) {
            self.fenetres.remove(cle);
            if let Some(suite) = verrou(&f.suite).prendre() {
                self.fenetres.insert(cle.into(), suite);
            }
        }
    }

    /// Met la fenêtre de ce jeton, si elle est encore ouverte, parmi les partantes. Rend
    /// l'ouverture de la même clé qui attendait, à lâcher hors de tout verrou.
    #[must_use = "la demande rendue est à lâcher hors de tout verrou"]
    pub(super) fn retirer(&mut self, cle: &str, jeton: &Jeton) -> Option<Partagee> {
        let voulue = jeton.fenetre.as_ptr();
        if !self.fenetres.get(cle).is_some_and(|f| Arc::as_ptr(f) == voulue) {
            return None;
        }
        let f = self.fenetres.remove(cle)?;
        let suite = verrou(&f.suite).prendre();
        f.marques.presence(false);
        self.partantes.push((cle.into(), f));
        suite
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
