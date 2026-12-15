//! Le presse-papiers de la station où ce programme se trouve, lu et écrit comme le ferait un autre
//! logiciel.

use std::time::Duration;

use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::UI::WindowsAndMessaging::DestroyWindow;

use crate::fournisseur::fenetre_du_fournisseur;

pub const CF_UNICODETEXT: u32 = 13;
const CF_DIB: u32 = 8;

pub fn octets(texte: &str) -> Vec<u8> {
    texte
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

pub fn ouvert<T>(f: impl FnOnce() -> T) -> Option<T> {
    ouvert_par(None, f)
}

pub fn ouvert_par<T>(fenetre: Option<HWND>, f: impl FnOnce() -> T) -> Option<T> {
    // SAFETY: refermé par ce fil, juste après.
    unsafe {
        for _ in 0..20 {
            if OpenClipboard(fenetre).is_ok() {
                let r = f();
                let _ = CloseClipboard();
                return Some(r);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    None
}

pub fn lire_texte() -> Option<String> {
    ouvert(|| {
        // SAFETY: le bloc est à Windows, lu pendant que le presse-papiers est ouvert.
        unsafe {
            let bloc = HGLOBAL(GetClipboardData(CF_UNICODETEXT).ok()?.0);
            let place = GlobalLock(bloc).cast::<u16>();
            if place.is_null() {
                return None;
            }
            let tout = std::slice::from_raw_parts(place, GlobalSize(bloc) / 2);
            let fin = tout.iter().position(|u| *u == 0).unwrap_or(tout.len());
            let texte = String::from_utf16_lossy(tout.get(..fin).unwrap_or_default());
            let _ = GlobalUnlock(bloc);
            Some(texte)
        }
    })?
}

pub fn poser_texte(texte: &str) -> Option<()> {
    poser(CF_UNICODETEXT, &octets(texte))
}

/// Une image de 3840 × 2160, en 32 bits.
pub fn poser_image_4k() -> Option<()> {
    let (l, h) = (3840i32, 2160i32);
    let mut image = Vec::new();
    for n in [40, l, h, 1 | (32 << 16), 0, l * h * 4, 0, 0, 0, 0] {
        image.extend(n.to_le_bytes());
    }
    image.resize(40 + (l * h * 4) as usize, 0x7f);
    poser(CF_DIB, &image)
}

/// Une fenêtre à nous doit tenir le presse-papiers, sinon Windows refuse ce qu'on y pose.
fn poser(format: u32, octets: &[u8]) -> Option<()> {
    let fenetre = fenetre_du_fournisseur();
    let pose = ouvert_par(Some(fenetre), || {
        // SAFETY: le presse-papiers est ouvert par ce fil.
        unsafe { EmptyClipboard() }.is_ok() && poser_ouvert(format, octets)
    });
    // SAFETY: fenêtre créée juste au-dessus, sur ce fil.
    let _ = unsafe { DestroyWindow(fenetre) };
    pose?.then_some(())
}

/// Pose ces octets, le presse-papiers étant ouvert par ce fil ; `false` : rien n'est posé.
pub fn poser_ouvert(format: u32, octets: &[u8]) -> bool {
    // SAFETY: un bloc neuf de la bonne taille, rempli seulement si `GlobalLock` l'a verrouillé ;
    // accepté, il est à Windows ; sinon, libéré ici, une seule fois.
    unsafe {
        let Ok(bloc) = GlobalAlloc(GMEM_MOVEABLE, octets.len()) else {
            return false;
        };
        let place = GlobalLock(bloc).cast::<u8>();
        if place.is_null() {
            let _ = GlobalFree(Some(bloc));
            return false;
        }
        std::ptr::copy_nonoverlapping(octets.as_ptr(), place, octets.len());
        let _ = GlobalUnlock(bloc);
        let pose = SetClipboardData(format, Some(HANDLE(bloc.0))).is_ok();
        if !pose {
            let _ = GlobalFree(Some(bloc));
        }
        pose
    }
}
