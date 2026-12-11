//! Une autre fenêtre ouverte ([`Fenetre`]) : son image, sa fenêtre de Windows, sa place.

use std::sync::Mutex;

use egui::{ViewportClass, ViewportCommand};

use super::delais::{attente_avant_creation, depuis_le_changement};
use super::ouverture::{Cadre, Contenu, Ouverture};
use crate::bords::verrou::verrou;
use crate::place::Place;
use crate::theme::Palette;

/// Une fenêtre ouverte.
pub(super) struct Fenetre {
    pub(super) ouverture: Ouverture,
    pub(super) contenu: Box<dyn Contenu>,
    /// Le titre en cours (la fenêtre de Windows est retrouvée par lui).
    pub(super) titre: String,
    pub(super) images: u32,
    pub(super) montree: bool,
    pub(super) hwnd: Option<isize>,
    /// Le thème avec lequel la barre de titre a été habillée.
    pub(super) sombre: Option<bool>,
    /// Voilée (`systeme::voiler`) tant qu'elle n'est pas montrée.
    pub(super) voilee: Option<bool>,
    pub(super) devant: bool,
    pub(super) fermer: bool,
    /// Le contenu a déjà été consulté sur cette fermeture (`Contenu::peut_fermer`).
    pub(super) consulte: bool,
    /// Les créations ratées de suite (eframe n'a pas pu créer la fenêtre de Windows ou son
    /// contexte OpenGL) : voir [`CREATIONS_MAX`].
    pub(super) ratees: u32,
    /// Pas de nouvel essai de création avant cet instant (après une création ratée).
    pub(super) pas_avant: Option<std::time::Instant>,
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
static GARDER_CACHEES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Pour les essais seulement : `true`, les autres fenêtres (les Paramètres…) sont créées et
/// dessinées en entier (egui, OpenGL), mais **jamais montrées** : rien n'apparaît à l'écran et
/// le clavier reste à l'application en cours. `false` revient au fonctionnement normal.
pub fn garder_cachees(oui: bool) {
    GARDER_CACHEES.store(oui, std::sync::atomic::Ordering::Release);
}

/// Les images dessinées cachées avant de montrer la fenêtre : la première pour la mettre en
/// page, la deuxième pour la dessiner à sa place et à sa taille.
pub const IMAGES_CACHEES: u32 = 2;

/// Les fenêtres de Windows déjà attribuées à une fenêtre du logiciel (deux fenêtres du même titre
/// ne se confondent pas).
// ÉTAT GLOBAL : les fenêtres de Windows sont à tout le processus ; deux boucles (recréation
// après panique) ne doivent pas se prendre la même.
pub(super) static PRISES: Mutex<Vec<isize>> = Mutex::new(Vec::new());

impl Fenetre {
    /// Combien de temps la création attend encore avant son nouvel essai (`None` : elle peut
    /// être tentée). Seule une fenêtre jamais dessinée attend : une fenêtre déjà créée est
    /// dessinée à chaque image, egui détruirait celle qui ne l'est pas.
    pub(super) fn attente(
        &self,
        maintenant: std::time::Instant,
        destruction: Option<std::time::Duration>,
    ) -> Option<std::time::Duration> {
        if self.images > 0 || self.montree {
            return None;
        }
        let essai = self.pas_avant.and_then(|t| t.checked_duration_since(maintenant));
        attente_avant_creation(depuis_le_changement(), essai, destruction)
    }

    pub(super) fn image(&mut self, ui: &mut egui::Ui, classe: ViewportClass, palette: &Palette) -> Apres {
        let ctx = ui.ctx().clone();
        if self.fermer {
            return Apres::Fermer;
        }
        if ui.input(|i| i.viewport().close_requested()) {
            // La croix, Alt+F4, la barre des tâches : le contenu enregistre, ou refuse.
            if self.contenu.peut_fermer(false) {
                self.consulte = true;
                return Apres::Fermer;
            }
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        self.images = self.images.saturating_add(1);
        let reelle = !matches!(classe, ViewportClass::EmbeddedWindow);
        #[cfg(windows)]
        if reelle {
            self.windows(palette);
        }
        if !self.montree {
            if reelle
                && (self.images < IMAGES_CACHEES
                    || !self.contenu.prete()
                    || GARDER_CACHEES.load(std::sync::atomic::Ordering::Acquire))
            {
                ctx.request_repaint();
            } else {
                self.montree = true;
                #[cfg(windows)]
                self.voiler(false);
                #[cfg(windows)]
                let sans_focus = !self.ouverture.focus && self.hwnd.is_some();
                #[cfg(not(windows))]
                let sans_focus = false;
                if sans_focus {
                    // Jamais le premier plan : `Visible(true)` activerait la fenêtre.
                    #[cfg(windows)]
                    if let Some(h) = self.hwnd {
                        crate::systeme::montrer_sans_activer(h);
                    }
                } else {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    if self.ouverture.focus {
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                }
            }
        }
        if std::mem::take(&mut self.devant) {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            #[cfg(windows)]
            if let Some(h) = self.hwnd {
                crate::systeme::premier_plan(h);
            }
        }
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

    /// Sous Windows : la fenêtre retrouvée par son titre, habillée (coins, barre de titre
    /// sombre), posée à sa place ou centrée, avant d'être montrée.
    #[cfg(windows)]
    fn windows(&mut self, palette: &Palette) {
        use crate::systeme;
        if self.hwnd.is_none() {
            let mut prises = verrou(&PRISES);
            self.hwnd = systeme::fenetre_du_fil(&self.titre, &prises);
            if let Some(h) = self.hwnd {
                prises.push(h);
                // Glissée vers un écran d'une autre échelle : elle suit la souris
                // (`crate::echelle`).
                crate::echelle::suivre_windows(h);
            }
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
            // Posée à chaque image cachée : si Windows change son échelle en l'amenant sur un
            // autre écran, la fois suivante lui rend sa taille.
            match self.ouverture.place {
                Some(p) => systeme::poser(h, p),
                None if self.ouverture.centree => {
                    if let Some(t) = systeme::taille_fenetre(h)
                        && let Some(p) = systeme::centree(t)
                    {
                        systeme::deplacer(h, p[0], p[1], false);
                    }
                }
                None => {}
            }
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
