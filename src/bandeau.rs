//! Le bandeau du volet ([`Bandeau`]) : une bande de couleur pleine largeur, en haut du volet
//! (sous l'état, au-dessus des briques), comme les « InfoBar » de Windows 11 : un glyphe, un
//! titre en gras et une phrase dessous. Il reste tant que le logiciel le donne
//! (`Logiciel::bandeau`) : il ne se ferme pas tout seul et n'a pas de bouton. Quand les briques
//! défilent (volet de hauteur bornée), il reste en place avec l'en-tête et l'état.

use egui::{RichText, Sense, Stroke, Ui, vec2};

use crate::apparence::couleur;
use crate::dessin::{self, icone};
use crate::mesures::LIGNE_ARRONDI;
use crate::polices::semibold;
use crate::theme::{Palette, Rgb, TAILLE_TEXTE, Ton};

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
const GLYPHE: f32 = 16.0;

/// La couleur du glyphe d'un bandeau : celle de son ton, l'accent pour une information.
pub fn couleur_glyphe(ton: Ton, p: &Palette) -> Rgb {
    match ton {
        Ton::Normal => p.accent,
        Ton::Bon | Ton::EnCours | Ton::Attention | Ton::Probleme => ton.couleur(p),
    }
}

/// Dessine le bandeau sur toute la largeur disponible.
pub fn dessiner(ui: &mut Ui, p: &Palette, b: &Bandeau) {
    egui::Frame::new()
        .fill(couleur(b.ton.fond_bandeau(p.sombre)))
        .stroke(Stroke::new(1.0, couleur(p.bord_carte)))
        .corner_radius(egui::CornerRadius::same(LIGNE_ARRONDI))
        .inner_margin(egui::Margin::symmetric(MARGES[0], MARGES[1]))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(GLYPHE + 4.0, 20.0), Sense::hover());
                icone(ui, r.center(), b.ton.glyphe(), GLYPHE, couleur_glyphe(b.ton, p));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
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
    use crate::theme::{ChoixWindows, contraste};

    fn palette(sombre: bool) -> Palette {
        Palette::de(&ChoixWindows {
            sombre,
            ..Default::default()
        })
    }

    /// Chaque ton a son fond, son glyphe et un texte lisible dessus, en clair comme en sombre
    /// (le texte à 4,5:1, le glyphe à 3:1).
    #[test]
    fn tons_lisibles_en_clair_et_en_sombre() {
        for sombre in [false, true] {
            let p = palette(sombre);
            for ton in [Ton::Normal, Ton::Bon, Ton::EnCours, Ton::Attention, Ton::Probleme] {
                let fond = ton.fond_bandeau(sombre);
                assert!(contraste(p.texte, fond) >= 4.5, "{ton:?}, sombre = {sombre}");
                assert!(
                    contraste(couleur_glyphe(ton, &p), fond) >= 3.0,
                    "{ton:?}, sombre = {sombre}"
                );
            }
            // La bande « attention » est jaune : plus de rouge et de vert que de bleu.
            let j = Ton::Attention.fond_bandeau(sombre);
            assert!(j.0 > j.2 && j.1 > j.2, "{j:?}");
        }
    }

    /// Le bandeau prend toute la largeur ; sa phrase passe à la ligne au lieu de l'élargir ;
    /// sans phrase, il est moins haut.
    #[test]
    fn pleine_largeur_et_phrase_a_la_ligne() {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::polices::polices_ou_vides());
        let p = palette(false);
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
        if crate::polices::polices().is_ok() {
            assert!(phrase.height() > court.height(), "{phrase:?} {court:?}");
            assert!(longue.height() > phrase.height(), "{longue:?} {phrase:?}");
        }
    }
}
