//! Un autre programme imité : il promet un texte, et ne le fournit qu'au moment où on le lit.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::{EmptyClipboard, SetClipboardData};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, HWND_MESSAGE, MSG,
    PostThreadMessageW, RegisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_QUIT, WM_RENDERFORMAT, WNDCLASSW,
};
use windows::core::{PCWSTR, w};

use crate::presse::{CF_UNICODETEXT, octets, ouvert_par, poser_ouvert};
use crate::{DUREE_MAX, garde};

// ÉTAT GLOBAL : écrit par le fil de l'essai, lu par la procédure de la fenêtre : Windows l'appelle
// sans rien lui passer qui soit à nous.
/// Ce que le fournisseur attend avant de répondre, en millisecondes.
static ATTENTE: AtomicU64 = AtomicU64::new(0);

/// Un fil qui promet un texte, et ne le fournit qu'au moment où on le lit.
pub struct Fournisseur {
    fil: u32,
    pub fenetre: isize,
    fini: Option<std::thread::JoinHandle<()>>,
}

impl Fournisseur {
    pub fn new(station: &str, attente_ms: u64) -> Fournisseur {
        ATTENTE.store(attente_ms, Ordering::Release);
        Fournisseur::lancer(station, true)
    }

    /// Promet son texte, puis ne répond plus jamais à Windows.
    pub fn fige(station: &str) -> Fournisseur {
        Fournisseur::lancer(station, false)
    }

    fn lancer(station: &str, repond: bool) -> Fournisseur {
        garde(station);
        let (envoi, pret) = mpsc::channel();
        let fini = std::thread::spawn(move || {
            let fenetre = fenetre_du_fournisseur();
            promettre(fenetre);
            // SAFETY: simple question.
            let fil = unsafe { GetCurrentThreadId() };
            envoi.send((fil, fenetre.0 as isize)).expect("prêt");
            if !repond {
                // Plus long que l'essai : le programme se termine sans l'attendre.
                std::thread::sleep(DUREE_MAX);
                return;
            }
            let mut m = MSG::default();
            // SAFETY: la boucle de messages de ce fil ; la fenêtre y est détruite.
            unsafe {
                while GetMessageW(&mut m, None, 0, 0).as_bool() {
                    DispatchMessageW(&m);
                }
                let _ = DestroyWindow(fenetre);
            }
        });
        let (fil, fenetre) = pret.recv().expect("fournisseur prêt");
        Fournisseur {
            fil,
            fenetre,
            fini: repond.then_some(fini),
        }
    }
}

impl Drop for Fournisseur {
    fn drop(&mut self) {
        let Some(fini) = self.fini.take() else {
            return;
        };
        // SAFETY: un message sans rien dedans, à un fil de l'essai.
        let _ = unsafe { PostThreadMessageW(self.fil, WM_QUIT, WPARAM(0), LPARAM(0)) };
        let _ = fini.join();
    }
}

pub fn fenetre_du_fournisseur() -> HWND {
    let classe = WNDCLASSW {
        lpfnWndProc: Some(reponses),
        lpszClassName: w!("fournisseur de l'essai"),
        ..Default::default()
    };
    // SAFETY: classe et textes vivants ; déjà enregistrée, l'appel ne fait rien. Une fenêtre de
    // messages, jamais à l'écran.
    unsafe {
        RegisterClassW(&classe);
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            w!("fournisseur de l'essai"),
            PCWSTR::null(),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None::<HINSTANCE>,
            None,
        )
        .expect("fenêtre du fournisseur")
    }
}

/// Ce que fait `sans_panique` de la bibliothèque (non publique), pour cet essai : une panique ne
/// traverse jamais la procédure que Windows appelle ; `sure` est rendue à sa place.
fn sans_panique<R>(sure: R, f: impl FnOnce() -> R) -> R {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(sure)
}

extern "system" fn reponses(h: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    sans_panique(LRESULT(0), || {
        if message == WM_RENDERFORMAT {
            std::thread::sleep(Duration::from_millis(ATTENTE.load(Ordering::Acquire)));
            poser_ouvert(CF_UNICODETEXT, &octets("promis"));
            return LRESULT(0);
        }
        // SAFETY: le traitement ordinaire de Windows.
        unsafe { DefWindowProcW(h, message, w, l) }
    })
}

/// Promet un texte, sans le donner.
fn promettre(fenetre: HWND) {
    ouvert_par(Some(fenetre), || {
        // SAFETY: le presse-papiers est ouvert par ce fil.
        unsafe {
            EmptyClipboard().expect("vidé");
            // Une promesse rend toujours « rien » : ce n'est pas un échec.
            let _ = SetClipboardData(CF_UNICODETEXT, None);
        }
    })
    .expect("presse-papiers ouvert");
}
