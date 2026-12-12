//! La page commune « À propos » : le logo, le nom, la version et ce que fait le logiciel,
//! la licence, les cartes propres au logiciel, puis les crédits.

use std::time::Instant;

use egui::RichText;

use super::Parametres;
use crate::dessin::couleur::couleur;
use crate::dessin::polices::semibold;
use crate::dessin::{self, Genre, bouton, carte, carte_info, titre_section};
use crate::mesures::{CARTE_ECART_ICONE, CARTE_HAUT_TEXTE, CARTE_HAUTEUR};
use crate::textes::remplir;
use crate::theme::{Palette, TAILLE_PETIT};
use crate::{Communs, Reglages, cles, icones};

impl Parametres {
    /// `maintenant` : l'heure de l'image, qui date ce que le logiciel ajoute à la page.
    pub(super) fn page_a_propos(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        l: &dyn Reglages,
        c: &Communs,
        maintenant: Instant,
    ) {
        let id = l.identite();
        let t = self.textes.clone();
        // Le logo, le nom et la version, puis ce que fait le logiciel.
        dessin::cadre_carte(p).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.set_min_height(CARTE_HAUTEUR);
                self.logo(ui, p, l);
                ui.add_space(CARTE_ECART_ICONE);
                ui.vertical(|ui| {
                    ui.add_space(CARTE_HAUT_TEXTE);
                    ui.label(
                        RichText::new(format!("{} {}", id.nom, id.version))
                            .font(semibold(crate::theme::TAILLE_TEXTE)),
                    );
                    if !id.description.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(dessin::insecables(&id.description))
                                    .size(TAILLE_PETIT)
                                    .color(couleur(p.texte_secondaire)),
                            )
                            .wrap(),
                        );
                    }
                });
            });
        });
        let sous_licence = remplir(t.sous_licence, &[&id.nom, &id.licence]);
        if c.fichier_licences {
            carte(ui, p, icones::LICENCE, t.licence, &sous_licence, |ui| {
                if bouton(ui, p, None, t.voir_licences, Genre::Normal).clicked() {
                    l.action(cles::LICENCES);
                }
            });
        } else {
            carte_info(ui, p, icones::LICENCE, t.licence, &sous_licence);
        }
        // Les cartes propres au logiciel, avant les crédits.
        self.avec_contexte(ui, p, l, maintenant, |l, ui, c| l.dessiner_a_propos(ui, c));
        if !c.credits.is_empty() {
            titre_section(ui, t.credits);
            dessin::cadre_carte(p).show(ui, |ui| {
                ui.set_width(ui.available_width());
                for cr in &c.credits {
                    // Un nom long passe à la ligne au lieu de déborder.
                    ui.horizontal_wrapped(|ui| {
                        ui.label(&cr.nom);
                        ui.label(RichText::new(&cr.licence).color(couleur(p.texte_secondaire)));
                    });
                }
            });
        }
    }
}
