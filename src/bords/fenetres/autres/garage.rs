//! Les fenêtres fermées gardées cachées (C-131) : leur fenêtre de Windows est cachée au lieu
//! d'être détruite, montrée vide à egui à chaque image pour qu'il ne la détruise pas, puis reprise
//! par l'ouverture suivante de la même clé et de la même forme. Laquelle garder, reprendre ou
//! détruire se décide dans le cœur ([`ic_coeur::gestes::garage`]).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering;
use std::time::Instant;

use egui::{ViewportBuilder, ViewportCommand, ViewportId};
use ic_coeur::gestes::garage::{AuDepart, SortieDuGarage};

use super::fenetre::{Fenetre, PRISES};
use super::ouverture::Ouverture;
use super::registre::Partagee;
use super::{AutresFenetres, id_de};
use crate::bords::ignorer::ignorer;
use crate::bords::verrou::verrou;

/// Une fenêtre de Windows gardée cachée.
pub(super) struct Gardee {
    pub(super) hwnd: isize,
    /// L'ouverture qui l'a façonnée (sa forme, et ce qu'egui reçoit pour la garder).
    pub(super) ouverture: Ouverture,
    /// Le titre qu'elle porte (le dernier demandé par son contenu).
    pub(super) titre: String,
}

/// Une fenêtre gardée, relevée au début d'une image pour y être montrée à egui.
pub(super) struct AMontrer {
    pub(super) cle: String,
    constructeur: ViewportBuilder,
    hwnd: isize,
}

/// Montre à egui la fenêtre de cette clé, vide ; `false` si eframe n'a pas pu la dessiner (la
/// panique d'egui est rattrapée).
///
/// `hwnd` : sa fenêtre de Windows, cachée, est marquée réduite (`systeme::marquer_reduite`), comme
/// le volet au repos. Sans la marque, egui ne sait pas qu'elle est cachée (winit ne le dit pas) :
/// eframe la croirait visible et dessinerait la fenêtre principale à chaque réveil, même au repos
/// (C-125). winit retire la marque quand il change un réglage de la fenêtre : elle est reposée à
/// chaque image, et tant qu'eframe ne l'a pas encore vue, une image de plus de la fenêtre
/// principale est demandée (juste après la fermeture, pas plus tard au repos).
fn montrer_vide(ctx: &egui::Context, cle: &str, constructeur: ViewportBuilder, hwnd: Option<isize>) -> bool {
    let dessinee = std::cell::Cell::new(false);
    let r = catch_unwind(AssertUnwindSafe(|| {
        ctx.show_viewport_immediate(id_de(cle), constructeur, |ui, _| {
            dessinee.set(true);
            if hwnd.is_some_and(marquer) && ui.input(|i| i.viewport().minimized) != Some(true) {
                ui.ctx().request_repaint_of(ViewportId::ROOT);
            }
        });
    }));
    if r.is_err() {
        ignorer(
            crate::sonde::lieu_de_la_derniere_panique(),
            "son lieu ne doit pas être pris, plus tard, pour celui d'une autre panique",
        );
    }
    r.is_ok() && dessinee.get()
}

#[cfg(windows)]
fn marquer(h: isize) -> bool {
    crate::systeme::marquer_reduite(h)
}

#[cfg(not(windows))]
fn marquer(_: isize) -> bool {
    false
}

/// La fenêtre de Windows `h` au moment où elle se ferme.
#[cfg(windows)]
fn au_depart(h: isize) -> AuDepart {
    use windows::Win32::UI::WindowsAndMessaging::{WS_MAXIMIZE, WS_MINIMIZE};
    let (_, style) = crate::systeme::visible_et_style(h);
    let style = style as u32;
    AuDepart {
        existe: crate::systeme::fenetre_existe(h),
        reduite: style & WS_MINIMIZE.0 != 0,
        agrandie: style & WS_MAXIMIZE.0 != 0,
    }
}

#[cfg(not(windows))]
fn au_depart(_: isize) -> AuDepart {
    AuDepart {
        existe: false,
        reduite: false,
        agrandie: false,
    }
}

impl AutresFenetres {
    /// Le nombre de fenêtres fermées gardées cachées (C-131). Pour les essais et le diagnostic.
    pub fn gardees(&self) -> usize {
        verrou(&self.garage).nombre()
    }

    /// Les fenêtres gardées, à montrer à egui dans cette image.
    pub(super) fn relever_le_garage(&self) -> Vec<AMontrer> {
        verrou(&self.garage)
            .toutes()
            .map(|(cle, g)| AMontrer {
                cle: cle.into(),
                constructeur: g.ouverture.constructeur(),
                hwnd: g.hwnd,
            })
            .collect()
    }

