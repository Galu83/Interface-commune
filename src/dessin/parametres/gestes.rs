//! Les gestes des Paramètres rendus au logiciel : un changement (bulle « Annuler »), un
//! changement à confirmer (« Conserver ces modifications ? »), « Revenir », le délai écoulé
//! et la fermeture. Le cœur décide (`ic_coeur::parametres::envois`) ; ici, on passe au
//! logiciel ce qu'il a décidé, dans l'ordre.
//!
//! L'heure arrive en paramètre (`maintenant`) : celle de l'image, lue une fois par
//! [`crate::parametres`] (`Parametres::heure`). Seules les deux portes que le logiciel appelle
//! entre deux images (`changer` et `changer_a_confirmer`) lisent l'horloge : l'image d'avant
//! peut être loin, le volet ne se redessine pas au repos.

use std::time::Instant;

#[cfg(doc)]
use super::Contexte;
use super::Parametres;
use crate::parametres::modele::{self, Changement, Valeur};
use crate::{IssueConfirmation, Reglages};
use ic_coeur::parametres::{Envoi, envois};

impl Parametres {
    /// Passe au logiciel, dans l'ordre, ce que le cœur a décidé de lui rendre.
    pub(super) fn envoyer(l: &dyn Reglages, envois: Vec<Envoi>) {
        for e in envois {
            match e {
                Envoi::Changer(cle, valeur) => l.changer(&cle, valeur),
                Envoi::Remettre(avant) => l.remettre(&avant),
            }
        }
    }

    /// Un changement : rendu au logiciel tout de suite, et la bulle « Annuler ».
    pub fn changer(&mut self, l: &dyn Reglages, cle: &str, titre: &str, avant: Valeur, apres: Valeur) {
        self.changer_a(l, cle, titre, avant, apres, Instant::now());
    }

    /// Comme [`Parametres::changer`], à l'heure `maintenant`.
    pub(crate) fn changer_a(
        &mut self,
        l: &dyn Reglages,
        cle: &str,
        titre: &str,
        avant: Valeur,
        apres: Valeur,
        maintenant: Instant,
    ) {
        let e = envois::changer(&mut self.annulation, cle, titre, avant, apres, maintenant);
        Self::envoyer(l, e);
    }

    /// Un groupe de changements : tous rendus au logiciel, une seule bulle « Annuler ».
    pub(crate) fn changer_groupe(
        &mut self,
        l: &dyn Reglages,
        titre: &str,
        changements: Vec<Changement>,
        maintenant: Instant,
    ) {
        let e = envois::changer_groupe(&mut self.annulation, titre, changements, maintenant);
        Self::envoyer(l, e);
    }

    /// Un changement **à confirmer** : rendu au logiciel tout de suite, puis la carte
    /// « Conserver ces modifications ? » ([`Contexte::changer_a_confirmer`]).
    pub fn changer_a_confirmer(
        &mut self,
        l: &dyn Reglages,
        cle: &str,
        titre: &str,
        avant: Valeur,
        apres: Valeur,
    ) {
        self.changer_a_confirmer_a(l, cle, titre, avant, apres, Instant::now());
    }

    /// Comme [`Parametres::changer_a_confirmer`], à l'heure `maintenant`.
    pub(crate) fn changer_a_confirmer_a(
        &mut self,
        l: &dyn Reglages,
        cle: &str,
        titre: &str,
        avant: Valeur,
        apres: Valeur,
        maintenant: Instant,
    ) {
        self.tic_a(l, maintenant);
        let (an, co) = (&mut self.annulation, &mut self.confirmation);
        let e = envois::changer_a_confirmer(an, co, cle, titre, avant, apres, maintenant);
        self.envoyer_a_confirmer(l, e, maintenant);
    }

    /// Un groupe de changements **à confirmer**, d'un seul coup.
    pub(crate) fn changer_groupe_a_confirmer(
        &mut self,
        l: &dyn Reglages,
        titre: &str,
        changements: Vec<Changement>,
        maintenant: Instant,
    ) {
        self.tic_a(l, maintenant);
        let (an, co) = (&mut self.annulation, &mut self.confirmation);
        let e = envois::changer_groupe_a_confirmer(an, co, titre, changements, maintenant);
        self.envoyer_a_confirmer(l, e, maintenant);
    }

    /// Un brouillon entier **à confirmer** : `avant` est son état avant ce changement (le
    /// logiciel l'a déjà modifié).
    pub(crate) fn brouillon_a_confirmer(
        &mut self,
        l: &dyn Reglages,
        titre: &str,
        avant: modele::Instantane,
        maintenant: Instant,
    ) {
        self.tic_a(l, maintenant);
        let (an, co) = (&mut self.annulation, &mut self.confirmation);
        let e = envois::brouillon_a_confirmer(an, co, titre, avant, maintenant);
        self.envoyer_a_confirmer(l, e, maintenant);
    }

    /// Passe au logiciel un changement à confirmer. Un réglage remis à sa valeur d'avant peut
    /// fermer la question sans réponse : l'état d'avant est revenu, le logiciel l'apprend après
    /// ce changement.
    fn envoyer_a_confirmer(&self, l: &dyn Reglages, envois: Vec<Envoi>, maintenant: Instant) {
        let rendue = !envois.is_empty() && self.confirmation.en_attente(maintenant).is_none();
        Self::envoyer(l, envois);
        if rendue {
            l.confirmation_finie(IssueConfirmation::Rendue);
        }
    }

    /// « Conserver » : les changements restent, et le logiciel l'apprend.
    pub(crate) fn conserver(&mut self, l: &dyn Reglages, maintenant: Instant) {
        if self.confirmation.conserver(maintenant) {
            l.confirmation_finie(IssueConfirmation::Conservee);
        }
    }

    /// « Revenir » : tout revient comme avant le premier changement à confirmer. Appelé aussi
    /// par la fermeture des Paramètres ([`Parametres::fermer`]).
    pub fn revenir(&mut self, l: &dyn Reglages) {
        let e = envois::revenir(&mut self.annulation, &mut self.confirmation);
        // Une question ouverte a toujours quelque chose à rendre ; sans elle, rien.
        let ouverte = !e.is_empty();
        Self::envoyer(l, e);
        if ouverte {
            l.confirmation_finie(IssueConfirmation::Rendue);
        }
    }

    /// À chaque image (la bibliothèque le fait, à l'heure de l'image) : le délai de
    /// « Conserver » est-il écoulé à `maintenant` ? Alors tout revient comme avant. Rend `true`
    /// si cela vient d'arriver. Les essais donnent une heure inventée (pas d'attente de 15 s).
    pub fn tic_a(&mut self, l: &dyn Reglages, maintenant: Instant) -> bool {
        match envois::echu(&mut self.annulation, &mut self.confirmation, maintenant) {
            Some(e) => {
                Self::envoyer(l, e);
                l.confirmation_finie(IssueConfirmation::Rendue);
                true
            }
            None => false,
        }
    }

    /// Les Paramètres se ferment : ce qui attendait « Conserver » revient comme avant
    /// ([`Parametres::revenir`]), avant que le logiciel enregistre ([`Reglages::peut_fermer`]).
    pub fn fermer(&mut self, l: &dyn Reglages) {
        self.revenir(l);
    }
}
