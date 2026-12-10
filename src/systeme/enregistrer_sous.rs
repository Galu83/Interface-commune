//! La boîte « Enregistrer sous » de Windows. Elle tient ses propres messages pendant qu'elle est
//! ouverte : à appeler sur un fil à part, jamais sur celui des fenêtres.

use std::path::PathBuf;

use windows::Win32::Foundation::{ERROR_CANCELLED, HWND};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FileSaveDialog, IFileSaveDialog,
    SIGDN_FILESYSPATH,
};
use windows::core::{HSTRING, PCWSTR, w};

/// Demande où enregistrer un fichier texte ; `nom` : le nom proposé, `genre` : comment la boîte
/// appelle un fichier texte. `Ok(None)` : l'utilisateur annule. `Err` : la boîte n'a pas pu
/// s'ouvrir. `proprietaire` : la fenêtre (HWND) que la boîte recouvre et bloque. Le fichier
/// n'entre pas dans les documents récents de Windows.
pub(crate) fn demander(
    proprietaire: Option<isize>,
    nom: &str,
    genre: &str,
) -> windows::core::Result<Option<PathBuf>> {
    // SAFETY: COM est initialisé pour ce fil, et rendu à la fin s'il l'a été ici.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.is_ok();
    let choisi = montrer(proprietaire, nom, genre);
    if com {
        // SAFETY: va avec le `CoInitializeEx` réussi plus haut, sur le même fil ; les objets COM de
        // `montrer` sont déjà lâchés.
        unsafe { CoUninitialize() };
    }
    choisi
}

fn montrer(proprietaire: Option<isize>, nom: &str, genre: &str) -> windows::core::Result<Option<PathBuf>> {
    let genre = HSTRING::from(genre);
    let filtres = [COMDLG_FILTERSPEC {
        pszName: PCWSTR(genre.as_ptr()),
        pszSpec: w!("*.txt"),
    }];
    // SAFETY: COM est initialisé pour ce fil (`demander`) ; la boîte et ce qu'elle rend sont des
    // objets COM comptés par le crate `windows` ; les chaînes vivent pendant chaque appel ; le
    // texte rendu par `GetDisplayName` est copié, puis libéré une seule fois. La fenêtre
    // propriétaire est celle du logiciel (Windows refuse une fenêtre disparue).
    unsafe {
        let boite: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
        let options = boite.GetOptions()?;
        boite.SetOptions(options | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_DONTADDTORECENT)?;
        boite.SetFileTypes(&filtres)?;
        boite.SetDefaultExtension(w!("txt"))?;
        boite.SetFileName(&HSTRING::from(nom))?;
        if let Err(e) = boite.Show(proprietaire.map(|h| HWND(h as *mut _))) {
            return if e.code() == ERROR_CANCELLED.to_hresult() {
                Ok(None)
            } else {
                Err(e)
            };
        }
        let texte = boite.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let chemin = texte.to_string();
        CoTaskMemFree(Some(texte.0 as *const _));
        Ok(Some(PathBuf::from(chemin?)))
    }
}
