//! Les appels à Windows, chacun dans sa petite fonction. Un refus rend `None` ou une liste vide.

#![allow(unsafe_code, reason = "le seul endroit du journal qui appelle Windows")]

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use journal_commun_coeur::forme::Heure;
use journal_commun_coeur::nettoyage::DossierDuProfil;
use windows::Wdk::System::SystemServices::RtlGetVersion;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::NetworkManagement::NetManagement::{
    NERR_Success, NetApiBufferFree, NetUserGetInfo, USER_INFO_10,
};
use windows::Win32::Security::Authentication::Identity::{GetUserNameExW, NameDisplay};
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
use windows::Win32::Security::{
    GetTokenInformation, IsWellKnownSid, TOKEN_ELEVATION_TYPE, TOKEN_INFORMATION_CLASS, TOKEN_QUERY,
    TOKEN_USER, TokenElevationType, TokenElevationTypeFull, TokenSessionId, TokenUser, WinLocalServiceSid,
    WinLocalSystemSid, WinNetworkServiceSid,
};
use windows::Win32::Storage::FileSystem::GetShortPathNameW;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::SystemInformation::{
    COMPUTER_NAME_FORMAT, ComputerNamePhysicalDnsDomain, ComputerNamePhysicalDnsHostname,
    ComputerNamePhysicalNetBIOS, GetComputerNameExW, GetLocalTime, OSVERSIONINFOW,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows::Win32::System::WindowsProgramming::GetUserNameW;
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_Profile, FOLDERID_RoamingAppData, KNOWN_FOLDER_FLAG, SHGetKnownFolderPath,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};

use super::Compte;

/// La place donnée à un nom, en caractères (le plus long, celui d'un compte, en a 256).
const NOM_MAX: u32 = 1024;
/// Le chemin le plus long que Windows sache écrire.
const CHEMIN_MAX: usize = 32_768;

/// L'heure locale.
pub(super) fn heure() -> Option<Heure> {
    // SAFETY: sans argument ; rend une valeur.
    let t = unsafe { GetLocalTime() };
    let petit = |n: u16| u8::try_from(n).ok();
    Heure::new(
        t.wYear,
        petit(t.wMonth)?,
        petit(t.wDay)?,
        petit(t.wHour)?,
        petit(t.wMinute)?,
        petit(t.wSecond)?,
        t.wMilliseconds,
    )
}

/// Le numéro de construction de Windows.
pub(super) fn construction() -> Option<u32> {
    let mut v = OSVERSIONINFOW {
        dwOSVersionInfoSize: u32::try_from(size_of::<OSVERSIONINFOW>()).ok()?,
        ..Default::default()
    };
    // SAFETY: une structure locale, dont la taille est annoncée dans son premier champ.
    let fait = unsafe { RtlGetVersion(&raw mut v) };
    fait.is_ok().then_some(v.dwBuildNumber)
}

