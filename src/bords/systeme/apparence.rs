//! Le thème suivi en direct (règles : interface Windows 11, point 1) : le mode clair ou
//! sombre et l'accent de Windows (quelques valeurs du registre, rien de lent), appliqués à egui
//! dès qu'ils changent. Quand relire, et ce qui change, se décide dans le cœur
//! (`ic_coeur::theme`, bloc C) ; les couleurs données à egui, dans le dessin
//! (`src/dessin/apparence.rs`) ; ici, lire Windows et l'heure, et l'écouter ([`ecoute`]).

use std::time::Instant;

use ic_coeur::theme;

use crate::theme::{ChoixWindows, Palette};

mod ecoute;

pub use ecoute::{EcouteDeWindows, ecouter_windows, message_de_windows, windows_ecoute};

// La conversion d'une couleur du cœur vers egui vit avec le dessin (bloc F), reprise ici à
// son chemin d'aujourd'hui.
pub use crate::dessin::couleur::couleur;

/// Les 10 couleurs des pastilles d'appareils du volet (voir [`crate::pastilles`]).
pub use ic_coeur::theme::couleurs_pastilles;

/// Sans fenêtre qui écoute Windows ([`windows_ecoute`]), le thème est relu à cet intervalle.
pub use ic_coeur::theme::RELECTURE;

/// Ce que Windows a choisi (sous Windows) ; ailleurs, le clair et l'accent par défaut.
pub fn choix_windows() -> ChoixWindows {
    #[cfg(windows)]
    {
        super::registre::choix_windows()
    }
    #[cfg(not(windows))]
    {
        ChoixWindows::default()
    }
}

/// Le thème suivi.
pub struct Apparence {
    /// Le thème et l'accent de Windows, au dernier relevé (clair ou sombre imposé compris).
    pub choix: ChoixWindows,
    /// Les couleurs qui vont avec `choix`.
    pub palette: Palette,
    /// Pour les captures et les essais : clair (`Some(false)`) ou sombre (`Some(true)`)
    /// imposé.
    pub(crate) force: Option<bool>,
    lu_a: Instant,
    /// Le numéro du dernier changement vu ([`ecoute::changements`]).
    vu: u64,
    /// L'inscription de sa fenêtre à réveiller, prise au premier [`Apparence::suivre`] et rendue
    /// avec elle. C'est elle qui a un `Drop`, jamais [`Apparence`] : un projet peut en prendre
    /// un champ (`Apparence::de(…).palette`).
    abonnement: Option<ecoute::Abonnement>,
}

impl Apparence {
    /// Le thème de Windows, lu maintenant ; `force` impose le clair (`Some(false)`) ou le sombre
    /// (`Some(true)`), pour les captures et les essais.
    pub fn new(force: Option<bool>) -> Apparence {
        Apparence::de(choix_windows(), force)
    }

    /// Avec un choix donné (essais, captures).
    pub fn de(choix: ChoixWindows, force: Option<bool>) -> Apparence {
        let choix = theme::impose(choix, force);
        Apparence {
            palette: Palette::de(&choix),
            choix,
            force,
            lu_a: Instant::now(),
            vu: ecoute::changements(),
            abonnement: None,
        }
    }

    /// À chaque image : applique le thème de Windows s'il a changé ; `true` s'il a changé
    /// (déjà appliqué). Quand une fenêtre écoute Windows ([`windows_ecoute`] : `Horloge`,
    /// `Zone`), le thème n'est relu que sur un message de changement, et aucune image n'est
    /// demandée : la fenêtre de `ctx` est réveillée au changement. Sinon, relu toutes les
    /// [`RELECTURE`], avec une image demandée pour cela (l'ancienne façon).
    pub fn suivre(&mut self, ctx: &egui::Context) -> bool {
        self.abonnement.get_or_insert_with(|| ecoute::Abonnement::de(ctx));
        let change = ecoute::changements() != self.vu;
        let suite = theme::suite_d_une_image(windows_ecoute(), change, self.lu_a.elapsed());
        if suite.revenir {
            ctx.request_repaint_after(RELECTURE);
        }
        suite.relire && self.relire(ctx)
    }

