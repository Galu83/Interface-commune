//! Le thème de Windows n'est jamais lu par winit (C-127) : la bibliothèque le lit elle-même, sur
//! la fenêtre cachée de l'icône (`apparence::ecoute`), une seule fois par changement, et le donne
//! à egui et à la barre de titre (`habiller`).
//!
//! winit 0.30, lui, répond à **chaque** `WM_SETTINGCHANGE` reçu par **chacune** de ses fenêtres :
//! il relit le thème, repose celui de la fenêtre (`SetWindowTheme`), et s'il le voit changer, il
//! envoie `ThemeChanged`, qu'eframe change en une image demandée. Windows diffuse ce message à
//! toutes les fenêtres : un seul changement de clair à sombre réveillait la logique du volet une
//! fois par fenêtre de sa boucle (le volet, les fenêtres gardées cachées…), et un réglage sans
//! rapport pouvait encore la réveiller, quand une fenêtre voyait le changement en retard.
//!
//! La bibliothèque glisse donc sa procédure devant celle de winit (une « sous-classe » de
//! Windows, comme `crate::echelle` et `crate::bords::signe`) : `WM_SETTINGCHANGE` va droit à la
//! procédure par défaut de Windows, sans passer par winit. winit n'a pas d'autre usage de ce
//! message ; egui reçoit son thème de la bibliothèque (`ctx.set_theme`), jamais de winit.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{DefWindowProcW, WM_NCDESTROY, WM_SETTINGCHANGE};

use crate::bords::garde::sans_panique;
use crate::bords::ignorer::ignorer;

/// Le numéro de notre sous-classe (une fenêtre peut en avoir plusieurs).
const ID: usize = 0x5448_454D;

/// Cette fenêtre de winit, de ce fil, ne passe plus `WM_SETTINGCHANGE` à winit. À appeler sur le
/// fil de la fenêtre, une fois qu'elle existe ; sans effet de plus si c'est déjà fait. Vrai si
/// Windows a accepté.
pub(crate) fn sans_theme_de_winit(h: isize) -> bool {
    // SAFETY: fenêtre de ce fil (Windows refuse sinon) ; la procédure est une fonction
    // statique, retirée par elle-même quand la fenêtre est détruite.
    unsafe { SetWindowSubclass(HWND(h as *mut _), Some(procedure), ID, 0) }.as_bool()
}

/// Notre procédure, appelée avant celle de winit pour chaque message de la fenêtre. Une
/// panique ne la traverse jamais ([`sans_panique`]) : notée, et le message est dit traité (0).
unsafe extern "system" fn procedure(
    h: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _donnees: usize,
) -> LRESULT {
    // SAFETY: les arguments sont ceux que Windows vient de donner à la procédure.
    sans_panique("thème sans winit", LRESULT(0), || unsafe {
        traiter(h, message, wparam, lparam)
    })
}

/// Ce que fait [`procedure`].
///
/// # Safety
/// Les arguments sont ceux d'un message que Windows donne à la sous-classe de `h`.
unsafe fn traiter(h: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        // SAFETY: le message tel quel à la procédure par défaut de Windows, sans winit.
        WM_SETTINGCHANGE => unsafe { DefWindowProcW(h, message, wparam, lparam) },
        WM_NCDESTROY => {
            // SAFETY: la fenêtre est encore valable pendant WM_NCDESTROY ; on retire notre
            // propre sous-classe, puis le message passe à winit.
            unsafe {
                ignorer(
                    RemoveWindowSubclass(h, Some(procedure), ID),
                    "la fenêtre disparaît avec sa sous-classe",
                );
                DefSubclassProc(h, message, wparam, lparam)
            }
        }
        // SAFETY: tout le reste passe tel quel à winit.
        _ => unsafe { DefSubclassProc(h, message, wparam, lparam) },
    }
}
