//! La page commune « Général » : démarrage avec Windows, langue, notifications, les cartes
//! propres au logiciel, le journal (et « Effacer » avec confirmation), puis « Rétablir les
//! réglages par défaut ».

use std::time::Instant;

use super::Parametres;
use crate::dessin::{
    Genre, bouton, carte, carte_large, interrupteur_ecrit, place_des_boutons, sensible, titre_section,
};
use crate::parametres::modele::Valeur;
use crate::theme::Palette;
use crate::{Communs, Reglages, cles, icones};

impl Parametres {
    /// Le « Non » d'une question ; vrai : cliqué. L'utilisateur du clavier a ouvert la question par
    /// un bouton qui n'est plus là : le focus vient ici, au choix sûr, jamais au « oui ». Son propre
    /// numéro : la question refermée, une touche tenue n'active pas le bouton qui prend sa place.
    fn bouton_non(&mut self, ui: &mut egui::Ui, p: &Palette) -> bool {
        let non = self.textes.non;
        let r = ui
            .push_id("non", |ui| bouton(ui, p, None, non, Genre::Normal))
            .inner;
        if std::mem::take(&mut self.focus_non) {
            r.request_focus();
        }
        r.clicked()
    }

    /// Toute la page, de haut en bas.
    /// `maintenant` : l'heure de l'image, qui date chaque réglage changé.
    pub(super) fn page_general(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        l: &dyn Reglages,
        c: &Communs,
        maintenant: Instant,
    ) {
        self.demarrage(ui, p, l, c, maintenant);
        self.langue(ui, p, l, c, maintenant);
        self.notifications(ui, p, l, c, maintenant);
        // Les cartes propres au logiciel, avant le journal.
        self.avec_contexte(ui, p, l, maintenant, |l, ui, c| l.dessiner_general(ui, c));
        self.journal(ui, p, l, c);
        self.journal_detaille(ui, p, l, c, maintenant);
        self.remise_a_zero(ui, p, l);
    }

    /// « Démarrer avec Windows » : grisé, avec la raison, quand c'est interdit.
    fn demarrage(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        l: &dyn Reglages,
        c: &Communs,
        maintenant: Instant,
    ) {
        let Some(actif) = c.demarrage else {
            return;
        };
        let t = self.textes.clone();
        let mut v = actif;
        let bloque = c.demarrage_bloque.as_deref();
        carte(
            ui,
            p,
            icones::DEMARRAGE,
            t.demarrer_avec_windows,
            bloque.unwrap_or(t.demarrer_explication),
            |ui| {
                ui.add_enabled_ui(bloque.is_none(), |ui| {
                    interrupteur_ecrit(ui, p, &t, &mut v);
                });
            },
        );
        if v != actif {
            self.changer_a(
                l,
                cles::DEMARRAGE,
                t.demarrer_avec_windows,
                Valeur::Booleen(actif),
                Valeur::Booleen(v),
                maintenant,
            );
        }
    }

    /// La langue du logiciel, dans une liste.
    fn langue(&mut self, ui: &mut egui::Ui, p: &Palette, l: &dyn Reglages, c: &Communs, maintenant: Instant) {
        let Some((langue, langues)) = &c.langue else {
            return;
        };
        let t = self.textes.clone();
        let mut choix = langue.clone();
        carte(ui, p, icones::LANGUE, t.langue, t.langue_explication, |ui| {
            egui::ComboBox::from_id_salt("langue")
                .selected_text(choix.clone())
                .width(170.0)
                .show_ui(ui, |ui| {
                    for x in langues {
                        ui.selectable_value(&mut choix, x.clone(), x);
                    }
                });
        });
        if choix != *langue {
            self.changer_a(
                l,
                cles::LANGUE,
                t.langue,
                Valeur::Texte(langue.clone()),
                Valeur::Texte(choix),
                maintenant,
            );
        }
    }

    /// Les notifications, et « Essayer » si le logiciel le propose.
    fn notifications(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        l: &dyn Reglages,
        c: &Communs,
        maintenant: Instant,
    ) {
        let Some(actif) = c.notifications else {
            return;
        };
        let t = self.textes.clone();
        let mut v = actif;
        carte(
            ui,
            p,
            icones::NOTIFICATIONS,
            t.notifications,
            t.notifications_explication,
            |ui| {
                interrupteur_ecrit(ui, p, &t, &mut v);
                if c.notifications_essai && bouton(ui, p, None, t.essayer, Genre::Normal).clicked() {
                    l.action(cles::NOTIFICATIONS_ESSAYER);
                }
            },
        );
        if v != actif {
            self.changer_a(
                l,
                cles::NOTIFICATIONS,
                t.notifications,
                Valeur::Booleen(actif),
                Valeur::Booleen(v),
                maintenant,
            );
        }
    }

