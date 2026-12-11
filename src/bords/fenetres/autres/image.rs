//! Une image des autres fenêtres, à chaque image de la fenêtre principale : les dessiner, créer
//! celles qui attendent, fermer celles qui le demandent.

use std::sync::Arc;

use egui::{ViewportBuilder, ViewportId};

use super::delais::{CREATIONS_MAX, NOUVEL_ESSAI, SUIVI_DE_LA_REPRISE, depuis_le_changement};
use super::fenetre::{Apres, PRISES};
use super::registre::Partagee;
use super::{AutresFenetres, id_de};
use crate::bords::verrou::verrou;
use crate::theme::Palette;

impl AutresFenetres {
    /// L'attente due aux destructions en cours, maintenant.
    pub(super) fn attente_destruction(&self) -> Option<std::time::Duration> {
        #[cfg(windows)]
        let existe = crate::systeme::fenetre_existe;
        #[cfg(not(windows))]
        let existe = |_: isize| false;
        verrou(&self.destructions).attente(std::time::Instant::now(), existe)
    }

    /// Dessine les fenêtres ouvertes, à chaque image de la fenêtre principale, et ferme celles
    /// qui le demandent. Aucun verrou n'est tenu pendant le dessin d'un contenu : il peut
    /// ouvrir ou fermer d'autres fenêtres.
    pub fn montrer(&self, ctx: &egui::Context, palette: &Palette) {
        // Une fenêtre retirée qui n'a pas encore disparu : constatée dès qu'elle disparaît, sans
        // attendre un clic.
        let destruction = self.attente_destruction();
        if let Some(d) = destruction {
            self.reveiller_dans(d);
        }
        let liste: Vec<(String, Partagee)> = verrou(&self.registre)
            .fenetres
            .iter()
            .map(|(c, f)| (c.clone(), f.clone()))
            .collect();
        for (cle, f) in liste {
            let builder = verrou(&f).ouverture.constructeur();
            let apres = if verrou(&f).fermer {
                Apres::Fermer
            } else if let Some(d) = verrou(&f).attente(std::time::Instant::now(), destruction) {
                // Création différée (nouvel essai, destruction en cours, changement
                // d'affichage) : `show_viewport_immediate` n'est PAS appelée pour cette
                // fenêtre dans cette image (une fenêtre jamais dessinée n'existe pas encore
                // pour egui : rien n'est détruit), et un réveil par message la reprend.
                self.reveiller_dans(d);
                continue;
            } else {
                let premiere = {
                    let g = verrou(&f);
                    g.images == 0 && !g.montree
                };
                let debut = std::time::Instant::now();
                // La création de la fenêtre se passe dans cet appel : le chien de garde écrit
                // au journal celle qui ne finit pas.
                let _creation = premiere.then(|| {
                    let titre = verrou(&f).titre.clone();
                    crate::sonde::creation(&titre)
                });
                let apres = self.image_ou_essai(ctx, &cle, &f, builder, palette);
                // Le premier dessin après un changement d'affichage, mesuré (la reprise s'est
                // bien passée, ou non).
                if premiere
                    && let Some(depuis) = depuis_le_changement()
                    && depuis < SUIVI_DE_LA_REPRISE
                {
                    let g = verrou(&f);
                    if g.images > 0 {
                        crate::sonde::noter(format!(
                            "Fenêtre « {} » : premier dessin après le changement d'affichage de Windows : {} ms (le changement date de {} ms).",
                            g.titre,
                            debut.elapsed().as_millis(),
                            depuis.as_millis()
                        ));
                    }
                }
                apres
            };
            if apres == Apres::Fermer {
                self.retirer(&cle, &f);
                // La fenêtre principale refait une image : la fenêtre fermée n'y est plus,
                // egui la détruit.
                ctx.request_repaint_of(ViewportId::ROOT);
            }
        }
    }

    /// Une image de la fenêtre ; si eframe n'a pas pu la créer, un nouvel essai plus tard.
    ///
    /// Quand eframe ne peut pas créer la fenêtre de Windows ou son contexte OpenGL (Windows
    /// refait l'affichage : un écran retiré ou rendu, une carte graphique qui se relance), il
    /// rend la main sans dessiner, et egui panique (« the user callback was never called »).
    /// Sans ce garde-fou, la panique emportait toute la boucle des fenêtres (le volet et le
    /// petit menu étaient recréés, à froid, au milieu du changement d'affichage). Ici, la
    /// fenêtre attend [`NOUVEL_ESSAI`] et réessaie ; après [`CREATIONS_MAX`] échecs de suite,
    /// elle est fermée. Une panique du contenu lui-même (son dessin a commencé) suit son cours.
    fn image_ou_essai(
        &self,
        ctx: &egui::Context,
        cle: &str,
        f: &Partagee,
        builder: ViewportBuilder,
        palette: &Palette,
    ) -> Apres {
        let dessinee = std::cell::Cell::new(false);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ctx.show_viewport_immediate(id_de(cle), builder, |ui, classe| {
                dessinee.set(true);
                verrou(f).image(ui, classe, palette)
            })
        }));
        match r {
            Ok(apres) => {
                let mut g = verrou(f);
                g.ratees = 0;
                g.pas_avant = None;
                apres
            }
            Err(p) if dessinee.get() => std::panic::resume_unwind(p),
            Err(_) => {
                // Panique rattrapée : son lieu ne doit pas être pris, plus tard, pour celui
                // d'une autre panique (la sonde le garde pour le journal).
                let _ = crate::sonde::lieu_de_la_derniere_panique();
                let (n, titre) = {
                    let mut g = verrou(f);
                    g.ratees = g.ratees.saturating_add(1);
                    g.pas_avant = Some(std::time::Instant::now() + NOUVEL_ESSAI);
                    (g.ratees, g.titre.clone())
                };
                if n >= CREATIONS_MAX {
                    crate::sonde::noter(format!(
                        "Fenêtre « {titre} » : Windows n'a pas pu la créer ({n} essais de suite) ; fermée."
                    ));
                    Apres::Fermer
                } else {
                    crate::sonde::noter(format!(
                        "Fenêtre « {titre} » : Windows n'a pas pu la créer (essai {n} sur {CREATIONS_MAX}) ; nouvel essai dans {} ms.",
                        NOUVEL_ESSAI.as_millis()
                    ));
                    self.reveiller_dans(NOUVEL_ESSAI);
                    Apres::Garder
                }
            }
        }
    }

    fn retirer(&self, cle: &str, f: &Partagee) {
        {
            let mut r = verrou(&self.registre);
            if r.fenetres.get(cle).is_some_and(|g| Arc::ptr_eq(g, f)) {
                r.fenetres.remove(cle);
            }
        }
        let mut f = verrou(f);
        if !f.consulte {
            // Fermée par le logiciel ou par son contenu : le refus ne compte pas.
            let _ = f.contenu.peut_fermer(true);
        }
        if let Some(h) = f.hwnd {
            verrou(&PRISES).retain(|x| *x != h);
            // egui détruit la fenêtre à la fin de l'image : les créations suivantes attendent.
            verrou(&self.destructions).retiree(h, std::time::Instant::now());
        }
        let place = f.place();
        f.contenu.fermee(place);
    }
}
