//! Ce que la fenêtre du volet fait des demandes reçues (un clic sur l'icône, les Paramètres, la
//! fin du logiciel) : les lire, montrer la surface voulue, ouvrir les Paramètres ou se fermer.

use eframe::egui::{self, ViewportCommand};

use super::fenetre::Volet;
use super::{Etape, Montrer, discret, noter, ouvrir_parametres};
use crate::fenetres::{
    DEMANDE_OUBLIEE, DejaMontree, Demande, Ouvert, SuiteDeLaDemande, deja_montree, phrase_deja_montree,
    phrase_lue_en_retard, phrase_pas_lues_a_la_sortie, suite,
};
use crate::systeme;
use crate::theme::Surface;

impl Volet<'_> {
    /// Le logiciel a ouvert le volet sur l'alerte d'un choix (`Poste::ouvrir_volet`) : elle est
    /// montrée dès que le volet l'est (encore en mise en place compris), jamais dans le petit
    /// menu.
    pub(super) fn montrer_l_alerte_voulue(&self, ctx: &egui::Context) {
        if self.montree() == Some(Surface::Volet)
            && let Some(cle) = self.liens.prendre_alerte()
        {
            crate::alerte::montrer(ctx, &cle);
        }
    }

    /// Lit les demandes arrivées, sans attendre. Une demande lue en retard, ou laissée sans
    /// être lue parce que la fenêtre se ferme, est notée au journal (C-130).
    pub(super) fn lire(&mut self, ctx: &egui::Context) {
        if let Some(attente) = self.demandes.attente() {
            if self.sortie_voulue.is_some() {
                if !self.pas_lues_notees {
                    self.pas_lues_notees = true;
                    noter(&self.logiciel, phrase_pas_lues_a_la_sortie(attente));
                }
                return;
            }
            if attente >= DEMANDE_OUBLIEE {
                noter(&self.logiciel, phrase_lue_en_retard(attente));
            }
        }
        while self.sortie_voulue.is_none() {
            match self.demandes.prendre() {
                Ok(Some(d)) => self.recevoir(ctx, d),
                Ok(None) => break,
                Err(()) => {
                    self.cacher_tout_de_suite(ctx);
                    self.sortir(ctx);
                    break;
                }
            }
        }
    }

    pub(super) fn recevoir(&mut self, ctx: &egui::Context, d: Demande) {
        let mut suite = suite(&d, self.montree());
        let montrer = Montrer::de(&d);
        if suite == SuiteDeLaDemande::Ignorer {
            // Voulue de nouveau après une demande de fermeture pas encore lue : la dernière gagne.
            if let Some(m) = montrer {
                self.liens.lire_l_ouverture(m.surface, m.clic);
            }
            suite = self.deja_montree(ctx);
        }
        match suite {
            SuiteDeLaDemande::Ignorer => {}
            SuiteDeLaDemande::Montrer(s) => {
                let Some(m) = montrer else { return };
                // Une autre surface montrée, ou en train de se fermer : cachée tout de suite.
                self.cacher_tout_de_suite(ctx);
                if self.sortie_voulue.is_some() {
                    // Ce que la fermeture avait choisi demande une autre fenêtre.
                    self.sortir(ctx);
                    return;
                }
                let liens = &self.liens;
                liens.lire_l_ouverture(s, m.clic);
                liens.mettre(Ouvert::Surface(s));
                self.a_eu_le_focus = false;
                self.focus_redemande = false;
                self.mise_en_place_debloquee = false;
                // Refait par le fil des fenêtres si la fenêtre est perdue avant de se montrer.
                liens.poser_en_cours(Some(d.clone()));
                self.sortie.borrow_mut().en_cours = Some(d);
                self.etape = Etape::MiseEnPlace { m, images: 0 };
                // Visible, mais encore invisible (opacité 0) : elle reçoit de quoi se
                // dessiner tout de suite.
                if let (Some(h), true) = (self.hwnd, self.transparente) {
                    systeme::transparente(h, 0);
                }
                self.vue = 0;
                if let Some(h) = self.hwnd {
                    // Plus marquée réduite : montrée, elle le serait en icône.
                    systeme::demarquer_reduite(h);
                }
                match (discret(), self.hwnd) {
                    (true, Some(h)) => systeme::montrer_sans_activer(h),
                    _ => ctx.send_viewport_cmd(ViewportCommand::Visible(true)),
                }
                ctx.request_repaint();
            }
            SuiteDeLaDemande::Parametres => {
                // Le volet ou le petit menu montré se ferme ; les Paramètres s'ouvrent à côté,
                // dans la même boucle.
                if let Etape::Montree { .. } = self.etape {
                    self.commencer_fermeture(ctx, None);
                } else if let Etape::MiseEnPlace { .. } = self.etape {
                    self.cacher_tout_de_suite(ctx);
                }
                let page = match d {
                    Demande::Parametres(p) => p,
                    Demande::Volet { .. } | Demande::Menu { .. } | Demande::Quitter => None,
                };
                ouvrir_parametres(&self.liens, &self.logiciel, page);
            }
            SuiteDeLaDemande::Sortir => {
                self.sortie_voulue = Some(d);
                if let Etape::Montree { .. } = self.etape {
                    self.commencer_fermeture(ctx, None);
                } else if !matches!(self.etape, Etape::Fermeture { .. }) {
                    self.cacher_tout_de_suite(ctx);
                    self.sortir(ctx);
                }
            }
        }
    }

    /// Une demande pour la surface déjà montrée ([`SuiteDeLaDemande::Ignorer`]) : jamais ignorée en
    /// silence (C-130). Encore en mise en place, elle est relancée : la fenêtre est montrée de
    /// nouveau et une image demandée (une ouverture restée en route, faute d'image, repart au
    /// clic suivant au lieu de l'attendre pour toujours). Dite montrée mais cachée ou réduite pour Windows,
    /// elle est rouverte (rend [`SuiteDeLaDemande::Montrer`]). Montrée et visible, la demande est en double.
    /// Chaque cas est noté au journal.
    fn deja_montree(&mut self, ctx: &egui::Context) -> SuiteDeLaDemande {
        let (m, mise_en_place) = match &self.etape {
            Etape::MiseEnPlace { m, .. } => (*m, true),
            Etape::Montree { m, .. } => (*m, false),
            Etape::Preparation(_) | Etape::Cachee | Etape::Fermeture { .. } => {
                return SuiteDeLaDemande::Ignorer;
            }
        };
        // Réduite, elle ne ferait aucune image : comme cachée.
        let visible = self
            .hwnd
            .is_some_and(|h| systeme::visible_et_style(h).0 && !systeme::vue_reduite(h));
        let que_faire = deja_montree(mise_en_place, visible);
        let phrase = phrase_deja_montree(m.surface, que_faire, m.recue.elapsed());
        noter(&self.logiciel, phrase);
        match que_faire {
            DejaMontree::Rien => SuiteDeLaDemande::Ignorer,
            DejaMontree::Relancer => {
                if let Some(h) = self.hwnd {
                    systeme::demarquer_reduite(h);
                    if discret() {
                        systeme::montrer_sans_activer(h);
                    } else {
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    }
                }
                ctx.request_repaint();
                SuiteDeLaDemande::Ignorer
            }
            DejaMontree::Rouvrir => {
                // Cachée sans fondu ; la demande l'ouvre de nouveau, en entier.
                self.cacher_tout_de_suite(ctx);
                SuiteDeLaDemande::Montrer(m.surface)
            }
        }
    }
}

#[cfg(test)]
mod essais;
