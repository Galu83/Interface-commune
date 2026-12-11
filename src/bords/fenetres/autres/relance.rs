//! La boucle des fenêtres perdue (une panique, une fenêtre fermée par Windows) puis relancée : les
//! fenêtres du logiciel restent, celles de Windows sont mortes avec leur boucle (C-135).

use super::AutresFenetres;
#[cfg(windows)]
use super::fenetre::PRISES;
use super::registre::Partagee;
use crate::bords::verrou::verrou;

impl AutresFenetres {
    /// Une autre boucle que la dernière fois (son contexte egui est neuf) : les fenêtres de Windows
    /// sont oubliées, les fenêtres ouvertes sont recréées et montrées, les fenêtres gardées
    /// lâchées (C-135).
    pub(super) fn suivre_la_boucle(&self, ctx: &egui::Context) {
        if !self.boucle_relancee(ctx) {
            return;
        }
        let (fenetres, garees) = {
            let r = verrou(&self.registre);
            let partantes = r.partantes.iter().map(|(_, f)| f.clone());
            let fenetres: Vec<Partagee> = r.fenetres.values().cloned().chain(partantes).collect();
            (fenetres, std::mem::take(&mut *verrou(&self.garage)))
        };
        for f in &fenetres {
            let hwnd = f.avec(|g| g.oublier_windows()).flatten();
            f.marques.oubliee();
            if let Some(h) = hwnd {
                self.detruite(h);
            }
        }
        for (_, g) in garees.toutes() {
            self.detruite(g.hwnd);
        }
        #[cfg(windows)]
        verrou(&PRISES).retain(|h| crate::systeme::fenetre_existe(*h));
    }

    /// Cette boucle remplace-t-elle celle qui a dessiné la dernière fois ?
    fn boucle_relancee(&self, ctx: &egui::Context) -> bool {
        // L'ancien contexte est lâché à la sortie, le verrou rendu.
        let ancienne = {
            let mut b = verrou(&self.boucle);
            if b.as_ref() == Some(ctx) {
                return false;
            }
            b.replace(ctx.clone())
        };
        ancienne.is_some()
    }
}