    /// Montre à egui, vide et cachée, chaque fenêtre gardée relevée au début de l'image, pour
    /// qu'il ne la détruise pas. Une fenêtre sortie du garage entre-temps est encore montrée si
    /// elle est reprise par une fenêtre pas encore dessinée (une ouverture venue d'un autre fil
    /// pendant l'image) ; détruite ou remplacée, elle ne l'est plus. Une fenêtre qu'eframe n'a
    /// pas pu dessiner est lâchée.
    pub(super) fn garder(&self, ctx: &egui::Context, garees: impl Iterator<Item = AMontrer>) {
        for g in garees {
            let au_garage = verrou(&self.garage).contient(&g.cle);
            if !au_garage && !self.a_reprendre(&g.cle) {
                continue;
            }
            // Reprise : la fenêtre qui la reprend retire la marque à sa première image.
            let marque = au_garage.then_some(g.hwnd);
            if !montrer_vide(ctx, &g.cle, g.constructeur, marque) && au_garage {
                let lachee = verrou(&self.garage).oter(&g.cle);
                if let Some(l) = lachee {
                    self.detruite(l.hwnd);
                }
            }
        }
    }

    /// La fenêtre ouverte sous cette clé reprend-elle une fenêtre gardée, sans l'avoir encore
    /// dessinée ?
    fn a_reprendre(&self, cle: &str) -> bool {
        verrou(&self.registre)
            .fenetres
            .get(cle)
            .is_some_and(|f| f.marques.a_reprendre.load(Ordering::Acquire))
    }

    /// Une fenêtre jamais dessinée, ouverte pendant que celle d'avant, de la même clé, se
    /// fermait : la fenêtre de Windows d'avant a pu être gardée (C-131) après cette ouverture. Les
    /// deux ont le même nom pour egui : reprise maintenant, ou détruite si elle est d'une autre
    /// forme.
    pub(super) fn raccorder(&self, cle: &str, f: &Partagee) {
        let sans_fenetre = |g: &mut Fenetre| (g.images == 0 && g.hwnd.is_none()).then(|| g.ouverture.clone());
        if let Some(ouverture) = f.avec(sans_fenetre).flatten()
            && let Some(gardee) = self.reprendre(cle, &ouverture)
        {
            f.avec(|g| g.reprendre(gardee));
            f.marques.reprise();
        }
    }

    /// La fenêtre gardée de cette clé, si elle a la même forme : sortie du garage. D'une autre
    /// forme, elle est détruite (la neuve attend sa disparition).
    pub(super) fn reprendre(&self, cle: &str, ouverture: &Ouverture) -> Option<Gardee> {
        let reprise = verrou(&self.garage).reprendre(cle, |g| g.ouverture.meme_forme(ouverture));
        match reprise {
            SortieDuGarage::Aucune => None,
            SortieDuGarage::Reprendre(g) => Some(g),
            SortieDuGarage::Detruire(g) => {
                self.detruite(g.hwnd);
                None
            }
        }
    }

    /// La fenêtre de Windows de `f`, qui se ferme, est gardée cachée, ou laissée à egui, qui la
    /// détruit. `vue` : elle a été montrée à egui dans cette image.
    pub(super) fn ranger(&self, ctx: &egui::Context, cle: &str, f: &Fenetre, vue: bool) {
        let Some(h) = f.hwnd else { return };
        // Fermée pendant sa toute première image : jamais peinte encore. Marquée réduite avant de
        // l'être, elle le resterait (Windows refuse ensuite de retirer la marque) : elle s'ouvrirait
        // en icône. `montrer_vide` la marque à l'image suivante.
        let jamais_peinte = vue && f.images <= 1 && !f.reprise;
        if !self.cacher(ctx, cle, h, &f.ouverture, vue, !jamais_peinte) {
            self.detruite(h);
            return;
        }
        let gardee = Gardee {
            hwnd: h,
            ouverture: f.ouverture.clone(),
            titre: f.titre.clone(),
        };
        let trop = verrou(&self.garage).garder(cle, gardee);
        for g in trop {
            self.detruite(g.hwnd);
        }
    }

    /// Cache la fenêtre de Windows `h` pour la garder. `false` si elle ne peut pas l'être (déjà
    /// détruite, réduite ou agrandie) : egui la détruit alors. `marquer` : elle peut être
    /// marquée réduite dès maintenant.
    fn cacher(
        &self,
        ctx: &egui::Context,
        cle: &str,
        h: isize,
        ouverture: &Ouverture,
        vue: bool,
        marquer: bool,
    ) -> bool {
        if !au_depart(h).gardable() {
            return false;
        }
        // Voilée puis cachée tout de suite pour Windows ; winit l'apprend par l'ordre (sinon il
        // la remontrerait au prochain changement de ses réglages).
        #[cfg(windows)]
        {
            crate::systeme::voiler(h, true);
            crate::systeme::cacher(h);
            if marquer {
                crate::systeme::marquer_reduite(h);
            }
        }
        #[cfg(not(windows))]
        let _ = marquer;
        ctx.send_viewport_cmd_to(id_de(cle), ViewportCommand::Visible(false));
        // Pas montrée à egui dans cette image (fermée sans être dessinée) : montrée maintenant,
        // sinon il la détruirait à la fin de l'image.
        vue || montrer_vide(ctx, cle, ouverture.constructeur(), Some(h))
    }

    /// La fenêtre de Windows `h` n'est plus montrée à egui : il la détruit à la fin de l'image,
    /// et les créations suivantes attendent sa disparition.
    pub(super) fn detruite(&self, h: isize) {
        verrou(&PRISES).retain(|x| *x != h);
        verrou(&self.destructions).retiree(h, Instant::now());
    }
}
