//! La fenêtre du volet dans eframe : une image (lire les demandes, dessiner la surface,
//! avancer l'étape), le voile, les autres fenêtres dessinées avec elle.

use std::sync::atomic::Ordering;

use eframe::egui::{self, ViewportCommand};

use super::fenetre::Volet;
use super::memoire::{mesure_due, mesurer_egui};
use super::{
    Etape, IMAGES_DESSINEES, ImageVue, OBSERVATEUR, REVEILS_DE_LA_LOGIQUE, discret, fleches_en_tab,
    gestes_permis, voilee,
};
use crate::bords::fenetres::surveillance::FIL_DES_FENETRES;
use crate::bords::ignorer::ignorer;
use crate::bords::verrou::verrou;
use crate::dessin::couleur::couleur;
use crate::surface;
use crate::systeme::{self, hwnd_de};

/// Le début d'une image complète : comptée, la mémoire d'egui mesurée de temps en temps, et le
/// fil surveillé.
fn commencer_l_image(ctx: &egui::Context) {
    let image = IMAGES_DESSINEES.fetch_add(1, Ordering::AcqRel);
    if mesure_due(image) {
        mesurer_egui(ctx, image.saturating_add(1));
    }
    // Une image complète suit la logique (qui a pu dire le fil au repos) : le dessin,
    // OpenGL et l'échange des tampons restent surveillés.
    crate::sonde::battement();
    crate::sonde::etape("volet : dessin de l'image");
}

