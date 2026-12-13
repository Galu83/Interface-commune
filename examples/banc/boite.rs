//! La boîte « Enregistrer sous » de Windows, pilotée par UI Automation : elle est à Windows, UIA
//! la voit (les fenêtres d'egui, sans AccessKit, ne se lisent pas ainsi).

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationInvokePattern,
    IUIAutomationValuePattern, TreeScope_Descendants, UIA_InvokePatternId, UIA_ValuePatternId,
};
use windows::core::BSTR;

pub struct Uia(IUIAutomation);

impl Uia {
    pub fn new() -> Option<Uia> {
        // SAFETY: COM pour ce fil (le fil principal du banc), puis l'objet UIA de Windows.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            CoCreateInstance::<_, IUIAutomation>(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
                .ok()
                .map(Uia)
        }
    }

    /// L'élément de la boîte qui porte ce numéro d'automatisation (« 1001 » : le nom du fichier,
    /// « 1 » : Enregistrer, « 2 » : Annuler).
    fn element(&self, boite: isize, id: &str) -> Option<IUIAutomationElement> {
        // SAFETY: objets COM comptés par le crate `windows` ; la boîte est une fenêtre de `demo`.
        unsafe {
            let racine = self.0.ElementFromHandle(HWND(boite as *mut _)).ok()?;
            let vrai = self.0.CreateTrueCondition().ok()?;
            let tous = racine.FindAll(TreeScope_Descendants, &vrai).ok()?;
            let n = tous.Length().ok()?;
            (0..n)
                .filter_map(|i| tous.GetElement(i).ok())
                .find(|e| e.CurrentAutomationId().map(|a| a == id).unwrap_or_default())
        }
    }

    /// Le texte du champ « Nom du fichier ».
    pub fn nom(&self, boite: isize) -> Option<String> {
        let e = self.element(boite, "1001")?;
        // SAFETY: voir `element`.
        unsafe {
            let v: IUIAutomationValuePattern = e.GetCurrentPatternAs(UIA_ValuePatternId).ok()?;
            v.CurrentValue().ok().map(|b| b.to_string())
        }
    }

    /// Écrit dans le champ « Nom du fichier ».
    pub fn ecrire_nom(&self, boite: isize, texte: &str) -> bool {
        let Some(e) = self.element(boite, "1001") else {
            return false;
        };
        // SAFETY: voir `element`.
        unsafe {
            e.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                .and_then(|v| v.SetValue(&BSTR::from(texte)))
                .is_ok()
        }
    }

    /// Appuie sur un bouton de la boîte (« 1 » : Enregistrer, « 2 » : Annuler).
    pub fn appuyer(&self, boite: isize, id: &str) -> bool {
        let Some(e) = self.element(boite, id) else {
            return false;
        };
        // SAFETY: voir `element`.
        unsafe {
            e.GetCurrentPatternAs::<IUIAutomationInvokePattern>(UIA_InvokePatternId)
                .and_then(|i| i.Invoke())
                .is_ok()
        }
    }
}
