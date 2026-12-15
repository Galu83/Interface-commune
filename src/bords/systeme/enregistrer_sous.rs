//! La boîte « Enregistrer sous » de Windows. Elle tient ses propres messages pendant qu'elle est
//! ouverte : à appeler sur un fil à part, jamais sur celui des fenêtres.

use std::path::PathBuf;

use windows::Win32::Foundation::ERROR_CANCELLED;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOLDERID_Downloads, FOS_DONTADDTORECENT, FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FileSaveDialog,
    IFileSaveDialog, IShellItem, KF_FLAG_DEFAULT, SHGetKnownFolderItem, SIGDN_FILESYSPATH,
};
use windows::core::{HSTRING, PCWSTR, w};

use super::fenetre::hwnd;

/// Demande où enregistrer un fichier texte ; `nom` : le nom proposé, `genre` : comment la boîte
/// appelle un fichier texte. `Ok(None)` : l'utilisateur annule. `Err` : la boîte n'a pas pu
/// s'ouvrir. La première fois, la boîte propose le dossier Téléchargements ; ensuite, Windows y
/// remet le dernier dossier choisi. `proprietaire` : la fenêtre (HWND) que la boîte recouvre et
/// bloque. Le fichier n'entre pas dans les documents récents de Windows.
pub(crate) fn demander(
    proprietaire: Option<isize>,
    nom: &str,
    genre: &str,
) -> windows::core::Result<Option<PathBuf>> {
    avec_com(|| montrer(proprietaire, nom, genre))
}

/// Fait cela sur ce fil, COM initialisé ; rien de COM ne doit en sortir.
fn avec_com<T>(faire: impl FnOnce() -> T) -> T {
    // SAFETY: COM est initialisé pour ce fil, et rendu à la fin s'il l'a été ici.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }.is_ok();
    let rendu = faire();
    if com {
        // SAFETY: va avec le `CoInitializeEx` réussi plus haut, sur le même fil ; les objets COM de
        // `faire` sont déjà lâchés.
        unsafe { CoUninitialize() };
    }
    rendu
}

/// La boîte, prête à être montrée ; propose-t-elle les Téléchargements ?
fn preparer(nom: &str, genre: &str) -> windows::core::Result<(IFileSaveDialog, bool)> {
    let genre = HSTRING::from(genre);
    let filtres = [COMDLG_FILTERSPEC {
        pszName: PCWSTR(genre.as_ptr()),
        pszSpec: w!("*.txt"),
    }];
    // SAFETY: COM est initialisé pour ce fil (`avec_com`) ; la boîte est un objet COM compté par le
    // crate `windows` ; les chaînes vivent pendant chaque appel.
    unsafe {
        let boite: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
        let options = boite.GetOptions()?;
        boite.SetOptions(options | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_DONTADDTORECENT)?;
        boite.SetFileTypes(&filtres)?;
        boite.SetDefaultExtension(w!("txt"))?;
        boite.SetFileName(&HSTRING::from(nom))?;
        // Refusé, la boîte s'ouvre quand même, là où Windows le veut.
        let propose = proposer_les_telechargements(&boite).is_ok();
        Ok((boite, propose))
    }
}

/// Le dossier proposé tant que Windows n'en a pas retenu un autre pour cette boîte.
fn proposer_les_telechargements(boite: &IFileSaveDialog) -> windows::core::Result<()> {
    // SAFETY: COM est initialisé pour ce fil (`avec_com`) ; un identifiant constant, pour
    // l'utilisateur courant ; le dossier rendu est un objet COM compté par le crate `windows`.
    unsafe {
        let dossier: IShellItem = SHGetKnownFolderItem(&FOLDERID_Downloads, KF_FLAG_DEFAULT, None)?;
        boite.SetDefaultFolder(&dossier)
    }
}

fn montrer(proprietaire: Option<isize>, nom: &str, genre: &str) -> windows::core::Result<Option<PathBuf>> {
    let (boite, _) = preparer(nom, genre)?;
    // SAFETY: COM est initialisé pour ce fil (`avec_com`) ; la boîte et ce qu'elle rend sont des
    // objets COM comptés par le crate `windows` ; le texte rendu par `GetDisplayName` est copié,
    // puis libéré une seule fois. La fenêtre propriétaire est celle du logiciel (Windows refuse une
    // fenêtre disparue).
    unsafe {
        if let Err(e) = boite.Show(proprietaire.map(hwnd)) {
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

#[cfg(test)]
mod essais {
    use super::*;

    /// La boîte se prépare, sans se montrer, et propose les Téléchargements.
    #[test]
    fn la_boite_propose_les_telechargements() {
        let propose = avec_com(|| preparer("Signalement Exemple.txt", "Texte").is_ok_and(|(_, t)| t));
        assert!(propose);
    }
}
