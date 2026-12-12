//! Le bandeau du volet ([`Bandeau`]) : une bande de couleur pleine largeur, en haut du volet
//! (sous l'état, au-dessus des briques), comme les « InfoBar » de Windows 11 : un glyphe, un
//! titre en gras et une phrase dessous. Il reste tant que le logiciel le donne
//! (`Logiciel::bandeau`) : il ne se ferme pas tout seul et n'a pas de bouton. Quand les briques
//! défilent (volet de hauteur bornée), il reste en place avec l'en-tête et l'état. Les couleurs
//! de chaque ton se décident dans le cœur (`ic_coeur::theme::Ton`).

use egui::{RichText, Sense, Stroke, Ui, vec2};

use crate::dessin::couleur::couleur;
use crate::dessin::polices::semibold;
use crate::dessin::{self, icone};
use crate::mesures::LIGNE_ARRONDI;
use crate::theme::{Palette, TAILLE_TEXTE, Ton};

use ic_coeur::theme::{couleur_glyphe_bandeau as couleur_glyphe, fond_bandeau, glyphe_du_ton};

/// Un bandeau en haut du volet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bandeau {
    /// Sa couleur et son glyphe : `Ton::Attention` pour une bande jaune et un triangle.
    pub ton: Ton,
    /// En gras (« Le Portable ne voit pas tes 2 écrans »).
    pub titre: String,
    /// Dessous, en texte courant ; passe à la ligne (« Vérifie qu'ils sont bien branchés au
    /// Portable. »). Vide : pas de seconde ligne.
    pub phrase: String,
}

/// Les marges intérieures du bandeau (gauche et droite, haut et bas).
const MARGES: [i8; 2] = [12, 8];
/// La taille du glyphe (points).
const GLYPHE: f32 = crate::theme::TAILLE_ICONE;

/// Dessine le bandeau sur toute la largeur disponible.
pub fn dessiner(ui: &mut Ui, p: &Palette, b: &Bandeau) {
    egui::Frame::new()
        .fill(couleur(fond_bandeau(b.ton, p.sombre)))
        .stroke(Stroke::new(1.0, couleur(p.bord_carte)))
        .corner_radius(egui::CornerRadius::same(LIGNE_ARRONDI))
        .inner_margin(egui::Margin::symmetric(MARGES[0], MARGES[1]))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(
                    vec2(GLYPHE + 4.0, crate::mesures::PLACE_ICONE_HAUTEUR),
                    Sense::hover(),
                );
                icone(
                    ui,
                    r.center(),
                    glyphe_du_ton(b.ton),
                    GLYPHE,
                    couleur_glyphe(b.ton, p),
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = crate::mesures::ECART_TITRE_PHRASE;
                    ui.add(
                        egui::Label::new(
                            RichText::new(dessin::insecables(&b.titre))
                                .font(semibold(TAILLE_TEXTE))
                                .color(couleur(p.texte)),
                        )
                        .wrap(),
                    );
                    if !b.phrase.is_empty() {
                        ui.add(
                            egui::Label::new(
                                RichText::new(dessin::insecables(&b.phrase))
                                    .size(TAILLE_TEXTE)
                                    .color(couleur(p.texte)),
                            )
                            .wrap(),
                        );
                    }
                });
            });
        });
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::theme::ChoixWindows;

    /// Le bandeau prend toute la largeur ; sa phrase passe à la ligne au lieu de l'élargir ;
    /// sans phrase, il est moins haut.
    #[test]
    fn pleine_largeur_et_phrase_a_la_ligne() {
        let ctx = egui::Context::default();
        crate::dessin::essais::poser_les_polices(&ctx);
        let p = Palette::de(&ChoixWindows::default());
        let taille = |phrase: &str| {
            let b = Bandeau {
                ton: Ton::Attention,
                titre: "Le Portable ne voit pas tes 2 écrans".into(),
                phrase: phrase.into(),
            };
            let mut r = egui::Rect::NOTHING;
            let mut sortie = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(300.0, 400.0))),
                    ..Default::default()
                },
                |ui| {
                    let haut = ui.cursor().top();
                    dessiner(ui, &p, &b);
                    r = egui::Rect::from_x_y_ranges(ui.min_rect().x_range(), haut..=ui.cursor().top());
                },
            );
            sortie.textures_delta.clear();
            r
        };
        let court = taille("");
        let phrase = taille("Vérifie qu'ils sont bien branchés au Portable.");
        let longue = taille(&"Une phrase inventée qui ne tient pas sur une ligne. ".repeat(4));
        assert!((court.width() - 300.0).abs() < 1.0, "{court:?}");
        assert!((longue.width() - court.width()).abs() < 1.0, "{longue:?}");
        if crate::dessin::essais::polices_du_pc() {
            assert!(phrase.height() > court.height(), "{phrase:?} {court:?}");
            assert!(longue.height() > phrase.height(), "{longue:?} {phrase:?}");
        }
    }
}
