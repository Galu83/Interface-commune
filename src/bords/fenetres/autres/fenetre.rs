//! Une autre fenêtre ouverte ([`Fenetre`]) : son image, sa fenêtre de Windows, sa place.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use egui::{ViewportClass, ViewportCommand};

use super::garage::Gardee;
use super::ouverture::{Cadre, Contenu, Ouverture};
use super::registre::Marques;
#[cfg(windows)]
use crate::bords::verrou::verrou;
use crate::place::Place;
use crate::theme::Palette;

/// Une fenêtre ouverte : ce que le fil des fenêtres est seul à toucher.
pub(super) struct Fenetre {
    pub(super) ouverture: Ouverture,
    pub(super) contenu: Box<dyn Contenu>,
    /// Le titre en cours (la fenêtre de Windows est retrouvée par lui).
    pub(super) titre: String,
    pub(super) images: u32,
    pub(super) montree: bool,
    pub(super) hwnd: Option<isize>,
    /// Le thème avec lequel la barre de titre a été habillée.
    sombre: Option<bool>,
    /// Voilée (`systeme::voiler`) tant qu'elle n'est pas montrée.
    voilee: Option<bool>,
    /// Le contenu a déjà été consulté sur cette fermeture (`Contenu::peut_fermer`).
    pub(super) consulte: bool,
    /// Les créations ratées de suite (eframe n'a pas pu créer la fenêtre de Windows ou son
    /// contexte OpenGL) : voir [`CREATIONS_MAX`](ic_coeur::gestes::attentes::CREATIONS_MAX).
    pub(super) ratees: u32,
    /// La fenêtre de Windows est une fenêtre gardée, reprise (C-131) : elle existe déjà, rien
    /// n'est créé, et elle doit être dessinée à chaque image (egui la détruirait sinon).
    pub(super) reprise: bool,
}

/// Ce que la fenêtre devient après une image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Apres {
    Garder,
    Fermer,
}

/// Mode d'essai : les fenêtres sont créées et dessinées comme d'habitude, mais jamais montrées
/// ni mises au premier plan ([`garder_cachees`]).
// ÉTAT GLOBAL : posé par `garder_cachees()`, fonction publique des essais sans poignée vers
// la boucle que la bibliothèque crée elle-même.
static GARDER_CACHEES: AtomicBool = AtomicBool::new(false);

/// Pour les essais seulement : `true`, les autres fenêtres (les Paramètres…) sont créées et
/// dessinées en entier (egui, OpenGL), mais **jamais montrées** : rien n'apparaît à l'écran et
/// le clavier reste à l'application en cours. `false` revient au fonctionnement normal.
pub fn garder_cachees(oui: bool) {
    GARDER_CACHEES.store(oui, Ordering::Release);
}

/// Les images dessinées cachées avant de montrer la fenêtre : la première pour la mettre en
/// page, la deuxième pour la dessiner à sa place et à sa taille.
pub const IMAGES_CACHEES: u32 = 2;

/// Les fenêtres de Windows déjà attribuées à une fenêtre du logiciel (deux fenêtres du même titre
/// ne se confondent pas).
// ÉTAT GLOBAL : les fenêtres de Windows sont à tout le processus ; deux boucles (recréation
// après panique) ne doivent pas se prendre la même.
pub(super) static PRISES: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// Le coin d'une fenêtre de `taille` (pixels) centrée sur l'écran de la souris, ou, loin de
/// `point`, sur l'écran de ce point sans le couvrir (C-124).
#[cfg(windows)]
fn coin_centre(taille: [i32; 2], point: Option<[i32; 2]>) -> Option<[i32; 2]> {
    match point {
        None => crate::systeme::centree(taille),
        Some([x, y]) => {
            let (_, travail) = crate::systeme::ecran_autour(x, y)?;
            Some(crate::place::loin_de(taille, travail, [x, y]))
        }
    }
}

impl Fenetre {
    pub(super) fn new(ouverture: Ouverture, contenu: Box<dyn Contenu>) -> Fenetre {
        Fenetre {
            titre: ouverture.titre.clone(),
            ouverture,
            contenu,
            images: 0,
            montree: false,
            hwnd: None,
            sombre: None,
            voilee: None,
            consulte: false,
            ratees: 0,
            reprise: false,
        }
    }

