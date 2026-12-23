//! Une fenêtre réduite qui refuse d'être remontrée du dehors (`WM_QUERYOPEN`) : le réveil envoyé
//! avec la demande (`ShowWindowAsync`) n'y fait plus rien, comme si Windows avait refusé
//! l'opacité. Seule la demande, lue par la logique d'eframe, peut encore rouvrir le volet.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{WM_NCDESTROY, WM_QUERYOPEN};

const ID: usize = 1;

/// Rend la fenêtre sourde à son réveil, jusqu'à sa destruction. Sur le fil de la fenêtre.
pub fn rendre_sourde(h: isize) {
    // SAFETY: une fenêtre de ce programme, sur son fil ; la procédure se retire à WM_NCDESTROY.
    let posee = unsafe { SetWindowSubclass(super::poignee(h), Some(procedure), ID, 0) };
    assert!(posee.as_bool(), "la fenêtre de l'essai n'écoute pas l'essai");
}

/// Une panique ne sort jamais d'une procédure que Windows appelle.
fn sans_panique<R>(sure: R, f: impl FnOnce() -> R) -> R {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(sure)
}

extern "system" fn procedure(
    h: HWND,
    message: u32,
    w: WPARAM,
    l: LPARAM,
    _id: usize,
    _donnees: usize,
) -> LRESULT {
    sans_panique(LRESULT(0), || {
        if message == WM_QUERYOPEN {
            return LRESULT(0);
        }
        if message == WM_NCDESTROY {
            // SAFETY: la fenêtre vaut encore pendant ce message ; notre propre procédure.
            let retiree = unsafe { RemoveWindowSubclass(h, Some(procedure), ID) };
            assert!(retiree.as_bool(), "procédure de l'essai pas retirée");
        }
        // SAFETY: le message passe tel quel à la procédure suivante.
        unsafe { DefSubclassProc(h, message, w, l) }
    })
}