    /// « Ouvrir le journal », et « Effacer le journal » avec sa confirmation.
    fn journal(&mut self, ui: &mut egui::Ui, p: &Palette, l: &dyn Reglages, c: &Communs) {
        let t = self.textes.clone();
        if self.confirmer_effacer {
            carte_large(
                ui,
                p,
                icones::JOURNAL,
                t.effacer_journal_question,
                t.effacer_journal_explication,
                crate::mesures::CARTE_PLACE_QUESTION,
                |ui| {
                    if self.bouton_non(ui, p) {
                        self.confirmer_effacer = false;
                    }
                    if sensible(ui, |ui| bouton(ui, p, None, t.oui_effacer, Genre::Danger)).clicked() {
                        self.confirmer_effacer = false;
                        l.action(cles::JOURNAL_EFFACER);
                    }
                },
            );
        } else {
            // La place se mesure sur les boutons montrés : « Effacer le journal » en plus ne tient
            // pas dans celle d'un contrôle simple, et recouvrirait la fin de l'explication.
            let mut boutons = vec![(None, t.ouvrir_le_journal)];
            if c.journal_effacable {
                boutons.push((None, t.effacer_le_journal));
            }
            let place = place_des_boutons(ui, &boutons);
            carte_large(
                ui,
                p,
                icones::JOURNAL,
                t.journal,
                t.journal_explication,
                place,
                |ui| {
                    if bouton(ui, p, None, t.ouvrir_le_journal, Genre::Normal).clicked() {
                        l.action(cles::JOURNAL);
                    }
                    if c.journal_effacable {
                        let r = bouton(ui, p, None, t.effacer_le_journal, Genre::Danger);
                        if r.clicked() {
                            self.confirmer_effacer = true;
                            self.focus_non = r.has_focus();
                        }
                    }
                },
            );
        }
    }

    /// Le journal détaillé, si le logiciel le propose.
    fn journal_detaille(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        l: &dyn Reglages,
        c: &Communs,
        maintenant: Instant,
    ) {
        let Some(actif) = c.journal_detaille else {
            return;
        };
        let t = self.textes.clone();
        let mut v = actif;
        carte(
            ui,
            p,
            icones::JOURNAL,
            t.journal_detaille,
            t.journal_detaille_explication,
            |ui| {
                interrupteur_ecrit(ui, p, &t, &mut v);
            },
        );
        if v != actif {
            self.changer_a(
                l,
                cles::JOURNAL_DETAILLE,
                t.journal_detaille,
                Valeur::Booleen(actif),
                Valeur::Booleen(v),
                maintenant,
            );
        }
    }

    /// « Remise à zéro » : « Rétablir les réglages par défaut », avec sa confirmation.
    fn remise_a_zero(&mut self, ui: &mut egui::Ui, p: &Palette, l: &dyn Reglages) {
        let t = self.textes.clone();
        titre_section(ui, t.remise_a_zero);
        if self.confirmer_retablir {
            let explication = l.retablir_explication();
            carte_large(
                ui,
                p,
                icones::RETABLIR,
                t.retablir_question,
                explication.as_deref().unwrap_or(t.retablir_question_explication),
                crate::mesures::CARTE_PLACE_QUESTION,
                |ui| {
                    if self.bouton_non(ui, p) {
                        self.confirmer_retablir = false;
                    }
                    if sensible(ui, |ui| bouton(ui, p, None, t.oui_retablir, Genre::Danger)).clicked() {
                        self.confirmer_retablir = false;
                        l.action(cles::RETABLIR);
                    }
                },
            );
        } else {
            carte(
                ui,
                p,
                icones::RETABLIR,
                t.retablir,
                t.retablir_explication,
                |ui| {
                    let r = bouton(ui, p, None, t.retablir_bouton, Genre::Danger);
                    if r.clicked() {
                        self.confirmer_retablir = true;
                        self.focus_non = r.has_focus();
                    }
                },
            );
        }
    }
}