    /// Relit Windows tout de suite ; `true` si le thème a changé (déjà appliqué).
    pub fn relire(&mut self, ctx: &egui::Context) -> bool {
        // Le numéro avant la lecture : un changement pendant la lecture sera relu.
        self.vu = ecoute::changements();
        self.lu_a = Instant::now();
        let Some((choix, palette)) = theme::relu(&self.choix, choix_windows(), self.force) else {
            return false;
        };
        self.choix = choix;
        self.palette = palette;
        self.appliquer(ctx);
        true
    }

    /// Les couleurs, tailles et espacements de Windows 11, donnés à egui.
    pub fn appliquer(&self, ctx: &egui::Context) {
        crate::dessin::apparence::appliquer(ctx, &self.palette);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Le mode imposé l'emporte sur celui de Windows, et la palette le suit.
    #[test]
    fn le_mode_impose_l_emporte() {
        for sombre in [false, true] {
            let a = Apparence::de(
                ChoixWindows {
                    sombre: !sombre,
                    ..ChoixWindows::default()
                },
                Some(sombre),
            );
            assert_eq!(a.choix.sombre, sombre);
            assert_eq!(a.palette.sombre, sombre);
            assert_eq!(a.force, Some(sombre));
        }
        // Rien d'imposé : le choix de Windows.
        let a = Apparence::de(
            ChoixWindows {
                sombre: true,
                ..ChoixWindows::default()
            },
            None,
        );
        assert!(a.palette.sombre);
    }

    /// Juste après la lecture, rien n'est relu : `suivre` ne change rien.
    #[test]
    fn rien_n_est_relu_avant_l_heure() {
        let ctx = egui::Context::default();
        let mut a = Apparence::de(ChoixWindows::default(), Some(false));
        a.appliquer(&ctx);
        assert!(!a.suivre(&ctx));
        assert!(!ctx.global_style().visuals.dark_mode);
    }

    /// Les numéros des messages du thème, dans le cœur, sont ceux de Windows ; les autres messages
    /// ne comptent pas.
    #[cfg(windows)]
    #[test]
    fn messages_du_theme() {
        use windows::Win32::UI::WindowsAndMessaging as w;
        for m in [
            w::WM_SYSCOLORCHANGE,
            w::WM_SETTINGCHANGE,
            w::WM_THEMECHANGED,
            w::WM_DWMCOLORIZATIONCOLORCHANGED,
        ] {
            assert!(theme::est_un_message_du_theme(m), "{m:#x}");
        }
        for m in [w::WM_NULL, w::WM_TIMER, w::WM_DISPLAYCHANGE, w::WM_POWERBROADCAST] {
            assert!(!theme::est_un_message_du_theme(m), "{m:#x}");
        }
    }

    /// Une Apparence lâchée rend l'inscription de sa fenêtre (aucun contexte gardé pour rien).
    #[test]
    fn l_inscription_est_rendue() {
        let ctx = egui::Context::default();
        let mut a = Apparence::de(ChoixWindows::default(), Some(false));
        assert!(a.abonnement.is_none(), "rien avant la première image");
        a.suivre(&ctx);
        a.suivre(&ctx);
        let id = a.abonnement.as_ref().map(ecoute::Abonnement::numero);
        assert_eq!(id.map(ecoute::inscrites), Some(1), "une seule inscription");
        // Un champ pris (comme le font des projets), puis le reste lâché.
        {
            let a = a;
            let _palette = a.palette;
        }
        assert_eq!(id.map(ecoute::inscrites), Some(0));
    }

    /// Un thème imposé ne bouge pas quand Windows est relu.
    #[test]
    fn un_theme_impose_tient_a_la_relecture() {
        let ctx = egui::Context::default();
        let mut a = Apparence::de(ChoixWindows::default(), Some(true));
        a.relire(&ctx);
        assert!(a.palette.sombre);
    }
}
