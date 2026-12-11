//! Les autres fenêtres du logiciel dans la boucle de la bibliothèque ([`AutresFenetres`]) :
//! chacune est une fenêtre de plus d'egui, dessinée avec la fenêtre principale ; le détail et un
//! exemple : [`crate::autres_fenetres`]. Ici, ce que tout fil leur demande ; puis :
//!
//! - `ouverture` : comment ouvrir une fenêtre, ce qu'elle dessine, ce qu'elle reçoit ;
//! - `registre` : les fenêtres ouvertes, par clé ;
//! - `fenetre` : une fenêtre ouverte, son image, sa fenêtre de Windows ;
//! - `image` : une image de toutes les fenêtres, celles à créer, celles à fermer ;
//! - `reveil` : le réveil de la fenêtre principale, qui les dessine ;
//! - `delais` : les attentes avant une création (création ratée, affichage changé,
//!   destruction récente) ;
//! - `essais` : les essais, sur le faux moteur egui (`super::faux_moteur`).

use std::sync::{Arc, Mutex};

use crate::bords::verrou::verrou;

use egui::ViewportId;

mod delais;
mod fenetre;
mod image;
mod ouverture;
mod registre;
mod reveil;

#[cfg(test)]
mod essais;

pub use delais::{
    APRES_DESTRUCTION, CREATIONS_MAX, DESTRUCTION_MAX, REPRISE, affichage_change, attente_apres_destruction,
    attente_avant_creation, depuis_le_changement,
};
pub use fenetre::{IMAGES_CACHEES, garder_cachees};
pub use ouverture::{Cadre, Contenu, Ouverture};

use delais::Destructions;
use fenetre::Fenetre;
use registre::Registre;

/// Les autres fenêtres du logiciel. Se clone et s'utilise depuis n'importe quel fil ; la
/// fenêtre principale de la boucle (le volet) les dessine par [`AutresFenetres::montrer`].
#[derive(Clone, Default)]
pub struct AutresFenetres {
    registre: Arc<Mutex<Registre>>,
    contexte: Arc<Mutex<Option<egui::Context>>>,
    /// La fenêtre principale de la boucle (le volet, cachée au repos), 0 tant qu'elle n'est pas
    /// prête : une demande venue d'un autre fil la réveille.
    racine: Arc<std::sync::atomic::AtomicIsize>,
    /// Les fenêtres retirées qui n'ont pas encore disparu (les créations attendent).
    destructions: Arc<Mutex<Destructions>>,
    /// L'heure du réveil déjà programmé de la fenêtre principale ([`AutresFenetres::reveiller_dans`]).
    reveil_a: Arc<Mutex<Option<std::time::Instant>>>,
    /// Les réveils programmés qui ont sonné (essais).
    #[cfg(test)]
    reveils: Arc<std::sync::atomic::AtomicU32>,
}

/// L'identifiant egui de la fenêtre de cette clé.
pub fn id_de(cle: &str) -> ViewportId {
    ViewportId::from_hash_of(("interface-commune", cle))
}

impl AutresFenetres {
    /// Ouvre la fenêtre de cette clé (une seule à la fois par clé). Déjà ouverte : elle passe
    /// devant, son contenu ne change pas, et la réponse est `false`.
    pub fn ouvrir(&self, cle: &str, ouverture: Ouverture, contenu: impl Contenu) -> bool {
        self.ouvrir_boite(cle, ouverture, Box::new(contenu))
    }

    /// Comme [`AutresFenetres::ouvrir`], pour un contenu déjà en boîte.
    pub fn ouvrir_boite(&self, cle: &str, ouverture: Ouverture, contenu: Box<dyn Contenu>) -> bool {
        let nouvelle = {
            let mut r = verrou(&self.registre);
            if let Some(f) = r.fenetres.get(cle) {
                let mut f = verrou(f);
                if f.fermer {
                    // Fermée mais pas encore partie : elle reste ouverte.
                    f.fermer = false;
                }
                f.devant = true;
                false
            } else {
                let titre = ouverture.titre.clone();
                r.fenetres.insert(
                    cle.into(),
                    Arc::new(Mutex::new(Fenetre {
                        ouverture,
                        contenu,
                        titre,
                        images: 0,
                        montree: false,
                        hwnd: None,
                        sombre: None,
                        voilee: None,
                        devant: false,
                        fermer: false,
                        consulte: false,
                        ratees: 0,
                        pas_avant: None,
                    })),
                );
                true
            }
        };
        self.reveiller();
        nouvelle
    }

    /// Ferme la fenêtre de cette clé (rien si elle n'est pas ouverte).
    pub fn fermer(&self, cle: &str) {
        if let Some(f) = verrou(&self.registre).fenetres.get(cle) {
            verrou(f).fermer = true;
        }
        self.reveiller();
    }

    /// Ferme toutes les fenêtres.
    pub fn tout_fermer(&self) {
        for f in verrou(&self.registre).fenetres.values() {
            verrou(f).fermer = true;
        }
        self.reveiller();
    }

    pub fn ouverte(&self, cle: &str) -> bool {
        verrou(&self.registre)
            .fenetres
            .get(cle)
            .is_some_and(|f| !verrou(f).fermer)
    }

    /// Les clés des fenêtres ouvertes.
    pub fn cles(&self) -> Vec<String> {
        verrou(&self.registre).fenetres.keys().cloned().collect()
    }

    /// Fait passer la fenêtre devant (et la sort de la barre des tâches si elle y est
    /// réduite).
    pub fn devant(&self, cle: &str) {
        if let Some(f) = verrou(&self.registre).fenetres.get(cle) {
            verrou(f).devant = true;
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
    pub fn prochaine_image(&self) -> Option<std::time::Duration> {
        let maintenant = std::time::Instant::now();
        let destruction = self.attente_destruction();
        verrou(&self.registre)
            .fenetres
            .values()
            .filter_map(|f| {
                let f = verrou(f);
                if f.fermer {
                    return Some(std::time::Duration::ZERO);
                }
                if let Some(d) = f.attente(maintenant, destruction) {
                    return Some(d);
                }
                (!f.montree || f.devant).then_some(std::time::Duration::ZERO)
            })
            .min()
    }
    /// Essais : les fenêtres n'attendent plus leur nouvel essai de création.
    #[cfg(test)]
    fn sans_attente(&self) {
        for f in verrou(&self.registre).fenetres.values() {
            verrou(f).pas_avant = None;
        }
    }
}