/// Seize octets tirés au hasard par Windows.
pub(super) fn hasard() -> Option<[u8; 16]> {
    let mut octets = [0; 16];
    // SAFETY: un tampon local, passé avec sa taille ; le générateur de Windows, sans algorithme
    // à ouvrir ni à fermer.
    let fait = unsafe { BCryptGenRandom(None, &mut octets, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    fait.is_ok().then_some(octets)
}

/// Un dossier du profil.
pub(super) fn dossier(quoi: DossierDuProfil) -> Option<PathBuf> {
    let id = match quoi {
        DossierDuProfil::Profil => FOLDERID_Profile,
        DossierDuProfil::Local => FOLDERID_LocalAppData,
        DossierDuProfil::Itinerant => FOLDERID_RoamingAppData,
        DossierDuProfil::Provisoire => return None,
    };
    // SAFETY: un identifiant constant, sans drapeau, pour l'utilisateur courant.
    let texte = unsafe { SHGetKnownFolderPath(&raw const id, KNOWN_FOLDER_FLAG(0), None) }.ok()?;
    // SAFETY: Windows vient de rendre ce texte, fini par un zéro.
    let chemin = PathBuf::from(OsString::from_wide(unsafe { texte.as_wide() }));
    // SAFETY: ce texte se rend ainsi, une seule fois ; il n'est plus lu ensuite.
    unsafe { CoTaskMemFree(Some(texte.0.cast_const().cast())) };
    Some(chemin)
}

/// L'écriture courte d'un chemin qui existe.
pub(super) fn chemin_court(chemin: &Path) -> Option<PathBuf> {
    let mut tampon = vec![0u16; CHEMIN_MAX];
    // SAFETY: un texte fini par un zéro et un tampon local passé avec sa taille, gardés jusqu'à
    // la fin de l'appel.
    let n = unsafe { GetShortPathNameW(&HSTRING::from(chemin), Some(&mut tampon)) };
    let court = tampon.get(..usize::try_from(n).ok()?)?;
    (!court.is_empty()).then(|| PathBuf::from(OsString::from_wide(court)))
}

/// Le nom de la session.
pub(super) fn session() -> Option<String> {
    nom(|tampon, taille| {
        // SAFETY: un tampon local et sa taille, en caractères.
        unsafe { GetUserNameW(Some(tampon), taille) }.is_ok()
    })
}

/// Les noms du PC.
pub(super) fn noms_du_pc() -> Vec<String> {
    [ComputerNamePhysicalNetBIOS, ComputerNamePhysicalDnsHostname]
        .into_iter()
        .filter_map(nom_du_pc)
        .collect()
}

/// Le domaine du PC, s'il en a un.
pub(super) fn domaine_du_pc() -> Option<String> {
    nom_du_pc(ComputerNamePhysicalDnsDomain)
}

fn nom_du_pc(format: COMPUTER_NAME_FORMAT) -> Option<String> {
    nom(|tampon, taille| {
        // SAFETY: un tampon local et sa taille, en caractères.
        unsafe { GetComputerNameExW(format, Some(tampon), taille) }.is_ok()
    })
}

/// Le nom affiché de l'utilisateur. Windows va le demander au domaine : il peut se faire attendre
/// longtemps.
pub(super) fn nom_affiche() -> Option<String> {
    nom(|tampon, taille| {
        // SAFETY: un tampon local et sa taille, en caractères.
        unsafe { GetUserNameExW(NameDisplay, Some(tampon), taille) }
    })
}

/// Le compte sous lequel ce programme tourne.
pub(super) fn compte() -> Option<Compte> {
    let mut jeton = HANDLE::default();
    // SAFETY: le processus courant, sans droit demandé que celui de lire ; `jeton` reçoit une
    // poignée, refermée plus bas.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut jeton) }.ok()?;
    let compte = compte_du_jeton(jeton);
    // SAFETY: la poignée ouverte ci-dessus, refermée une seule fois. Un refus n'y change rien.
    unsafe { CloseHandle(jeton) }.unwrap_or_default();
    compte
}

fn compte_du_jeton(jeton: HANDLE) -> Option<Compte> {
    let nombre = |quoi| lire_jeton(jeton, quoi)?.first().map(|n| n & u64::from(u32::MAX));
    let qui = lire_jeton(jeton, TokenUser)?;
    // SAFETY: `TokenUser` commence par un `TOKEN_USER`, plus petit que le tampon, aligné comme un
    // pointeur ; le SID qu'il désigne est dans ce même tampon, gardé jusqu'à la fin de la fonction.
    let sid = unsafe { (*qui.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    let de_windows = [WinLocalSystemSid, WinLocalServiceSid, WinNetworkServiceSid]
        .into_iter()
        // SAFETY: le SID que Windows vient de rendre, encore vivant.
        .any(|connu| unsafe { IsWellKnownSid(sid, connu) }.as_bool());
    // Les programmes de l'utilisateur ne tournent jamais dans la session 0.
    if de_windows || nombre(TokenSessionId)? == 0 {
        return Some(Compte::Service);
    }
    let elevation = i32::try_from(nombre(TokenElevationType)?).ok()?;
    if TOKEN_ELEVATION_TYPE(elevation) == TokenElevationTypeFull {
        return Some(Compte::Eleve);
    }
    Some(Compte::Utilisateur)
}

/// Ce que dit un jeton, dans un tampon aligné comme un pointeur et qui ne change pas de place : ce
/// qu'il contient peut s'y désigner soi-même.
fn lire_jeton(jeton: HANDLE, quoi: TOKEN_INFORMATION_CLASS) -> Option<Vec<u64>> {
    let mut tampon = vec![0u64; 32];
    let place = u32::try_from(size_of_val(tampon.as_slice())).ok()?;
    let mut ecrit = 0;
    // SAFETY: un tampon local, passé avec sa taille en octets.
    let fait = unsafe {
        GetTokenInformation(
            jeton,
            quoi,
            Some(tampon.as_mut_ptr().cast()),
            place,
            &raw mut ecrit,
        )
    };
    fait.is_ok().then_some(tampon)
}

/// Le nom complet d'un compte de ce PC.
pub(super) fn nom_complet(session: &str) -> Option<String> {
    let mut rendu: *mut u8 = std::ptr::null_mut();
    // SAFETY: un texte fini par un zéro, gardé jusqu'à la fin de l'appel ; `rendu` reçoit un
    // tampon de Windows, libéré plus bas.
    let code = unsafe { NetUserGetInfo(PCWSTR::null(), &HSTRING::from(session), 10, &raw mut rendu) };
    if rendu.is_null() {
        return None;
    }
    let complet = (code == NERR_Success).then(|| {
        // SAFETY: le niveau 10 demandé rend un `USER_INFO_10`, aligné par Windows.
        let texte = unsafe { (*rendu.cast::<USER_INFO_10>()).usri10_full_name };
        if texte.is_null() {
            String::new()
        } else {
            // SAFETY: un texte du même tampon, fini par un zéro.
            String::from_utf16_lossy(unsafe { texte.as_wide() })
        }
    });
    // SAFETY: ce tampon vient de Windows et n'est plus lu.
    unsafe { NetApiBufferFree(Some(rendu.cast_const().cast())) };
    complet.filter(|n| !n.is_empty())
}

/// Un nom que Windows écrit dans un tampon, fini par un zéro.
fn nom(demander: impl FnOnce(PWSTR, *mut u32) -> bool) -> Option<String> {
    let mut taille = NOM_MAX;
    let mut tampon = vec![0u16; usize::try_from(taille).ok()?];
    if !demander(PWSTR(tampon.as_mut_ptr()), &raw mut taille) {
        return None;
    }
    let fin = tampon.iter().position(|x| *x == 0)?;
    let texte = String::from_utf16_lossy(tampon.get(..fin)?);
    (!texte.is_empty()).then_some(texte)
}
