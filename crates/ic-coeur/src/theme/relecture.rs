//! Suivre Windows (C-90) : le clair ou sombre et l'accent sont relus quand Windows prévient d'un
//! changement de réglage (C-127), ou toutes les 2 s si aucune fenêtre ne l'écoute, et la
//! palette change dès qu'ils changent ; un thème imposé (captures, essais) l'emporte sur
//! Windows. Le temps écoulé depuis la dernière lecture est donné par l'appelant, jamais lu
//! ici ; lire Windows reste à la bibliothèque (bloc L).

use std::time::Duration;

use super::couleurs::{ChoixWindows, Palette};

/// Sans fenêtre qui écoute Windows, le thème est relu à cet intervalle.
pub const RELECTURE: Duration = Duration::from_secs(2);

/// Faut-il relire Windows, `depuis` la dernière lecture ?
pub(crate) fn faut_relire(depuis: Duration) -> bool {
    depuis >= RELECTURE
}

/// Les messages de Windows qui peuvent annoncer un changement du thème (clair ou sombre, accent,
/// couleurs du système). Les numéros sont ceux de Windows (un essai des bords le vérifie) :
/// `WM_SYSCOLORCHANGE` (les couleurs du système, contraste élevé), `WM_SETTINGCHANGE` (un
/// réglage ; « ImmersiveColorSet » pour le clair ou sombre et l'accent), `WM_THEMECHANGED` (le
/// style visuel) et `WM_DWMCOLORIZATIONCOLORCHANGED` (la couleur d'accent des fenêtres).
/// Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou
/// disparaître).
pub const fn est_un_message_du_theme(message: u32) -> bool {
    matches!(message, 0x0015 | 0x001A | 0x031A | 0x0320)
}

/// Ce qu'une image fait du thème suivi ([`suite_d_une_image`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuiteDUneImage {
    /// Relire Windows maintenant.
    pub relire: bool,
    /// Demander une image dans [`RELECTURE`], pour la relecture suivante.
    pub revenir: bool,
}

/// À chaque image d'une fenêtre qui suit le thème. Une fenêtre écoute Windows
/// (`windows_ecoute`) : relu seulement si un changement a été vu depuis la dernière lecture
/// (`change`), et aucune image n'est demandée. Sinon : relu si [`RELECTURE`] a passé
/// (`depuis` la dernière lecture), avec une image demandée pour la suite.
pub fn suite_d_une_image(windows_ecoute: bool, change: bool, depuis: Duration) -> SuiteDUneImage {
    SuiteDUneImage {
        relire: if windows_ecoute {
            change
        } else {
            faut_relire(depuis)
        },
        revenir: !windows_ecoute,
    }
}

/// Le choix de Windows, avec le clair (`Some(false)`) ou le sombre (`Some(true)`) imposé s'il
/// y en a un ; l'accent reste celui de Windows.
pub fn impose(mut choix: ChoixWindows, force: Option<bool>) -> ChoixWindows {
    if let Some(f) = force {
        choix.sombre = f;
    }
    choix
}

/// Ce que Windows vient de dire (`lu`), comparé au thème suivi (`actuel`) : le nouveau choix et
/// sa palette s'il a changé, rien sinon (la palette ne se recalcule pas pour rien).
pub fn relu(actuel: &ChoixWindows, lu: ChoixWindows, force: Option<bool>) -> Option<(ChoixWindows, Palette)> {
    let choix = impose(lu, force);
    if &choix == actuel {
        return None;
    }
    let palette = Palette::de(&choix);
    Some((choix, palette))
}
