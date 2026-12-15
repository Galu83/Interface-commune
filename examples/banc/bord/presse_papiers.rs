//! Le presse-papiers.

use std::time::Duration;

use windows::Win32::Foundation::HGLOBAL;
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW,
};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::core::{PCWSTR, w};

use super::{Mesure, attendre};

/// Ce que le presse-papiers porte : le texte, et les trois formats de la discrétion.
#[derive(Debug)]
pub struct Copie {
    pub texte: Option<String>,
    pub exclu_du_suivi: bool,
    pub historique: Option<u32>,
    pub en_ligne: Option<u32>,
}

fn ouvrir_presse_papiers() -> bool {
    attendre(Duration::from_secs(2), || {
        // SAFETY: ouvert puis fermé par l'appelant.
        unsafe { OpenClipboard(None) }.is_ok().then_some(())
    })
    .is_some()
}

/// Vide le presse-papiers. S'il ne l'est pas, la copie d'avant passerait pour celle qu'on attend.
pub fn vider_presse_papiers() -> Mesure<()> {
    if !ouvrir_presse_papiers() {
        return Err("presse-papiers non ouvert".into());
    }
    // SAFETY: le presse-papiers est ouvert par ce fil.
    let vide = unsafe {
        let ok = EmptyClipboard().is_ok();
        let _ = CloseClipboard();
        ok
    };
    vide.then_some(()).ok_or_else(|| "presse-papiers non vidé".into())
}

fn donnees(format: u32) -> Option<Vec<u8>> {
    // SAFETY: le presse-papiers est ouvert par ce fil ; la mémoire est verrouillée le temps de la
    // copie, de la taille que Windows donne.
    unsafe {
        IsClipboardFormatAvailable(format).ok()?;
        let h = GetClipboardData(format).ok()?;
        let g = HGLOBAL(h.0);
        let taille = GlobalSize(g);
        let p = GlobalLock(g) as *const u8;
        if p.is_null() {
            return None;
        }
        let octets = std::slice::from_raw_parts(p, taille).to_vec();
        let _ = GlobalUnlock(g);
        Some(octets)
    }
}

pub fn lire_presse_papiers() -> Mesure<Copie> {
    if !ouvrir_presse_papiers() {
        return Err("presse-papiers non ouvert".into());
    }
    let dword = |nom: PCWSTR| {
        // SAFETY: un nom constant terminé par zéro.
        let f = unsafe { RegisterClipboardFormatW(nom) };
        donnees(f).and_then(|o| o.get(..4).map(|q| u32::from_le_bytes([q[0], q[1], q[2], q[3]])))
    };
    // SAFETY: un nom constant terminé par zéro.
    let exclu = unsafe { RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing")) };
    let texte = donnees(13).map(|o| {
        let u: Vec<u16> = o
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let fin = u.iter().position(|c| *c == 0).unwrap_or(u.len());
        String::from_utf16_lossy(&u[..fin])
    });
    let copie = Copie {
        texte,
        // SAFETY: le presse-papiers est ouvert par ce fil.
        exclu_du_suivi: unsafe { IsClipboardFormatAvailable(exclu) }.is_ok(),
        historique: dword(w!("CanIncludeInClipboardHistory")),
        en_ligne: dword(w!("CanUploadToCloudClipboard")),
    };
    // SAFETY: ouvert plus haut par ce fil.
    let _ = unsafe { CloseClipboard() };
    Ok(copie)
}
