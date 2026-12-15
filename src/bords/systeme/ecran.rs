//! L'écran et la souris, et deux réglages de Windows (C-112) : l'écran autour d'un point et sa
//! zone de travail, la place de la souris et ses boutons, « Effets d'animation », le temps du
//! double-clic. Des lectures sans fenêtre, rien de lent. Chaque `unsafe` est commenté.

use std::time::Duration;

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetDoubleClickTime, GetLastInputInfo, LASTINPUTINFO, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    USER_DEFAULT_SCREEN_DPI,
};
use windows::core::BOOL;

use crate::bords::ignorer::ignorer;
use crate::place::Rect;

/// L'écran entier et sa zone de travail (sans la barre des tâches), autour d'un point.
pub fn ecran_autour(x: i32, y: i32) -> Option<(Rect, Rect)> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` est local et `cbSize` est réglé comme GetMonitorInfoW le demande.
    let ok = unsafe {
        let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        !m.is_invalid() && GetMonitorInfoW(m, &mut info).as_bool()
    };
    let r = |r: RECT| [r.left, r.top, r.right, r.bottom];
    ok.then(|| (r(info.rcMonitor), r(info.rcWork)))
}

/// La zone de travail de l'écran le plus proche de ce rectangle (gauche, haut, droite, bas).
pub fn zone_de_travail_pres_de(r: Rect) -> Option<Rect> {
    let [x, y] = crate::place::centre_de(r);
    ecran_autour(x, y).map(|(_, t)| t)
}

/// « Effets d'animation » de Windows (Paramètres > Accessibilité > Effets visuels) : coupés,
/// le volet et le petit menu s'ouvrent et se ferment sans animation. Une valeur que Windows
/// garde en mémoire (rien de lent).
pub fn effets_d_animation() -> bool {
    let mut actifs = BOOL::from(true);
    // SAFETY: `actifs` est un BOOL local, ce que SPI_GETCLIENTAREAANIMATION remplit.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&raw mut actifs).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    ok.is_err() || actifs.as_bool()
}

/// Le temps du double-clic réglé dans Windows (borné par le cœur :
/// [`ic_coeur::gestes::clics::temps_double_clic`]).
pub fn temps_double_clic() -> Duration {
    // SAFETY: simple lecture d'un réglage de Windows.
    let ms = unsafe { GetDoubleClickTime() };
    ic_coeur::gestes::clics::temps_double_clic(ms)
}

/// La position de la souris sur l'écran, en pixels.
pub fn position_souris() -> Option<[i32; 2]> {
    let mut p = POINT::default();
    // SAFETY: un POINT local.
    unsafe { GetCursorPos(&mut p) }.ok()?;
    Some([p.x, p.y])
}

/// La zone de travail de l'écran de la souris (largeur et hauteur en pixels, sans la barre des
/// tâches) et l'échelle de cet écran (1,5 pour 150 %) : là où s'ouvre une fenêtre centrée.
pub(crate) fn zone_de_travail_de_la_souris() -> Option<([i32; 2], f32)> {
    let [x, y] = position_souris()?;
    let (_, [g, h, d, b]) = ecran_autour(x, y)?;
    let (mut dpi_x, mut dpi_y) = (0, 0);
    // SAFETY: deux entiers locaux, que GetDpiForMonitor remplit ; l'écran vient de
    // MonitorFromPoint, qui rend toujours un écran avec MONITOR_DEFAULTTONEAREST.
    unsafe {
        let m = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y)
    }
    .ok()?;
    Some(([d - g, b - h], dpi_y as f32 / USER_DEFAULT_SCREEN_DPI as f32))
}

/// L'heure (en millisecondes de Windows) de la dernière entrée de la souris ou du clavier dans
/// la session, sans crochet système : seul son changement compte (C-132).
pub(crate) fn derniere_entree() -> u32 {
    let mut l = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    // SAFETY: une structure locale, sa taille donnée ; un échec laisse 0 (lu comme « rien de
    // neuf »).
    ignorer(
        unsafe { GetLastInputInfo(&mut l) }.ok(),
        "sans réponse : la souris est relue au pas du calme",
    );
    l.dwTime
}

/// Les boutons de la souris (gauche, droit et milieu) ensemble : l'un d'eux est-il enfoncé en ce
/// moment, et l'un d'eux l'a-t-il été depuis la lecture d'avant ? État réel des boutons, sans
/// dépendre du focus ni d'une fenêtre : lisible depuis n'importe quel fil, sans crochet système.
/// La deuxième réponse n'est pas garantie par Windows : un autre programme a pu la lire avant.
pub(crate) fn boutons_de_la_souris() -> (bool, bool) {
    // Les trois sont toujours lus : un bouton sauté garderait un « depuis » trop vieux.
    [VK_LBUTTON, VK_RBUTTON, VK_MBUTTON]
        .into_iter()
        .fold((false, false), |(tenu, depuis), b| {
            // SAFETY: simple lecture de l'état d'une touche virtuelle ; le bit de poids fort
            // (valeur négative) dit « enfoncée », le bit de poids faible « enfoncée depuis la
            // lecture d'avant ».
            let etat = unsafe { GetAsyncKeyState(i32::from(b.0)) };
            (tenu || etat < 0, depuis || etat & 1 != 0)
        })
}

/// La place (gauche, haut) d'une fenêtre de cette taille (pixels), centrée sur la zone de
/// travail de l'écran de la souris.
pub(crate) fn centree(taille: [i32; 2]) -> Option<[i32; 2]> {
    let [x, y] = position_souris()?;
    let (_, t) = ecran_autour(x, y)?;
    Some(crate::place::centrer(taille, t))
}
