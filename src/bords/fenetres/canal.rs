//! Le canal des demandes vers le fil des fenêtres : l'envoi ([`Demandes`], de tout fil), la
//! réception ([`Reception`], sur le fil des fenêtres) et le réveil entre deux fenêtres.

use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, SendError, Sender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ic_coeur::gestes::demandes::phrase_demande_oubliee;

use super::NonLues;
use super::liens::Demande;
use super::surveillance::FIL_DES_FENETRES;
use crate::bords::sonde;
#[cfg(not(windows))]
use crate::bords::verrou::sans_poison;
use crate::bords::verrou::verrou;

/// Le réveil du fil des fenêtres entre deux fenêtres. Sous Windows, il répond en attendant
/// aux messages que Windows envoie aux fenêtres du fil (sinon Windows le croit bloqué).
#[cfg(windows)]
pub(crate) type ReveilDuFil = crate::systeme::ReveilDuFil;

/// Le réveil du fil des fenêtres entre deux fenêtres.
#[cfg(not(windows))]
#[derive(Default)]
pub struct ReveilDuFil {
    sonne: Mutex<bool>,
    cv: std::sync::Condvar,
}

#[cfg(not(windows))]
impl ReveilDuFil {
    /// Réveille le fil qui attend, ou fera rendre la main tout de suite à sa prochaine attente.
    pub fn sonner(&self) {
        *verrou(&self.sonne) = true;
        self.cv.notify_all();
    }

    /// Attend d'être réveillé, `ms` millisecondes au plus.
    pub fn attendre(&self, ms: u32) {
        let attente = Duration::from_millis(u64::from(ms));
        let (mut s, _) = sans_poison(self.cv.wait_timeout_while(verrou(&self.sonne), attente, |s| !*s));
        *s = false;
    }
}

/// Le contexte egui de la fenêtre qui lit les demandes pendant qu'elle est ouverte (la
/// fenêtre du volet et du petit menu, même cachée) : une demande la réveille.
type Lecteur = Arc<Mutex<Option<egui::Context>>>;

/// L'envoi des demandes au fil des fenêtres : chaque demande sonne aussi son réveil, et
/// réveille la fenêtre qui lit les demandes, s'il y en a une.
#[derive(Clone)]
pub struct Demandes {
    envoi: Sender<Demande>,
    reveil: Arc<ReveilDuFil>,
    lecteur: Lecteur,
    /// La fenêtre principale de la boucle (HWND ; 0 tant qu'elle n'est pas prête).
    racine: Arc<std::sync::atomic::AtomicIsize>,
    non_lues: Arc<Mutex<NonLues>>,
}

impl Demandes {
    /// Envoie la demande et réveille le fil des fenêtres, sans attendre qu'il la lise. `Err` (avec la
    /// demande) : ce fil ne lira plus jamais rien.
    pub fn send(&self, d: Demande) -> Result<(), SendError<Demande>> {
        self.compter_l_envoi();
        let r = self.envoi.send(d);
        if r.is_ok() {
            // Du travail attend le fil des fenêtres : la sonde le surveille de nouveau, même
            // s'il s'était dit au repos ; s'il ne lit pas la demande, elle le dit bloqué, avec
            // sa dernière étape. Jamais pour un envoi raté : plus personne ne lit, un fil au
            // repos encore inscrit serait dit bloqué à tort.
            sonde::attendre_le_fil(FIL_DES_FENETRES);
        } else {
            verrou(&self.non_lues).refusee();
        }
        self.reveil.sonner();
        // Copié, le verrou rendu : egui ne s'appelle jamais en le tenant (A12-14).
        let lecteur = verrou(&self.lecteur).clone();
        if let Some(c) = lecteur {
            c.request_repaint();
        }
        // Un message à la fenêtre principale cachée : l'image qui lit la demande se fait dans le
        // contexte de winit, le seul où une fenêtre (les Paramètres…) peut être créée. Un
        // simple `request_repaint` fait peindre la fenêtre cachée hors de ce contexte (minuterie
        // d'eframe) : la création ratait au premier essai. Pendant un réveil de Windows
        // (`crate::reprise`), pas de message : la demande est lue par une image sans dessin,
        // et la fenêtre principale, réveillée plus tard (`AutresFenetres::reveiller_dans`).
        #[cfg(windows)]
        if crate::bords::reprise::attente_avant_dessin().is_none() {
            crate::systeme::reveiller(self.racine.load(Ordering::Acquire));
        }
        r
    }

