//! Le thème suivi en direct (règles : interface Windows 11, point 1) : le mode clair ou
//! sombre et l'accent de Windows (quelques valeurs du registre, rien de lent), appliqués à egui
//! dès qu'ils changent.
//!
//! **Quand le thème est relu.** Windows prévient ses fenêtres de premier niveau d'un
//! changement de réglage par un message diffusé (`WM_SETTINGCHANGE`, `WM_THEMECHANGED`,
//! `WM_SYSCOLORCHANGE`, `WM_DWMCOLORIZATIONCOLORCHANGED`). La fenêtre cachée de l'icône
//! (`Horloge`) et celle d'une `Zone` les reçoivent (ce ne sont pas des fenêtres « message-only »,
//! qui ne reçoivent aucune diffusion) et les passent à [`message_de_windows`] : le thème est
//! relu, et seulement s'il a changé, chaque [`Apparence`] suivie l'applique à sa prochaine image
//! et sa fenêtre est réveillée pour la faire. Rien n'est relu à heure fixe, rien ne réveille
//! les fenêtres au repos.
//!
//! **Sans fenêtre qui écoute** (un programme qui n'a ni `Horloge` ni `Zone`), [`Apparence::suivre`]
//! garde l'ancienne façon : relu toutes les [`RELECTURE`], une image demandée pour cela. Un
//! programme qui a sa propre fenêtre de premier niveau peut écouter lui-même :
//! `let _ecoute = apparence::ecouter_windows();` puis `apparence::message_de_windows(msg)` dans
//! sa procédure de fenêtre.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use egui::{Color32, FontId, TextStyle};

use crate::polices::{semibold, titre};
use crate::theme::{
    ARRONDI_CARTE, ARRONDI_CONTROLE, ChoixWindows, Palette, Rgb, TAILLE_PETIT, TAILLE_TEXTE, TAILLE_TITRE,
};

