//! Les autres fenêtres du logiciel dans la boucle de la bibliothèque ([`AutresFenetres`]) :
//! chacune est une fenêtre de plus d'egui, dessinée avec la fenêtre principale ; le détail et un
//! exemple : [`crate::autres_fenetres`]. Ici, ce que tout fil leur demande ; puis :
//!
//! - `ouverture` : comment ouvrir une fenêtre, ce qu'elle dessine, ce qu'elle reçoit ;
//! - `registre` : les fenêtres ouvertes, par clé, et ce que tout fil leur demande (C-133) ;
//! - `fenetre` : une fenêtre ouverte, son image, sa fenêtre de Windows ;
//! - `image` : une image de toutes les fenêtres, celles à créer, celles à fermer ;
//! - `garage` : les fenêtres fermées, gardées cachées et reprises (C-131) ;
//! - `relance` : la boucle perdue puis relancée, les fenêtres remontrées (C-135) ;
//! - `reveil` : le réveil de la fenêtre principale, qui les dessine ;
//! - `delais` : le signal d'un changement d'affichage ; les attentes avant une création
//!   (création ratée, affichage changé, destruction récente) se décident dans le cœur
//!   (`ic_coeur::gestes::attentes`) ;
//! - `essais` : les essais, sur le faux moteur egui (`super::faux_moteur`).

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};

use egui::ViewportId;
use ic_coeur::gestes::garage::Garage;

use crate::bords::verrou::verrou;

mod delais;
mod fenetre;
mod garage;
mod image;
mod ouverture;
mod registre;
mod relance;
mod reveil;

#[cfg(test)]
mod essais;

pub(crate) use delais::affichage_change;
pub use delais::depuis_le_changement;
pub use fenetre::{IMAGES_CACHEES, garder_cachees};
pub use ic_coeur::gestes::attentes::{APRES_CHANGEMENT_D_AFFICHAGE, attente_avant_creation};
// L'ancien nom, gardé pour les logiciels (`docs/MIGRATION.md`, « Les noms d'avant ») : « reprise »
// désigne aussi la reprise des fenêtres perdues (`fenetres::Reprise`).
pub use ic_coeur::gestes::attentes::APRES_CHANGEMENT_D_AFFICHAGE as REPRISE;
pub use ic_coeur::gestes::garage::GARAGE_MAX;
pub use ouverture::{Cadre, Contenu, Ouverture};
pub(crate) use registre::Jeton;

use garage::Gardee;
use ic_coeur::gestes::attentes::Destructions;
use registre::{Ouverte, Registre};

/// Les autres fenêtres du logiciel. Se clone et s'utilise depuis n'importe quel fil ; la
/// fenêtre principale de la boucle (le volet) les dessine par [`AutresFenetres::montrer`].
#[derive(Clone, Default)]
pub struct AutresFenetres {
    registre: Arc<Mutex<Registre>>,
    contexte: Arc<Mutex<Option<egui::Context>>>,
    /// La fenêtre principale de la boucle (le volet, cachée au repos), 0 tant qu'elle n'est pas
    /// prête : une demande venue d'un autre fil la réveille.
    racine: Arc<AtomicIsize>,
    /// Les fenêtres retirées qui n'ont pas encore disparu (les créations attendent).
    destructions: Arc<Mutex<Destructions<std::time::Instant>>>,
    /// Les fenêtres fermées gardées cachées (C-131).
    garage: Arc<Mutex<Garage<Gardee>>>,
    /// Le contexte egui de la boucle qui a dessiné la dernière fois (C-135).
    boucle: Arc<Mutex<Option<egui::Context>>>,
    /// L'heure du réveil déjà programmé de la fenêtre principale ([`AutresFenetres::reveiller_dans`]).
    reveil_a: Arc<Mutex<Option<std::time::Instant>>>,
    /// Les réveils programmés qui ont sonné (essais).
    #[cfg(test)]
    reveils: Arc<std::sync::atomic::AtomicU32>,
}

/// L'identifiant egui de la fenêtre de cette clé.
pub(crate) fn id_de(cle: &str) -> ViewportId {
    ViewportId::from_hash_of(("interface-commune", cle))
}

impl AutresFenetres {
    /// Ouvre la fenêtre de cette clé (une seule à la fois par clé). Déjà ouverte : elle passe
    /// devant, son contenu ne change pas, et la réponse est `false`. Si elle est justement en train
    /// de se fermer (sa croix, son contenu), celle-ci s'ouvre à sa place (C-134), et la réponse est
    /// `false` quand même. Le contenu d'une ouverture refusée est lâché à l'image suivante, sur
    /// le fil des fenêtres (tout de suite, par l'appelant, si la même clé est rouverte ou
    /// fermée avant).
    ///
    /// **La clé va au journal**, à la place du titre : un nom fixe du code, jamais un texte de
    /// l'utilisateur ni le nom d'un appareil.
    pub fn ouvrir(&self, cle: &str, ouverture: Ouverture, contenu: impl Contenu) -> bool {
        self.ouvrir_boite(cle, ouverture, Box::new(contenu))
    }

    /// Comme [`AutresFenetres::ouvrir`], pour un contenu déjà en boîte.
    pub(crate) fn ouvrir_boite(&self, cle: &str, ouverture: Ouverture, contenu: Box<dyn Contenu>) -> bool {
        self.ajouter(cle, ouverture, contenu, true).is_some()
    }