    /// Reprend une fenêtre de Windows gardée (C-131), voilée, avec le titre qu'elle porte.
    pub(super) fn reprendre(&mut self, gardee: Gardee) {
        self.hwnd = Some(gardee.hwnd);
        self.titre = gardee.titre;
        self.voilee = Some(true);
        self.reprise = true;
    }

    /// Une image de la fenêtre.
    pub(super) fn image(
        &mut self,
        ui: &mut egui::Ui,
        classe: ViewportClass,
        palette: &Palette,
        marques: &Marques,
    ) -> Apres {
        let ctx = ui.ctx().clone();
        if ui.input(|i| i.viewport().close_requested()) {
            // La croix, Alt+F4, la barre des tâches : le contenu enregistre, ou refuse.
            if self.contenu.peut_fermer(false) {
                self.consulte = true;
                return Apres::Fermer;
            }
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        self.images = self.images.saturating_add(1);
        marques.dessinee();
        if self.reprise && self.images == 1 {
            self.remettre_a_neuf(&ctx);
        }
        let reelle = !matches!(classe, ViewportClass::EmbeddedWindow);
        #[cfg(windows)]
        if reelle {
            self.windows(palette);
        }
        let deja_montree = self.montree;
        if !self.montree {
            if reelle && self.encore_cachee() {
                ctx.request_repaint();
            } else {
                self.montrer(&ctx);
                marques.montree.store(true, Ordering::Release);
            }
        }
        let devant = marques.devant.swap(false, Ordering::AcqRel);
        let reduite = ui.input(|i| i.viewport().minimized) == Some(true);
        marques.presence(deja_montree && !devant && !reduite);
        if self.montree && (!deja_montree || devant) {
            // L'image d'après constate qu'elle est à l'écran (C-141).
            ctx.request_repaint();
        }
        if devant {
            self.passer_devant(&ctx);
        }
        self.dessiner(ui, palette)
    }

    /// La première image d'une fenêtre gardée reprise (C-131).
    fn remettre_a_neuf(&mut self, ctx: &egui::Context) {
        // Gardée, elle était marquée réduite : la marque est retirée avant tout (montrée
        // marquée, elle le serait en icône).
        #[cfg(windows)]
        if let Some(h) = self.hwnd {
            crate::systeme::demarquer_reduite(h);
        }
        // Une fenêtre gardée porte encore le titre et la taille de sa dernière ouverture
        // (agrandie à la main, retitrée par son contenu) : elle reprend ceux demandés (une
        // place donnée la repose, taille comprise).
        if self.titre != self.ouverture.titre {
            self.titre = self.ouverture.titre.clone();
            ctx.send_viewport_cmd(ViewportCommand::Title(self.titre.clone()));
        }
        if self.ouverture.place.is_none() {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.ouverture.taille.into()));
        }
    }

    /// Doit-elle rester cachée à cette image ?
    fn encore_cachee(&self) -> bool {
        self.images < IMAGES_CACHEES || !self.contenu.prete() || GARDER_CACHEES.load(Ordering::Acquire)
    }

    /// Se montre, avec le focus ou sans.
    fn montrer(&mut self, ctx: &egui::Context) {
        self.montree = true;
        #[cfg(windows)]
        self.voiler(false);
        #[cfg(windows)]
        if !self.ouverture.focus
            && let Some(h) = self.hwnd
        {
            // Jamais le premier plan : `Visible(true)` activerait la fenêtre.
            crate::systeme::montrer_sans_activer(h);
            return;
        }
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        if self.ouverture.focus {
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    /// Passe devant les autres, et sort de la barre des tâches si elle y est réduite.
    fn passer_devant(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        #[cfg(windows)]
        if let Some(h) = self.hwnd {
            crate::systeme::premier_plan(h);
        }
    }

    /// Dessine le contenu ; il peut changer le titre, et demander la fermeture.
    fn dessiner(&mut self, ui: &mut egui::Ui, palette: &Palette) -> Apres {
        let ctx = ui.ctx().clone();
        let mut cadre = Cadre {
            palette,
            hwnd: self.hwnd,
            image: self.images,
            montree: self.montree,
            fermer: false,
            titre: None,
        };
        self.contenu.dessiner(ui, &mut cadre);
        if let Some(t) = cadre.titre
            && t != self.titre
        {
            ctx.send_viewport_cmd(ViewportCommand::Title(t.clone()));
            self.titre = t;
        }
        if cadre.fermer {
            Apres::Fermer
        } else {
            Apres::Garder
        }
    }

    /// Sa fenêtre de Windows est morte avec sa boucle (C-135) : oubliée (et rendue), elle sera
    /// créée et montrée de nouveau, sous le titre en cours.
    pub(super) fn oublier_windows(&mut self) -> Option<isize> {
        if self.images > 0 {
            self.ouverture.titre = self.titre.clone();
        } else {
            self.titre = self.ouverture.titre.clone();
        }
        self.images = 0;
        self.montree = false;
        self.sombre = None;
        self.voilee = None;
        self.ratees = 0;
        self.reprise = false;
        self.hwnd.take()
    }

    /// Sous Windows : la fenêtre retrouvée par son titre, habillée (coins, barre de titre
    /// sombre), posée à sa place ou centrée, avant d'être montrée.
    #[cfg(windows)]
    fn windows(&mut self, palette: &Palette) {
        use crate::systeme;
        if self.hwnd.is_none() {
            self.hwnd = self.trouver_windows();
        }
        let Some(h) = self.hwnd else { return };
        // winit réécrit les styles de la fenêtre à chaque changement de ses réglages (visibilité,
        // boutons…) : ceux qu'il ne connaît pas sont donc reposés à chaque image (sans effet si
        // déjà faits), avant de la montrer.
        if !self.ouverture.focus {
            systeme::sans_focus(h, !self.ouverture.barre_des_taches);
        }
        if !self.ouverture.cadre {
            systeme::sans_cadre(h);
        }
        if !self.montree {
            // Préparée cachée : voilée dès qu'elle existe (eframe la montrerait d'office).
            self.voiler(true);
        }
        if self.sombre != Some(palette.sombre) {
            self.sombre = Some(palette.sombre);
            systeme::habiller(h, palette.sombre);
        }
        if !self.montree {
            self.mettre_en_place(h);
        }
    }

    /// La fenêtre de Windows qui porte ce titre, sur ce fil, pas encore prise.
    #[cfg(windows)]
    fn trouver_windows(&self) -> Option<isize> {
        let mut prises = verrou(&PRISES);
        let h = crate::systeme::fenetre_du_fil(&self.titre, &prises)?;
        prises.push(h);
        drop(prises);
        // Glissée vers un écran d'une autre échelle : elle suit la souris (`crate::echelle`).
        crate::echelle::suivre_windows(h);
        Some(h)
    }

    /// Posée à sa place ou centrée, à chaque image cachée : si Windows change son échelle en
    /// l'amenant sur un autre écran, la fois suivante lui rend sa taille.
    #[cfg(windows)]
    fn mettre_en_place(&self, h: isize) {
        use crate::systeme;
        match self.ouverture.place {
            Some(p) => systeme::poser(h, p),
            None if self.ouverture.centree => {
                if let Some(t) = systeme::taille_fenetre(h)
                    && let Some(p) = coin_centre(t, self.ouverture.loin_de)
                {
                    systeme::deplacer(h, p[0], p[1], false);
                }
            }
            None => {}
        }
    }

    /// Voile la fenêtre ou lève le voile (une seule fois par changement).
    #[cfg(windows)]
    fn voiler(&mut self, voile: bool) {
        if let Some(h) = self.hwnd
            && self.voilee != Some(voile)
            && crate::systeme::voiler(h, voile)
        {
            self.voilee = Some(voile);
        }
    }

    /// La place de la fenêtre (pixels), pour la retenir.
    pub(super) fn place(&self) -> Option<Place> {
        #[cfg(windows)]
        {
            let r = crate::systeme::rect_fenetre(self.hwnd?)?;
            crate::place::place_valable([r[0], r[1], r[2] - r[0], r[3] - r[1]])
        }
        #[cfg(not(windows))]
        {
            None
        }
    }
}
