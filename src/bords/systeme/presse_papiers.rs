//! Le presse-papiers de Windows, pour « Signaler un problème » et pour les champs
//! (`crate::bords::presse_papiers`) : transporte, ne décide rien (ce qu'on y pose et dans quel ordre
//! est dans le cœur, `ic_coeur::gestes::signaler::sortie`). Jamais sur le fil des fenêtres : lire ou
//! vider le presse-papiers attend le programme qui le tenait.

use std::time::Duration;

use ic_coeur::gestes::presse_papiers::texte_des_unites;
use ic_coeur::gestes::signaler::sortie::{self, Format, PressePapiers};
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, GetClipboardOwner, IsClipboardFormatAvailable,
    OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, HWND_MESSAGE, IsHungAppWindow, WINDOW_EX_STYLE, WINDOW_STYLE,
};
use windows::core::{HSTRING, PCWSTR, w};

use crate::bords::ignorer::ignorer;

/// `CF_UNICODETEXT` de Windows : un texte en UTF-16 terminé par un zéro.
const CF_UNICODETEXT: u32 = 13;
/// Un autre programme tient le presse-papiers : nouvel essai, 10 fois au plus.
const ESSAIS: u32 = 10;
const ENTRE_DEUX_ESSAIS: Duration = Duration::from_millis(30);

/// Copie ce texte, marqué « ni historique ni en ligne » ; `false` : rien n'est copié.
pub(crate) fn copier(texte: &str) -> bool {
    Windows::new().is_some_and(|mut presse| sortie::copier(&mut presse, texte))
}

/// Copie ce texte comme tous les logiciels ; `false` : rien n'est copié.
pub(crate) fn copier_simplement(texte: &str) -> bool {
    Windows::new().is_some_and(|mut presse| sortie::copier_simplement(&mut presse, texte))
}

/// Le texte du presse-papiers, coupé à `max` unités de Windows ; rien s'il n'y en a pas, ou si le
/// programme qui l'y a mis ne répond plus.
///
/// Peut attendre longtemps : un programme peut ne fournir son texte qu'au moment où on le lit, et
/// Windows l'attend alors sans limite, le presse-papiers ouvert (donc fermé à tout le PC). Le
/// contrôle d'avant évite seulement celui qui est déjà figé.
pub(crate) fn lire(max: usize) -> Option<String> {
    // SAFETY: simples questions à Windows, sans rien ouvrir. Une fenêtre disparue entre-temps
    // n'est pas « figée » : la lecture se fait, et n'attend personne.
    let possible = unsafe {
        IsClipboardFormatAvailable(CF_UNICODETEXT).is_ok()
            && !GetClipboardOwner().is_ok_and(|tient| IsHungAppWindow(tient).as_bool())
    };
    if !possible {
        return None;
    }
    let mut presse = Windows::new()?;
    if !presse.ouvrir() {
        return None;
    }
    let texte = texte_ouvert(max);
    presse.fermer();
    texte
}

/// Le texte, le presse-papiers étant ouvert par ce fil.
fn texte_ouvert(max: usize) -> Option<String> {
    // SAFETY: le bloc est à Windows et vit tant que le presse-papiers reste ouvert ; verrouillé
    // le temps d'en copier au plus `GlobalSize` octets, jamais libéré ici.
    let unites = unsafe {
        let bloc = HGLOBAL(GetClipboardData(CF_UNICODETEXT).ok()?.0);
        let place = GlobalLock(bloc);
        if place.is_null() {
            return None;
        }
        let combien = (GlobalSize(bloc) / size_of::<u16>()).min(max);
        let unites = std::slice::from_raw_parts(place.cast::<u16>(), combien).to_vec();
        ignorer(GlobalUnlock(bloc), "déverrouillé, il rend une « erreur » vide");
        unites
    };
    Some(texte_des_unites(&unites))
}

/// Le vrai presse-papiers. Windows veut une fenêtre pour en être le propriétaire (sans elle, il
/// peut refuser ce qu'on pose) : une fenêtre de messages, jamais visible, le temps de la copie.
/// Pas la fabrique commune (`super::cachee`) : sa fenêtre reçoit les messages diffusés à tous, et ce
/// fil, qui n'a pas de boucle de messages, ferait attendre qui les diffuse.
struct Windows {
    fenetre: HWND,
}

impl Windows {
    fn new() -> Option<Windows> {
        // SAFETY: la classe « Static » est fournie par Windows ; fenêtre de messages (jamais à
        // l'écran) de ce fil, détruite par `Drop` sur le même fil.
        let fenetre = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("Static"),
                PCWSTR::null(),
                WINDOW_STYLE(0),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        }
        .ok()?;
        Some(Windows { fenetre })
    }
}

impl Drop for Windows {
    fn drop(&mut self) {
        // SAFETY: fenêtre créée par `new` sur ce fil, détruite une seule fois.
        ignorer(unsafe { DestroyWindow(self.fenetre) }, "fenêtre déjà détruite");
    }
}

impl PressePapiers for Windows {
    fn ouvrir(&mut self) -> bool {
        for essai in 0..ESSAIS {
            if essai > 0 {
                std::thread::sleep(ENTRE_DEUX_ESSAIS);
            }
            // SAFETY: fenêtre de ce fil, vivante ; refermé par `fermer`.
            if unsafe { OpenClipboard(Some(self.fenetre)) }.is_ok() {
                return true;
            }
        }
        false
    }

    fn vider(&mut self) -> bool {
        // SAFETY: simple appel ; Windows refuse si le presse-papiers n'est pas ouvert par ce fil.
        unsafe { EmptyClipboard() }.is_ok()
    }

    fn poser(&mut self, format: Format, octets: &[u8]) -> bool {
        let numero = match format {
            Format::Texte => CF_UNICODETEXT,
            // SAFETY: chaîne terminée par zéro, vivante pendant l'appel.
            Format::Nomme(nom) => unsafe { RegisterClipboardFormatW(&HSTRING::from(nom)) },
        };
        numero != 0 && poser(numero, octets)
    }

    fn fermer(&mut self) {
        // SAFETY: simple appel ; sans effet si le presse-papiers n'est pas ouvert par ce fil.
        ignorer(unsafe { CloseClipboard() }, "il n'était plus ouvert par ce fil");
    }
}

/// Pose ces octets sous ce format ; le presse-papiers est ouvert et vidé par ce fil.
fn poser(numero: u32, octets: &[u8]) -> bool {
    // SAFETY: un bloc neuf d'au moins `octets.len()` octets, verrouillé le temps d'y copier ces
    // octets (les deux zones ne se recouvrent pas). Accepté, il est à Windows ; refusé, il est
    // libéré ici, une seule fois.
    unsafe {
        let Ok(bloc) = GlobalAlloc(GMEM_MOVEABLE, octets.len()) else {
            return false;
        };
        let place = GlobalLock(bloc);
        if place.is_null() {
            ignorer(GlobalFree(Some(bloc)), "au pire, un bloc de mémoire perdu");
            return false;
        }
        std::ptr::copy_nonoverlapping(octets.as_ptr(), place.cast::<u8>(), octets.len());
        ignorer(GlobalUnlock(bloc), "déverrouillé, il rend une « erreur » vide");
        let posee = SetClipboardData(numero, Some(HANDLE(bloc.0))).is_ok();
        if !posee {
            ignorer(GlobalFree(Some(bloc)), "au pire, un bloc de mémoire perdu");
        }
        posee
    }
}