    /// Compte une demande qui part, avant son envoi. Une demande d'avant, restée pas lue trop
    /// longtemps, est notée au journal (C-130) : le fil des fenêtres ne lit plus ses demandes, et
    /// sans cette ligne rien ne le disait (chaque clic était noté par la sonde, puis plus rien).
    fn compter_l_envoi(&self) {
        let maintenant = Instant::now();
        let oubliee = {
            let mut n = verrou(&self.non_lues);
            let oubliee = n.oubliee(maintenant);
            n.envoyee(maintenant);
            oubliee
        };
        // Hors du verrou : le journal est au logiciel.
        if let Some((attente, non_lues)) = oubliee {
            let fil = sonde::etat_du_fil_nomme(FIL_DES_FENETRES);
            sonde::noter(phrase_demande_oubliee(attente, non_lues, fil));
        }
    }
}

/// La réception des demandes, côté fil des fenêtres.
pub struct Reception {
    reception: Receiver<Demande>,
    reveil: Arc<ReveilDuFil>,
    lecteur: Lecteur,
    racine: Arc<std::sync::atomic::AtomicIsize>,
    non_lues: Arc<Mutex<NonLues>>,
}

impl Reception {
    /// La prochaine demande déjà arrivée, sans attendre. `Err(())` : plus personne ne peut
    /// en envoyer.
    #[allow(
        clippy::result_unit_err,
        reason = "la seule erreur possible : plus personne ne peut envoyer"
    )]
    pub fn prendre(&self) -> Result<Option<Demande>, ()> {
        match self.reception.try_recv() {
            Ok(d) => {
                self.lue();
                Ok(Some(d))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(()),
        }
    }

    fn lue(&self) {
        verrou(&self.non_lues).lue();
    }

    /// Depuis combien de temps la plus ancienne demande envoyée attend d'être lue (`None` :
    /// aucune n'attend).
    pub fn attente(&self) -> Option<Duration> {
        verrou(&self.non_lues).attente(Instant::now())
    }

    /// La fenêtre principale de la boucle, prête (HWND ; 0 : plus aucune) : chaque demande
    /// envoyée lui adresse un message pour la réveiller ([`Demandes::send`]).
    pub(crate) fn racine(&self, h: isize) {
        self.racine.store(h, Ordering::Release);
    }

    /// La fenêtre qui lit les demandes (`None` : plus aucune).
    pub(crate) fn lecteur(&self, c: Option<egui::Context>) {
        *verrou(&self.lecteur) = c;
    }

    /// La prochaine demande, en l'attendant. `None` quand plus personne ne peut en envoyer.
    pub(crate) fn recevoir(&self) -> Option<Demande> {
        loop {
            match self.reception.try_recv() {
                Ok(d) => {
                    self.lue();
                    return Some(d);
                }
                Err(TryRecvError::Disconnected) => return None,
                Err(TryRecvError::Empty) => {
                    crate::sonde::battement();
                    self.reveil.attendre(1_000);
                }
            }
        }
    }
}

/// Le canal des demandes vers le fil des fenêtres.
pub fn canal() -> (Demandes, Reception) {
    let (envoi, reception) = std::sync::mpsc::channel();
    let reveil = Arc::new(ReveilDuFil::default());
    let lecteur = Lecteur::default();
    let racine = Arc::new(std::sync::atomic::AtomicIsize::new(0));
    let non_lues = Arc::new(Mutex::new(NonLues::default()));
    (
        Demandes {
            envoi,
            reveil: reveil.clone(),
            lecteur: lecteur.clone(),
            racine: racine.clone(),
            non_lues: non_lues.clone(),
        },
        Reception {
            reception,
            reveil,
            lecteur,
            racine,
            non_lues,
        },
    )
}