/// Une couleur de la palette pour egui.
pub fn couleur(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

/// Les 10 couleurs des pastilles d'appareils du volet (voir [`crate::pastilles`]).
pub fn couleurs_pastilles() -> [Rgb; 10] {
    crate::pastilles::couleurs_pastilles()
}

/// Ce que Windows a choisi (sous Windows) ; ailleurs, le clair et l'accent par défaut.
pub fn choix_windows() -> ChoixWindows {
    #[cfg(windows)]
    {
        crate::systeme::choix_windows()
    }
    #[cfg(not(windows))]
    {
        ChoixWindows::default()
    }
}

// ---------------------------------------------------------------------------------------
// L'écoute des messages de Windows

/// `WM_SYSCOLORCHANGE` : les couleurs du système (contraste élevé…).
const WM_SYSCOLORCHANGE: u32 = 0x0015;
/// `WM_SETTINGCHANGE` : un réglage a changé ; « ImmersiveColorSet » pour le clair ou sombre et
/// l'accent.
const WM_SETTINGCHANGE: u32 = 0x001A;
/// `WM_THEMECHANGED` : le thème de Windows (style visuel) a changé.
const WM_THEMECHANGED: u32 = 0x031A;
/// `WM_DWMCOLORIZATIONCOLORCHANGED` : la couleur d'accent des fenêtres a changé.
const WM_DWMCOLORIZATIONCOLORCHANGED: u32 = 0x0320;

/// Les messages de Windows qui peuvent annoncer un changement du thème (clair ou sombre,
/// accent, couleurs du système). Pur.
/// Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou disparaître).
pub const fn est_un_message_du_theme(message: u32) -> bool {
    matches!(
        message,
        WM_SYSCOLORCHANGE | WM_SETTINGCHANGE | WM_THEMECHANGED | WM_DWMCOLORIZATIONCOLORCHANGED
    )
}

// ÉTAT GLOBAL : les fenêtres qui écoutent Windows (Horloge, Zone) et les Apparence qui suivent
// le thème vivent sur des fils différents ; un message reçu par l'une doit atteindre les autres.
/// Le nombre d'écoutes en cours ([`ecouter_windows`]).
static ECOUTES: AtomicUsize = AtomicUsize::new(0);
// ÉTAT GLOBAL : avancé par le fil qui reçoit le message de Windows, lu par le fil des fenêtres à
// chaque image.
/// Le numéro du dernier changement du thème vu par une écoute.
static CHANGEMENTS: AtomicU64 = AtomicU64::new(0);
// ÉTAT GLOBAL : Windows prévient chaque fenêtre qui écoute (Horloge, Zone) ; la première reçue
// compte, les suivantes voient que rien n'a changé depuis.
/// Le dernier thème lu sur un message (`None` : aucun encore ; le premier message compte donc
/// toujours pour un changement).
static DERNIER_LU: Mutex<Option<ChoixWindows>> = Mutex::new(None);
// ÉTAT GLOBAL : le fil des fenêtres s'y inscrit ; le message arrive sur celui de l'icône, qui n'a
// pas d'autre lien avec elles.
/// Les fenêtres à réveiller quand le thème change : (abonnement, contexte, fenêtre egui).
static A_REVEILLER: Mutex<Vec<(u64, egui::Context, egui::ViewportId)>> = Mutex::new(Vec::new());
// ÉTAT GLOBAL : un numéro unique par inscription dans `A_REVEILLER`, quel que soit le fil.
static PROCHAIN_ABONNEMENT: AtomicU64 = AtomicU64::new(1);

/// Ce que rend [`ecouter_windows`] : l'écoute dure tant que cette valeur vit.
#[must_use = "Windows n'est écouté que tant que cette valeur vit"]
pub struct EcouteDeWindows(());

impl Drop for EcouteDeWindows {
    fn drop(&mut self) {
        ECOUTES.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Dit qu'une fenêtre de premier niveau de ce programme passe ses messages à
/// [`message_de_windows`] : tant que l'écoute vit, [`Apparence::suivre`] ne relit plus le
/// thème à heure fixe. `Horloge` et `Zone` le font d'elles-mêmes.
pub fn ecouter_windows() -> EcouteDeWindows {
    ECOUTES.fetch_add(1, Ordering::AcqRel);
    EcouteDeWindows(())
}

/// Une fenêtre écoute-t-elle les messages de Windows ([`ecouter_windows`]) ?
/// Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou disparaître).
pub fn windows_ecoute() -> bool {
    ECOUTES.load(Ordering::Acquire) > 0
}

/// À appeler par la procédure d'une fenêtre qui écoute, pour chaque message reçu. Pour un
/// message du thème ([`est_un_message_du_theme`]), le thème est relu ; s'il a changé, les
/// [`Apparence`] suivies l'appliqueront à leur prochaine image, et leurs fenêtres sont
/// réveillées pour la faire (par un petit fil à part : la procédure n'attend jamais une
/// fenêtre). Rend `true` si le thème a changé.
pub fn message_de_windows(message: u32) -> bool {
    est_un_message_du_theme(message) && signaler(choix_windows())
}

/// Le thème lu sur un message : compté comme un changement s'il diffère du dernier lu.
fn signaler(lu: ChoixWindows) -> bool {
    {
        let mut d = DERNIER_LU.lock().unwrap_or_else(PoisonError::into_inner);
        if d.as_ref() == Some(&lu) {
            return false;
        }
        *d = Some(lu);
    }
    CHANGEMENTS.fetch_add(1, Ordering::AcqRel);
    let abonnes: Vec<(egui::Context, egui::ViewportId)> = A_REVEILLER
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .map(|(_, c, v)| (c.clone(), *v))
        .collect();
    if !abonnes.is_empty() {
        // Sans fil (refusé), les fenêtres appliquent le thème à leur prochaine image.
        let _ = std::thread::Builder::new()
            .name("thème : réveil".into())
            .spawn(move || {
                for (c, v) in abonnes {
                    c.request_repaint_of(v);
                }
            });
    }
    true
}

// ---------------------------------------------------------------------------------------
// Le thème suivi

/// Le thème suivi.
pub struct Apparence {
    pub choix: ChoixWindows,
    pub palette: Palette,
    /// Pour les captures et les essais : clair (`Some(false)`) ou sombre (`Some(true)`)
    /// imposé.
    pub force: Option<bool>,
    lu_a: Instant,
    /// Le numéro du dernier changement vu ([`CHANGEMENTS`]).
    vu: u64,
    /// L'inscription de sa fenêtre à réveiller ([`A_REVEILLER`]), prise au premier
    /// [`Apparence::suivre`] et rendue avec elle.
    abonnement: Abonnement,
}

/// Une fenêtre inscrite à [`A_REVEILLER`], retirée quand elle est lâchée. À part
/// d'[`Apparence`], qui reste sans `Drop` : un projet peut encore en prendre un champ
/// (`Apparence::de(…).palette`).
#[derive(Default)]
struct Abonnement(Option<u64>);

impl Drop for Abonnement {
    fn drop(&mut self) {
        if let Some(id) = self.0.take() {
            A_REVEILLER
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .retain(|(i, _, _)| *i != id);
        }
    }
}

/// Sans fenêtre qui écoute Windows ([`windows_ecoute`]), le thème est relu à cet intervalle.
pub const RELECTURE: Duration = Duration::from_secs(2);

impl Apparence {
    pub fn new(force: Option<bool>) -> Apparence {
        Apparence::de(choix_windows(), force)
    }

    /// Avec un choix donné (essais, captures).
    pub fn de(mut choix: ChoixWindows, force: Option<bool>) -> Apparence {
        if let Some(f) = force {
            choix.sombre = f;
        }
        Apparence {
            palette: Palette::de(&choix),
            choix,
            force,
            lu_a: Instant::now(),
            vu: CHANGEMENTS.load(Ordering::Acquire),
            abonnement: Abonnement::default(),
        }
    }

    /// À chaque image : applique le thème de Windows s'il a changé ; `true` s'il a changé
    /// (déjà appliqué). Quand une fenêtre écoute Windows ([`windows_ecoute`] : `Horloge`,
    /// `Zone`), le thème n'est relu que sur un message de changement, et aucune image n'est
    /// demandée : la fenêtre de `ctx` est réveillée au changement. Sinon, relu toutes les
    /// [`RELECTURE`], avec une image demandée pour cela (l'ancienne façon).
    pub fn suivre(&mut self, ctx: &egui::Context) -> bool {
        self.abonner(ctx);
        if windows_ecoute() {
            if CHANGEMENTS.load(Ordering::Acquire) == self.vu {
                return false;
            }
            return self.relire(ctx);
        }
        ctx.request_repaint_after(RELECTURE);
        if self.lu_a.elapsed() < RELECTURE {
            return false;
        }
        self.relire(ctx)
    }

    /// Inscrit la fenêtre de `ctx` à réveiller quand le thème change (une fois).
    fn abonner(&mut self, ctx: &egui::Context) {
        if self.abonnement.0.is_some() {
            return;
        }
        let id = PROCHAIN_ABONNEMENT.fetch_add(1, Ordering::AcqRel);
        A_REVEILLER
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((id, ctx.clone(), ctx.viewport_id()));
        self.abonnement = Abonnement(Some(id));
    }

    /// Relit Windows tout de suite ; `true` si le thème a changé (déjà appliqué).
    pub fn relire(&mut self, ctx: &egui::Context) -> bool {
        // Le numéro avant la lecture : un changement pendant la lecture sera relu.
        self.vu = CHANGEMENTS.load(Ordering::Acquire);
        self.lu_a = Instant::now();
        let mut choix = choix_windows();
        if let Some(f) = self.force {
            choix.sombre = f;
        }
        if choix == self.choix {
            return false;
        }
        self.choix = choix;
        self.palette = Palette::de(&self.choix);
        self.appliquer(ctx);
        true
    }

    /// Les couleurs, tailles et espacements de Windows 11, donnés à egui.
    pub fn appliquer(&self, ctx: &egui::Context) {
        let p = &self.palette;
        let mut v = if p.sombre {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        v.dark_mode = p.sombre;
        v.override_text_color = Some(couleur(p.texte));
        v.panel_fill = couleur(p.fond);
        v.window_fill = couleur(p.fond_menu);
        v.window_stroke = egui::Stroke::new(1.0, couleur(p.bord_carte));
        v.extreme_bg_color = couleur(p.controle);
        v.text_edit_bg_color = Some(couleur(p.controle));
        v.faint_bg_color = couleur(p.carte);
        v.code_bg_color = couleur(p.carte);
        v.hyperlink_color = couleur(p.accent);
        v.error_fg_color = couleur(p.rouge);
        v.warn_fg_color = couleur(p.orange);
        v.selection.bg_fill = couleur(p.accent).gamma_multiply(0.45);
        v.selection.stroke = egui::Stroke::new(1.0, couleur(p.texte));
        v.text_cursor.stroke = egui::Stroke::new(1.5, couleur(p.texte));
        v.window_corner_radius = egui::CornerRadius::same(ARRONDI_CARTE);
        v.menu_corner_radius = egui::CornerRadius::same(ARRONDI_CARTE);
        v.popup_shadow = egui::Shadow::NONE;
        v.window_shadow = egui::Shadow::NONE;
        let arrondi = egui::CornerRadius::same(ARRONDI_CONTROLE);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = couleur(p.carte);
        w.noninteractive.weak_bg_fill = couleur(p.carte);
        w.noninteractive.bg_stroke = egui::Stroke::new(1.0, couleur(p.separateur));
        w.noninteractive.fg_stroke = egui::Stroke::new(1.0, couleur(p.texte));
        for (etat, fond) in [
            (&mut w.inactive, p.controle),
            (&mut w.hovered, p.survol),
            (&mut w.active, p.appui),
            (&mut w.open, p.appui),
        ] {
            etat.bg_fill = couleur(fond);
            etat.weak_bg_fill = couleur(fond);
            etat.bg_stroke = egui::Stroke::new(1.0, couleur(p.bord_controle));
            etat.fg_stroke = egui::Stroke::new(1.0, couleur(p.texte));
            etat.corner_radius = arrondi;
            etat.expansion = 0.0;
        }
        // egui garde un style par thème (clair, sombre) et suit, par défaut, celui que Windows annonce
        // aux applications : s'il diffère de la palette, ou change, egui passerait à l'autre style,
        // resté à ses couleurs d'origine (un texte gris foncé sur fond sombre). Les deux styles
        // reçoivent donc la palette, et le thème d'egui est fixé sur elle.
        ctx.set_theme(if p.sombre {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        ctx.set_visuals_of(egui::Theme::Dark, v.clone());
        ctx.set_visuals_of(egui::Theme::Light, v);
        ctx.global_style_mut(|s| {
            s.text_styles = [
                (TextStyle::Heading, titre(TAILLE_TITRE)),
                (TextStyle::Body, FontId::proportional(TAILLE_TEXTE)),
                (TextStyle::Button, FontId::proportional(TAILLE_TEXTE)),
                (TextStyle::Small, FontId::proportional(TAILLE_PETIT)),
                (TextStyle::Monospace, FontId::monospace(TAILLE_TEXTE)),
                (TextStyle::Name("section".into()), semibold(15.0)),
            ]
            .into();
            s.spacing.item_spacing = egui::vec2(8.0, 8.0);
            s.spacing.button_padding = egui::vec2(12.0, 6.0);
            s.spacing.interact_size = egui::vec2(40.0, 32.0);
            s.spacing.combo_height = 320.0;
            s.interaction.selectable_labels = false;
        });
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Les numéros des messages sont ceux de Windows ; les autres messages ne comptent pas.
    #[test]
    fn messages_du_theme() {
        #[cfg(windows)]
        {
            use windows::Win32::UI::WindowsAndMessaging as w;
            assert_eq!(WM_SYSCOLORCHANGE, w::WM_SYSCOLORCHANGE);
            assert_eq!(WM_SETTINGCHANGE, w::WM_SETTINGCHANGE);
            assert_eq!(WM_THEMECHANGED, w::WM_THEMECHANGED);
            assert_eq!(WM_DWMCOLORIZATIONCOLORCHANGED, w::WM_DWMCOLORIZATIONCOLORCHANGED);
            for m in [w::WM_NULL, w::WM_TIMER, w::WM_DISPLAYCHANGE, w::WM_POWERBROADCAST] {
                assert!(!est_un_message_du_theme(m), "{m:#x}");
            }
        }
        for m in [0x0015, 0x001A, 0x031A, 0x0320] {
            assert!(est_un_message_du_theme(m), "{m:#x}");
        }
    }

    /// Si Windows annonce aux applications l'autre thème que celui de la palette, egui reste sur la
    /// palette, et ses deux styles la portent (sinon, le titre du volet passait gris foncé sur
    /// fond sombre).
    #[test]
    fn le_theme_d_egui_reste_celui_de_la_palette() {
        for sombre in [false, true] {
            let (le_sien, l_autre) = if sombre {
                (egui::Theme::Dark, egui::Theme::Light)
            } else {
                (egui::Theme::Light, egui::Theme::Dark)
            };
            let ctx = egui::Context::default();
            let a = Apparence::de(ChoixWindows::default(), Some(sombre));
            a.appliquer(&ctx);
            // Fixé, pas « Système » : ce que Windows annonce ensuite n'y change rien.
            assert_eq!(ctx.options(|o| o.theme_preference), le_sien.into());
            assert_eq!(ctx.theme(), le_sien);
            for t in [le_sien, l_autre] {
                let v = ctx.style_of(t).visuals.clone();
                assert_eq!(v.override_text_color, Some(couleur(a.palette.texte)), "{t:?}");
                assert_eq!(v.panel_fill, couleur(a.palette.fond), "{t:?}");
            }
        }
    }

    /// Une Apparence lâchée rend l'inscription de sa fenêtre (aucun contexte gardé pour rien).
    #[test]
    fn l_inscription_est_rendue() {
        let ctx = egui::Context::default();
        let inscrites = |id: u64| {
            A_REVEILLER
                .lock()
                .unwrap()
                .iter()
                .filter(|(i, _, _)| *i == id)
                .count()
        };
        let mut a = Apparence::de(ChoixWindows::default(), Some(false));
        assert_eq!(a.abonnement.0, None, "rien avant la première image");
        a.suivre(&ctx);
        a.suivre(&ctx);
        let id = a.abonnement.0.unwrap();
        assert_eq!(inscrites(id), 1, "une seule inscription");
        // Un champ pris (comme le font des projets), puis le reste lâché.
        {
            let a = a;
            let _palette = a.palette;
        }
        assert_eq!(inscrites(id), 0);
    }
}
