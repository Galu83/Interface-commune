//! Une image des autres fenêtres, à chaque image de la fenêtre principale : les dessiner, créer
//! celles qui attendent, fermer celles qui le demandent.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use egui::ViewportId;

use ic_coeur::gestes::attentes::{
    CREATIONS_MAX, SUIVI_APRES_CHANGEMENT_D_AFFICHAGE, abandonner_la_creation, attente_du_nouvel_essai,
};

use super::delais::depuis_le_changement;
use super::fenetre::Apres;
use super::registre::Partagee;
use super::{AutresFenetres, id_de};
use crate::bords::ignorer::ignorer;
use crate::bords::verrou::verrou;
use crate::theme::Palette;

impl AutresFenetres {
    /// L'attente due aux destructions en cours, maintenant.
    pub(super) fn attente_destruction(&self) -> Option<Duration> {
        #[cfg(windows)]
        let existe = crate::systeme::fenetre_existe;
        #[cfg(not(windows))]
        let existe = |_: isize| false;
        verrou(&self.destructions).attente(Instant::now(), existe)
    }

    /// Dessine les fenêtres ouvertes, à chaque image de la fenêtre principale, et ferme celles
    /// qui le demandent. Aucun verrou n'est tenu pendant le dessin d'un contenu : il peut
    /// ouvrir ou fermer d'autres fenêtres.
    pub fn montrer(&self, ctx: &egui::Context, palette: &Palette) {
        self.suivre_la_boucle(ctx);
        // Une fenêtre retirée qui n'a pas encore disparu : constatée dès qu'elle disparaît, sans
        // attendre un clic.
        if let Some(d) = self.attente_destruction() {
            self.reveiller_dans(d);
        }
        // Les fenêtres ouvertes et les fenêtres gardées, relevées ensemble : une ouverture venue
        // d'un autre fil est dans l'une ou dans l'autre (C-131).
        let (ouvertes, garees, partantes) = {
            let mut r = verrou(&self.registre);
            let ouvertes: Vec<(String, Partagee)> =
                r.fenetres.iter().map(|(c, f)| (c.clone(), f.clone())).collect();
            let partantes = std::mem::take(&mut r.partantes);
            (ouvertes, self.relever_le_garage(), partantes)
        };
        // Les fenêtres fermées par leur poignée sont rangées d'abord (C-134).
        for (cle, f) in &partantes {
            self.partie(ctx, cle, f, false);
        }
        // Les fenêtres montrées à egui dans cette image : jamais deux fois.
        let mut vues = Vec::new();
        for (cle, f) in ouvertes {
            if partantes.iter().any(|(c, _)| *c == cle) && !f.marques.a_reprendre.load(Ordering::Acquire) {
                // Elle remplace une fenêtre rangée à l'instant, du même nom pour egui : dessinée à
                // l'image suivante (déjà demandée). Sauf si elle reprend une fenêtre gardée :
                // celle-ci doit être montrée à chaque image, et ne l'a pas été par la rangée (une
                // fenêtre gardée sous cette clé, c'est que la rangée n'en a jamais eu).
                continue;
            }
            if self.faire_une_image(ctx, &cle, &f, palette) {
                vues.push(cle);
            }
        }
        self.garder(ctx, garees.into_iter().filter(|g| !vues.contains(&g.cle)));
    }

    /// L'image d'une fenêtre ouverte : dessinée, fermée, ou laissée à plus tard. Vrai si elle a
    /// été montrée à egui.
    fn faire_une_image(&self, ctx: &egui::Context, cle: &str, f: &Partagee, palette: &Palette) -> bool {
        if verrou(&self.registre).oter_si_voulu(cle, f) {
            self.partie(ctx, cle, f, false);
            return false;
        }
        self.raccorder(cle, f);
        // Relue pour chaque fenêtre : une destruction a pu être décidée dans cette image.
        let destruction = self.attente_destruction();
        if let Some(d) = f.marques.attente(Instant::now(), destruction) {
            // Création différée (nouvel essai, destruction en cours, changement
            // d'affichage) : `show_viewport_immediate` n'est PAS appelée pour cette
            // fenêtre dans cette image (une fenêtre jamais dessinée n'existe pas encore
            // pour egui : rien n'est détruit), et un réveil par message la reprend.
            self.reveiller_dans(d);
            return false;
        }
        verrou(&f.suite).image_commencee();
        if self.dessiner(ctx, cle, f, palette) == Apres::Fermer {
            // Fermée par son contenu (ou jamais créée) : ôtée tout de suite, une ouverture de
            // la même clé en fait une neuve, celle demandée entre-temps comprise (C-134).
            verrou(&self.registre).oter(cle, f);
            self.partie(ctx, cle, f, true);
        } else {
            // Elle reste : une ouverture demandée avant cette image est servie. Lâchée à la
            // sortie, une fois le verrou rendu.
            let _servie = verrou(&f.suite).servie();
        }
        true
    }