    /// Ouvre une fenêtre et rend son jeton. `None` : déjà ouverte, et **celle-ci ne s'ouvrira
    /// pas**, même si l'autre se ferme au même moment : personne n'aurait de quoi la changer ni la
    /// fermer (C-134). Son contenu est lâché tout de suite.
    pub(crate) fn inscrire(
        &self,
        cle: &str,
        ouverture: Ouverture,
        contenu: Box<dyn Contenu>,
    ) -> Option<Jeton> {
        self.ajouter(cle, ouverture, contenu, false)
    }

    /// `suivre` : si la fenêtre déjà ouverte se ferme en ce moment, celle-ci prend sa place. Un
    /// contenu refusé est lâché à la sortie, une fois le registre rendu.
    fn ajouter(
        &self,
        cle: &str,
        ouverture: Ouverture,
        contenu: Box<dyn Contenu>,
        suivre: bool,
    ) -> Option<Jeton> {
        let (jeton, _remplacee) = {
            let mut r = verrou(&self.registre);
            if let Some(f) = r.fenetres.get(cle) {
                // Fermée mais pas encore partie : elle reste ouverte. Son contenu ou sa croix la
                // ferme peut-être en ce moment : celle-ci la remplace alors.
                f.marques.fermer.store(false, Ordering::Release);
                f.marques.devant.store(true, Ordering::Release);
                let remplacee = if suivre {
                    verrou(&f.suite).demander(Ouverte::neuve(ouverture, contenu, None))
                } else {
                    None
                };
                (None, remplacee)
            } else {
                // Une fenêtre gardée de la même clé et de la même forme est reprise (C-131).
                let gardee = self.reprendre(cle, &ouverture);
                let f = Ouverte::neuve(ouverture, contenu, gardee);
                let jeton = Jeton::de(&f);
                r.fenetres.insert(cle.into(), f);
                (Some(jeton), None)
            }
        };
        self.reveiller();
        jeton
    }

    /// Ferme la fenêtre de cette clé (rien si elle n'est pas ouverte).
    pub fn fermer(&self, cle: &str) {
        // Une ouverture de la même clé qui attendait est lâchée à la sortie, hors de tout verrou.
        let _suite = verrou(&self.registre).fenetres.get(cle).and_then(|f| {
            f.marques.fermer.store(true, Ordering::Release);
            verrou(&f.suite).prendre()
        });
        self.reveiller();
    }

    /// Ferme toutes les fenêtres.
    pub fn tout_fermer(&self) {
        let _suites: Vec<_> = verrou(&self.registre)
            .fenetres
            .values()
            .filter_map(|f| {
                f.marques.fermer.store(true, Ordering::Release);
                verrou(&f.suite).prendre()
            })
            .collect();
        self.reveiller();
    }

    /// Ferme cette fenêtre-là, et elle seule (sa poignée le demande) : elle n'est tout de suite
    /// plus ouverte pour personne, une ouverture de la même clé en fait une neuve (C-134) ; le fil
    /// des fenêtres la range à l'image suivante.
    pub(crate) fn retirer(&self, cle: &str, jeton: &Jeton) {
        let _suite = verrou(&self.registre).retirer(cle, jeton);
        self.reveiller();
    }

    /// Une fenêtre de cette clé est-elle ouverte ? Non dès que sa fermeture est demandée.
    pub fn ouverte(&self, cle: &str) -> bool {
        verrou(&self.registre)
            .fenetres
            .get(cle)
            .is_some_and(|f| !f.marques.fermer.load(Ordering::Acquire))
    }

    /// Les clés des fenêtres ouvertes.
    pub fn cles(&self) -> Vec<String> {
        verrou(&self.registre).fenetres.keys().cloned().collect()
    }

    /// Fait passer la fenêtre devant (et la sort de la barre des tâches si elle y est
    /// réduite).
    pub fn devant(&self, cle: &str) {
        if let Some(f) = verrou(&self.registre).fenetres.get(cle) {
            f.marques.devant.store(true, Ordering::Release);
        }
        self.reveiller();
    }

    /// Faut-il une image complète de la fenêtre principale même cachée ? Oui tant qu'une
    /// fenêtre doit s'ouvrir (encore cachée), passer devant ou se fermer : une fenêtre cachée
    /// sans fenêtre visible n'aurait sinon aucune image.
    pub fn a_faire(&self) -> bool {
        self.prochaine_image().is_some()
    }

    /// Dans combien de temps la fenêtre principale doit faire une image complète, même
    /// cachée (`None` : rien à faire). `Some(0)` : tout de suite ; plus : une fenêtre dont la
    /// création a raté attend son nouvel essai (`NOUVEL_ESSAI`) au lieu de le refaire à
    /// chaque image.
    pub(crate) fn prochaine_image(&self) -> Option<std::time::Duration> {
        let maintenant = std::time::Instant::now();
        let destruction = self.attente_destruction();
        let r = verrou(&self.registre);
        if !r.partantes.is_empty() {
            return Some(std::time::Duration::ZERO);
        }
        r.fenetres
            .values()
            .filter_map(|f| f.marques.a_faire_dans(maintenant, destruction))
            .min()
    }
    /// Essais : les fenêtres n'attendent plus leur nouvel essai de création.
    #[cfg(test)]
    fn sans_attente(&self) {
        for f in verrou(&self.registre).fenetres.values() {
            *verrou(&f.marques.pas_avant) = None;
        }
    }
}