impl eframe::App for Volet<'_> {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        fleches_en_tab(&mut raw_input.events);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        couleur(self.apparence.palette.fond_menu).to_normalized_gamma_f32()
    }

    /// Appelé avant chaque image, et seul quand la fenêtre est vue réduite (cachée au repos,
    /// [`Volet::sans_dessin_au_repos`], ou restée réduite en pleine ouverture) : lit les demandes,
    /// puis surveille la mise en place ([`Volet::surveiller_la_mise_en_place`], C-146).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        REVEILS_DE_LA_LOGIQUE.fetch_add(1, Ordering::AcqRel);
        crate::sonde::battement();
        crate::sonde::etape("volet : début de l'image");
        self.marquee_au_reveil = self.hwnd.map(systeme::vue_reduite);
        if self.liens.quitter.load(Ordering::Acquire) {
            self.cacher_tout_de_suite(ctx);
            self.sortie_voulue = None;
            self.sortir(ctx);
            return;
        }
        if let Etape::Preparation(_) = self.etape {
            // Une fenêtre cachée n'est dessinée que sur demande ; les demandes attendent la
            // fin de la préparation. Pendant un réveil de Windows, la préparation attend.
            match crate::bords::reprise::attente_avant_dessin() {
                Some(d) => ctx.request_repaint_after(d),
                None => {
                    ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
                    ctx.request_repaint();
                }
            }
            return;
        }
        self.lire(ctx);
        self.surveiller_la_mise_en_place(ctx);
        if let Some(dans) = self.liens.autres.prochaine_image() {
            // Une autre fenêtre à ouvrir, à amener devant ou à fermer : il faut une image
            // complète, même la fenêtre principale cachée (sans fenêtre visible, egui n'en
            // ferait aucune). Une création ratée attend son nouvel essai. Pendant un réveil
            // de Windows (`crate::reprise`), aucune image complète : OpenGL et SwapBuffers
            // ont bloqué ce fil plus d'une minute au sortir d'une veille.
            let dans = match crate::bords::reprise::attente_avant_dessin() {
                Some(r) => dans.max(r),
                None => dans,
            };
            if dans.is_zero() {
                ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
                ctx.request_repaint();
                // Cette image est attendue (elle bat elle-même) : perdue, la sonde la redemande.
                crate::bords::sonde::attendre_le_fil(FIL_DES_FENETRES);
            } else {
                // Une création différée est reprise par un réveil par message, jamais par
                // une repeinture hors du contexte de winit (la fenêtre ne pourrait pas être
                // créée) : voir `AutresFenetres::reveiller_dans`.
                self.liens.autres.reveiller_dans(dans);
            }
        }
        if self.sans_dessin_au_repos() {
            // Plus rien à faire jusqu'au prochain réveil (eframe ne fait aucune image d'une
            // fenêtre marquée réduite ; s'il en fait une quand même, `ui` rebat) : la sonde ne
            // dit pas ce fil bloqué et ne le réveille plus.
            crate::sonde::au_repos();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        commencer_l_image(ui.ctx());
        let ctx = ui.ctx().clone();
        if self.hwnd.is_none() {
            self.hwnd = hwnd_de(frame);
            if let Some(h) = self.hwnd {
                // Le thème de Windows n'est lu que par la bibliothèque (C-127).
                crate::bords::systeme::theme_winit::sans_theme_de_winit(h);
            }
        }
        if ui.input(|i| i.viewport().close_requested()) && !self.fin_voulue {
            // Alt+F4 sur le volet ou le petit menu : il se ferme, la boucle (et les autres
            // fenêtres) restent.
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if let Etape::Montree { .. } = self.etape {
                self.commencer_fermeture(&ctx, None);
            }
        }
        if self.apparence.suivre(&ctx)
            && let Some(h) = self.hwnd
        {
            systeme::habiller(h, self.apparence.palette.sombre);
        }
        self.diagnostiquer_le_repos();
        let surface = self.dessinee();
        let observee = match &self.etape {
            Etape::MiseEnPlace { m, .. } => Some((m.clic, true)),
            Etape::Montree { m, finie: false, .. } => Some((m.clic, false)),
            Etape::Preparation(_)
            | Etape::Cachee
            | Etape::Montree { finie: true, .. }
            | Etape::Fermeture { .. } => None,
        };
        let p = self.apparence.palette.clone();
        let logiciel = self.logiciel.clone();
        self.montrer_l_alerte_voulue(&ctx);
        self.borner(&ctx);
        let permis = gestes_permis(&self.etape);
        let (action, taille) = surface::dessiner_gardee(ui, &p, surface, &*logiciel, self.borne, permis);
        *self.tailles.de_mut(surface) = taille;
        match self.etape.clone() {
            Etape::Preparation(n) => self.preparer(&ctx, n),
            Etape::Cachee => {
                // Montrée sans demande (le fil principal l'a réveillée pour rien) : cachée.
                if let Some(h) = self.hwnd {
                    systeme::cacher(h);
                }
                ignorer(
                    self.sans_dessin_au_repos(),
                    "cachée : au repos ou non, rien de plus à faire",
                );
            }
            Etape::MiseEnPlace { m, images } => self.mettre_en_place(&ctx, m, images),
            Etape::Montree { .. } => self.montree_image(ui, action),
            Etape::Fermeture { .. } => self.fermer_pas_a_pas(&ctx),
        }
        // Voilée tant qu'elle n'est pas ouverte pour de bon : eframe montre d'office une
        // fenêtre à sa première image, même préparée cachée. Fait avant la fin de l'image,
        // donc avant que la demande de la montrer soit appliquée.
        crate::sonde::etape("volet : voile et fenêtre (appels à Windows)");
        if let Some((clic, mise_en_place)) = observee
            && discret()
            && let Some(f) = verrou(&OBSERVATEUR).as_mut()
        {
            let finie = matches!(self.etape, Etape::Montree { finie: true, .. });
            f(ImageVue {
                surface,
                depuis_clic: clic.elapsed(),
                mise_en_place: mise_en_place && !matches!(self.etape, Etape::Montree { .. }),
                opacite: self.vue,
                finie,
            });
        }
        let voile = voilee(&self.etape) || discret();
        if let Some(h) = self.hwnd
            && self.voilee != Some(voile)
            && systeme::voiler(h, voile)
        {
            self.voilee = Some(voile);
        }
        // Les Paramètres et les autres fenêtres, à chaque image de la fenêtre principale
        // (une fenêtre qui n'y est pas dessinée est détruite par egui).
        crate::sonde::etape("autres fenêtres : création, dessin, destruction");
        self.liens.autres.montrer(&ctx, &p);
        // La suite est à eframe : dessin OpenGL et échange des tampons (SwapBuffers).
        crate::sonde::etape("volet : après le dessin, OpenGL et SwapBuffers");
    }
}
