//! Ce que la fenêtre du volet fait des demandes reçues (un clic sur l'icône, les Paramètres, la
//! fin du logiciel) : les lire, montrer la surface voulue, ouvrir les Paramètres ou se fermer.

use std::sync::atomic::Ordering;

use eframe::egui::{self, ViewportCommand};

use super::fenetre::Volet;
use super::{Etape, Montrer, discret, ouvrir_parametres};
use crate::fenetres::{Demande, Ouvert, Suite, suite};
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

    /// Lit les demandes arrivées, sans attendre.
    pub(super) fn lire(&mut self, ctx: &egui::Context) {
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
        match suite(&d, self.montree()) {
            Suite::Ignorer => {}
            Suite::Montrer(s) => {
                let Some(m) = Montrer::de(&d) else { return };
                // Une autre surface montrée, ou en train de se fermer : cachée tout de suite.
                self.cacher_tout_de_suite(ctx);
                if self.sortie_voulue.is_some() {
                    // Ce que la fermeture avait choisi demande une autre fenêtre.
                    self.sortir(ctx);
                    return;
                }
                let liens = &self.liens;
                liens.fermer.store(false, Ordering::Release);
                liens.mettre(Ouvert::Surface(s));
                self.a_eu_le_focus = false;
                self.focus_redemande = false;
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
            Suite::Parametres => {
                // Le volet ou le petit menu montré se ferme ; les Paramètres s'ouvrent à côté,
                // dans la même boucle.
                if let Etape::Montree { .. } = self.etape {
                    self.commencer_fermeture(ctx, None);
                } else if let Etape::MiseEnPlace { .. } = self.etape {
                    self.cacher_tout_de_suite(ctx);
                }
                let page = match d {
                    Demande::Parametres(p) => p,
                    _ => None,
                };
                ouvrir_parametres(&self.liens, &self.logiciel, page);
            }
            Suite::Sortir => {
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
}

#[cfg(test)]
mod essais;
