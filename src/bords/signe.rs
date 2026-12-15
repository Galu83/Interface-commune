//! Le signe de vie du fil des fenêtres (C-132) : la sonde (`crate::sonde`) lui demande s'il
//! répond encore par un message vide (`WM_NULL`) posté à sa fenêtre principale, **sans image**.
//!
//! Avant, elle lui demandait une image toutes les 5 s : une fenêtre restée ouverte (même
//! immobile) était alors redessinée sans fin, avec la fenêtre principale cachée (egui, OpenGL,
//! échange des tampons), et le pilote OpenGL peut garder un peu de mémoire à chaque échange.
//!
//! winit ne dit rien d'un message vide : la bibliothèque glisse sa procédure devant la sienne
//! (une « sous-classe » de Windows, comme `crate::echelle`) et y compte le signe de vie.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_NCDESTROY, WM_NULL};

use crate::bords::garde::sans_panique;
use crate::bords::ignorer::ignorer;

/// Le numéro de notre sous-classe (une fenêtre peut en avoir plusieurs).
const ID: usize = 0x5349_474E;

/// Cette fenêtre de ce fil répond désormais à [`demander`]. À appeler sur le fil de la fenêtre ;
/// sans effet de plus si c'est déjà fait. Vrai si Windows a accepté.
pub(crate) fn ecouter(h: isize) -> bool {
    // SAFETY: fenêtre de ce fil (Windows refuse sinon) ; la procédure est une fonction
    // statique, retirée par elle-même quand la fenêtre est détruite.
    unsafe { SetWindowSubclass(HWND(h as *mut _), Some(procedure), ID, 0) }.as_bool()
}

/// Demande un signe de vie au fil de cette fenêtre, sans attendre sa réponse (d'un autre fil).
/// Faux si le message n'a pas pu être posté (fenêtre détruite).
pub(crate) fn demander(h: isize) -> bool {
    // SAFETY: PostMessageW n'attend rien et accepte une fenêtre déjà détruite (il échoue).
    unsafe { PostMessageW(Some(HWND(h as *mut _)), WM_NULL, WPARAM(0), LPARAM(0)) }.is_ok()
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
    sans_panique("signe de vie", LRESULT(0), || unsafe {
        traiter(h, message, wparam, lparam)
    })
}

/// Ce que fait [`procedure`].
///
/// # Safety
/// Les arguments sont ceux d'un message que Windows donne à la sous-classe de `h`.
unsafe fn traiter(h: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match message {
        WM_NULL => crate::bords::sonde::signe_de_vie(),
        WM_NCDESTROY => {
            // SAFETY: la fenêtre est encore valable pendant WM_NCDESTROY ; on retire notre
            // propre sous-classe.
            ignorer(
                unsafe { RemoveWindowSubclass(h, Some(procedure), ID) },
                "la fenêtre disparaît avec sa sous-classe",
            );
        }
        _ => {}
    }
    // SAFETY: le message passe tel quel à winit.
    unsafe { DefSubclassProc(h, message, wparam, lparam) }
}
