//! Le menu gris de Windows : celui d'une icône de la zone, et le menu de secours de l'icône seule.

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, HMENU, MENU_ITEM_FLAGS, MF_CHECKED, MF_GRAYED, MF_POPUP,
    MF_SEPARATOR, MF_STRING, PostMessageW, SetForegroundWindow, SetMenuDefaultItem, TPM_BOTTOMALIGN,
    TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
};
use windows::core::{HSTRING, PCWSTR};

use super::super::decodage::{LigneMenu, cles, texte_menu};
use super::Zone;
use crate::bords::ignorer::ignorer;

impl Zone {
    /// Le menu gris de Windows au point `point` (pixels réels), jusqu'au choix : la clé de
    /// la ligne choisie, ou `None`. Les « & » des textes sont doublés ici. La boucle des
    /// messages tourne pendant que le menu est ouvert (les gestes arrivent ensuite par
    /// [`Zone::evenements`]).
    pub fn menu_windows(&self, point: [i32; 2], lignes: &[LigneMenu]) -> Option<String> {
        self.menu_windows_complet(point, lignes, None, "TrackPopupMenu (menu de la zone)")
    }

    /// [`Zone::menu_windows`], avec la ligne par défaut (en gras) de clé `defaut`, et le nom
    /// de la boucle imbriquée pour la sonde.
    pub(crate) fn menu_windows_complet(
        &self,
        point: [i32; 2],
        lignes: &[LigneMenu],
        defaut: Option<&str>,
        etiquette: &'static str,
    ) -> Option<String> {
        let mut toutes = Vec::new();
        cles(lignes, &mut toutes);
        // SAFETY: menus créés, remplis de chaînes vivantes pendant chaque appel, affichés
        // puis détruits ici (DestroyMenu détruit aussi les sous-menus) ; la fenêtre est celle
        // de ce fil.
        let choix = unsafe {
            let Ok(m) = CreatePopupMenu() else {
                return None;
            };
            let mut n = 0usize;
            remplir(m, lignes, defaut, &mut n);
            ignorer(
                SetForegroundWindow(self.fenetre),
                "refusé : le menu s'ouvre quand même",
            );
            let _imbriquee = crate::sonde::imbriquee(etiquette);
            let c = TrackPopupMenu(
                m,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                point[0],
                point[1],
                None,
                self.fenetre,
                None,
            )
            .0 as usize;
            // Recommandé par Windows : que le menu se ferme bien au clic suivant ailleurs.
            ignorer(
                PostMessageW(Some(self.fenetre), WM_NULL, WPARAM(0), LPARAM(0)),
                "refusé : le menu se ferme un clic plus tard",
            );
            ignorer(DestroyMenu(m), "menu déjà détruit");
            c
        };
        let cle = toutes.get(choix.checked_sub(1)?)?;
        (!cle.is_empty()).then(|| cle.clone())
    }
}

/// Remplit un menu de Windows ; les lignes à choisir sont numérotées à partir de 1 dans
/// l'ordre de [`cles`]. La ligne de clé `defaut` est la ligne par défaut (en gras).
///
/// # Safety
/// `m` est un menu vivant de ce fil.
unsafe fn remplir(m: HMENU, lignes: &[LigneMenu], defaut: Option<&str>, n: &mut usize) {
    for l in lignes {
        match l {
            LigneMenu::Trait => {
                // SAFETY: voir la fonction.
                ignorer(
                    unsafe { AppendMenuW(m, MF_SEPARATOR, 0, PCWSTR::null()) },
                    "refusée : le menu s'ouvre sans ce trait",
                );
            }
            LigneMenu::Choix {
                cle,
                texte,
                coche,
                actif,
            } => {
                *n += 1;
                let mut f: MENU_ITEM_FLAGS = MF_STRING;
                if *coche {
                    f |= MF_CHECKED;
                }
                if !*actif {
                    f |= MF_GRAYED;
                }
                // SAFETY: voir la fonction ; la chaîne vit pendant l'appel.
                ignorer(
                    unsafe { AppendMenuW(m, f, *n, &HSTRING::from(texte_menu(texte))) },
                    "refusée : le menu s'ouvre sans cette ligne",
                );
                if defaut.is_some_and(|d| d == cle) {
                    // SAFETY: voir la fonction ; `*n` est le numéro de la ligne ajoutée.
                    ignorer(
                        unsafe { SetMenuDefaultItem(m, *n as u32, 0) },
                        "refusé : la ligne n'est pas en gras",
                    );
                }
            }
            LigneMenu::Sous { texte, actif, lignes } => {
                // SAFETY: sous-menu créé ici, rattaché à `m` (détruit avec lui).
                let Ok(s) = (unsafe { CreatePopupMenu() }) else {
                    continue;
                };
                // SAFETY: `s` est vivant.
                unsafe { remplir(s, lignes, defaut, n) };
                let mut f: MENU_ITEM_FLAGS = MF_STRING | MF_POPUP;
                if !*actif {
                    f |= MF_GRAYED;
                }
                // SAFETY: voir la fonction.
                ignorer(
                    unsafe { AppendMenuW(m, f, s.0 as usize, &HSTRING::from(texte_menu(texte))) },
                    "refusé : le menu s'ouvre sans ce sous-menu",
                );
            }
        }
    }
}
