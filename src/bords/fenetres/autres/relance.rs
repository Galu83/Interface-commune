//! La boucle des fenêtres perdue (une panique, une fenêtre fermée par Windows) puis relancée : les
//! fenêtres du logiciel restent, celles de Windows sont mortes avec leur boucle (C-135). La
//! fenêtre dont le dessin a fait perdre la boucle deux fois de suite est fermée (C-143) ; c'est
//! le cœur qui le dit ([`ic_coeur::gestes::secours::Fautes`]).

use std::panic::{AssertUnwindSafe, catch_unwind};

use ic_coeur::gestes::secours::{Relance, phrase_fenetre_fautive};

use super::AutresFenetres;
#[cfg(windows)]
use super::fenetre::PRISES;
use super::registre::Partagee;
use crate::bords::fenetres::supervision::cause_de_panique;
use crate::bords::ignorer::ignorer;
use crate::bords::verrou::verrou;

impl AutresFenetres {
    /// Une autre boucle que la dernière fois (son contexte egui est neuf) : les fenêtres de Windows
    /// sont oubliées, les fenêtres ouvertes sont recréées et montrées (sauf une fenêtre fautive,
    /// fermée), les fenêtres gardées lâchées (C-135).
    pub(super) fn suivre_la_boucle(&self, ctx: &egui::Context) {
        if !self.boucle_relancee(ctx) {
            return;
        }
        let (ouvertes, partantes, garees) = {
            let r = verrou(&self.registre);
            let ouvertes: Vec<(String, Partagee)> =
                r.fenetres.iter().map(|(c, f)| (c.clone(), f.clone())).collect();
            let partantes = r.partantes.clone();
            (ouvertes, partantes, std::mem::take(&mut *verrou(&self.garage)))
        };
        for (_, f) in ouvertes.iter().chain(&partantes) {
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
        for (cle, f) in ouvertes {
            if f.marques.relancer() == Relance::Fermer {
                self.fermer_la_fautive(&cle, f);
            }
        }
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

    /// Ferme une fenêtre dont le dessin a fait perdre la boucle deux fois de suite (C-143) ; une
    /// ouverture de la même clé qui attendait prend sa place (C-134). Son contenu l'apprend comme
    /// d'habitude, puis il est détruit, hors de tout verrou. Il vient de paniquer : chaque appel
    /// est rattrapé, une panique de plus n'emporte pas la relance.
    fn fermer_la_fautive(&self, cle: &str, f: Partagee) {
        verrou(&self.registre).oter(cle, &f);
        crate::sonde::noter(phrase_fenetre_fautive(cle));
        ignorer(
            f.avec(|g| {
                rattraper(cle, || {
                    ignorer(
                        g.contenu.peut_fermer(true),
                        "fermée sans lui demander son avis : le refus ne compte pas",
                    );
                });
                rattraper(cle, || g.contenu.fermee(None));
            }),
            "rien n'est rendu : la fenêtre est fermée, qu'elle ait été trouvée ou non",
        );
        rattraper(cle, || drop(f));
    }
}

/// Fait `quoi` ; une panique est rattrapée et écrite au journal, avec la clé de la fenêtre.
fn rattraper(cle: &str, quoi: impl FnOnce()) {
    if let Err(p) = catch_unwind(AssertUnwindSafe(quoi)) {
        let cause = cause_de_panique(&*p);
        crate::sonde::noter(format!("Fenêtre « {cle} », en se fermant : {cause}."));
    }
}