    /// Dessine la fenêtre ; sa création surveillée, son premier dessin mesuré.
    fn dessiner(&self, ctx: &egui::Context, cle: &str, f: &Partagee, palette: &Palette) -> Apres {
        let premiere = f.avec(|g| g.images == 0 && !g.montree).unwrap_or(false);
        let debut = Instant::now();
        // La création de la fenêtre se passe dans cet appel : le chien de garde écrit
        // au journal celle qui ne finit pas.
        let _creation = premiere.then(|| crate::sonde::creation(cle));
        let apres = self.image_ou_essai(ctx, cle, f, palette);
        // Le premier dessin après un changement d'affichage, mesuré (la reprise s'est
        // bien passée, ou non).
        if premiere
            && let Some(depuis) = depuis_le_changement()
            && depuis < SUIVI_APRES_CHANGEMENT_D_AFFICHAGE
            && f.avec(|g| g.images > 0) == Some(true)
        {
            crate::sonde::noter(format!(
                "Fenêtre « {cle} » : premier dessin après le changement d'affichage de Windows : {} ms (le changement date de {} ms).",
                debut.elapsed().as_millis(),
                depuis.as_millis()
            ));
        }
        apres
    }

    /// Une image de la fenêtre ; si eframe n'a pas pu la créer, un nouvel essai plus tard.
    ///
    /// Quand eframe ne peut pas créer la fenêtre de Windows ou son contexte OpenGL (Windows
    /// refait l'affichage : un écran retiré ou rendu, une carte graphique qui se relance), il
    /// rend la main sans dessiner, et egui panique (« the user callback was never called »).
    /// Sans ce garde-fou, la panique emportait toute la boucle des fenêtres (le volet et le
    /// petit menu étaient recréés, à froid, au milieu du changement d'affichage). Ici, la
    /// fenêtre attend [`attente_du_nouvel_essai`] et réessaie ; après [`CREATIONS_MAX`] échecs de suite,
    /// elle est fermée. Une panique du contenu lui-même (son dessin a commencé) suit son cours ;
    /// la fenêtre en garde la trace.
    fn image_ou_essai(&self, ctx: &egui::Context, cle: &str, f: &Partagee, palette: &Palette) -> Apres {
        // `None` : déjà en main, un contenu fait dessiner les fenêtres pendant son propre dessin.
        let Some(constructeur) = f.avec(|g| g.ouverture.constructeur()) else {
            return Apres::Garder;
        };
        let dessinee = std::cell::Cell::new(false);
        let r = catch_unwind(AssertUnwindSafe(|| {
            ctx.show_viewport_immediate(id_de(cle), constructeur, |ui, classe| {
                dessinee.set(true);
                f.avec(|g| g.image(ui, classe, palette, &f.marques))
                    .unwrap_or(Apres::Garder)
            })
        }));
        match r {
            Ok(apres) => {
                f.avec(|g| g.ratees = 0);
                *verrou(&f.marques.pas_avant) = None;
                apres
            }
            Err(p) if dessinee.get() => {
                // Elle emporte la boucle : deux fois de suite, elle sera fermée (C-143).
                f.marques.fautive();
                resume_unwind(p)
            }
            Err(_) => self.creation_ratee(cle, f),
        }
    }

    /// eframe n'a pas pu créer la fenêtre : un nouvel essai plus tard, ou fermée.
    fn creation_ratee(&self, cle: &str, f: &Partagee) -> Apres {
        ignorer(
            crate::sonde::lieu_de_la_derniere_panique(),
            "panique rattrapée : son lieu ne doit pas être pris, plus tard, pour celui d'une autre",
        );
        let compter = f.avec(|g| {
            g.ratees = g.ratees.saturating_add(1);
            g.ratees
        });
        let Some(n) = compter else {
            return Apres::Garder;
        };
        let attente = attente_du_nouvel_essai(n);
        *verrou(&f.marques.pas_avant) = Some(Instant::now() + attente);
        if abandonner_la_creation(n) {
            crate::sonde::noter(format!(
                "Fenêtre « {cle} » : Windows n'a pas pu la créer ({n} essais de suite) ; fermée."
            ));
            Apres::Fermer
        } else {
            crate::sonde::noter(format!(
                "Fenêtre « {cle} » : Windows n'a pas pu la créer (essai {n} sur {CREATIONS_MAX}) ; nouvel essai dans {} ms.",
                attente.as_millis()
            ));
            self.reveiller_dans(attente);
            Apres::Garder
        }
    }

    /// Une fenêtre ôtée de la liste des ouvertes : son contenu l'apprend ; sa fenêtre de Windows
    /// est gardée cachée (C-131) ou laissée à egui, qui la détruit. `vue` : elle a été montrée à
    /// egui dans cette image. La fenêtre principale refait une image : la fenêtre fermée y est
    /// gardée, ou n'y est plus.
    fn partie(&self, ctx: &egui::Context, cle: &str, f: &Partagee, vue: bool) {
        f.marques.presence(false);
        f.avec(|f| {
            if !f.consulte {
                ignorer(
                    f.contenu.peut_fermer(true),
                    "fermée par le logiciel ou par son contenu : le refus ne compte pas",
                );
            }
            let place = f.place();
            self.ranger(ctx, cle, f, vue);
            f.contenu.fermee(place);
        });
        ctx.request_repaint_of(ViewportId::ROOT);
    }
}
