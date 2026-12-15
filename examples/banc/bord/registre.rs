//! Le registre (de l'utilisateur de la machine jetable) et l'annonce de ses changements.

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, LPARAM, WPARAM};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_BINARY, REG_DWORD, RRF_RT_REG_DWORD, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SPI_SETCURSORS, SPIF_SENDCHANGE, SendMessageTimeoutW,
    SystemParametersInfoW, WM_SETTINGCHANGE,
};
use windows::core::HSTRING;

use super::Mesure;

pub fn ecrire_dword(cle: &str, valeur: &str, v: u32) -> bool {
    // SAFETY: textes terminés par zéro, donnée locale de 4 octets.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(cle),
            &HSTRING::from(valeur),
            REG_DWORD.0,
            Some((&raw const v).cast()),
            4,
        )
    }
    .is_ok()
}

pub fn ecrire_octets(cle: &str, valeur: &str, v: &[u8]) -> bool {
    // SAFETY: textes terminés par zéro, données locales de la taille donnée.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(cle),
            &HSTRING::from(valeur),
            REG_BINARY.0,
            Some(v.as_ptr().cast()),
            v.len() as u32,
        )
    }
    .is_ok()
}

/// Le nombre écrit là ; `None` si Windows dit que la valeur n'y est pas.
pub fn lire_dword(cle: &str, valeur: &str) -> Mesure<Option<u32>> {
    let mut v = 0u32;
    let mut n = 4u32;
    // SAFETY: tampon local de 4 octets.
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(cle),
            &HSTRING::from(valeur),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut v).cast()),
            Some(&mut n),
        )
    };
    match r {
        ERROR_SUCCESS => Ok(Some(v)),
        ERROR_FILE_NOT_FOUND => Ok(None),
        e => Err(format!("registre non lu : {valeur} (erreur {})", e.0)),
    }
}

/// Diffuse `WM_SETTINGCHANGE` à toutes les fenêtres, avec ce nom (`None` : sans nom).
pub fn diffuser(nom: Option<&str>) -> bool {
    let texte = nom.map(HSTRING::from);
    let lp = texte.as_ref().map_or(0, |t| t.as_ptr() as isize);
    // SAFETY: le texte vit jusqu'au retour ; Windows le recopie pour chaque fenêtre.
    let r = unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(lp),
            SMTO_ABORTIFHUNG,
            3000,
            None,
        )
    };
    r.0 != 0
}

/// La taille du pointeur (réglage sans rapport avec le thème), comme la page de Windows.
pub fn taille_du_pointeur(taille: u32) -> bool {
    let ecrit = ecrire_dword("Software\\Microsoft\\Accessibility", "CursorSize", taille);
    // SAFETY: SPI_SETCURSORS ne prend aucun pointeur.
    let diffuse = unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, None, SPIF_SENDCHANGE) }.is_ok();
    ecrit && diffuse
}
