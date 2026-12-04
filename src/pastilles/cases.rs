//! Les cases d'écran de l'illustration d'un choix illustré : leur type ([`Case`], [`EtatCase`]),
//! le vrai plan des écrans ([`plan_des_cases`]) et leur dessin (normale, en veille, débranchée,
//! pas vue).

use egui::{Align2, CornerRadius, Rect, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{ILLUSTRE_MARGE, Marque, carre, couleur_lettre, marque, marque_au_centre};
use crate::apparence::couleur;
use crate::dessin::icone;
use crate::icones;
use crate::mesures::{
    ILLUSTRE_CASE_ECART, ILLUSTRE_CASE_H, ILLUSTRE_CASE_L, ILLUSTRE_CASES_MAX, ILLUSTRE_LARGEUR,
};
use crate::polices::semibold;
use crate::theme::{Palette, Rgb, TAILLE_PETIT};

/// Le fond d'une case d'écran en veille (sombre dans les deux modes : un écran éteint).
const FOND_VEILLE: Rgb = Rgb(0x1E, 0x1E, 0x1E);
const BORD_VEILLE: Rgb = Rgb(0x9A, 0x9A, 0x9A);
const LUNE_VEILLE: Rgb = Rgb(0xD0, 0xD0, 0xD0);
/// Une case d'écran débranché : toute la case en pâle (opacité 0,4), bord en tirets clair.
const OPACITE_DEBRANCHE: f32 = 0.4;
const BORD_DEBRANCHE: Rgb = Rgb(0xC8, 0xC8, 0xC8);
/// L'écart entre deux hachures d'une case pas vue (points).
const PAS_HACHURES: f32 = 4.0;

/// Ce que montre une case d'écran.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EtatCase {
    /// L'écran tel qu'il est : sa couleur, sa lettre ou son logo (ou sa lune, en veille).
    #[default]
    Normal,
    /// Réglé exprès « pas branché » : il garde sa place, mais en pâle (opacité 0,4), bord en
    /// tirets de 1 point, lettre ou logo gardé.
    Debranche,
    /// Le PC ne voit pas cet écran (il devrait) : case grise hachurée en diagonale, le logo
    /// « débranché » au centre, lisible en clair comme en sombre.
    PasVue,
}

/// Une case de l'illustration d'un choix : un écran.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Case {
    pub lettre: Option<char>,
    /// Un glyphe de Segoe Fluent Icons à la place de la lettre (le logo du PC). `None` par
    /// défaut : la lettre. Absent de la police d'icônes : la lettre revient.
    pub logo: Option<char>,
    pub couleur: Option<Rgb>,
    /// Écran en veille : case sombre, lune, bordure en tirets.
    pub veille: bool,
    /// L'ancien nom de [`EtatCase::Debranche`], gardé pour les logiciels qui l'écrivent :
    /// `debranche: true` vaut `etat: EtatCase::Debranche` (voir [`Case::etat_montre`]).
    pub debranche: bool,
    /// Où est cet écran sur le bureau : `[x, y, largeur, hauteur]` en pixels, dans le repère du
    /// bureau (des valeurs quelconques, négatives permises). Quand toutes les cases d'un choix
    /// ont une place valide (largeur et hauteur > 0), l'illustration est le vrai plan des
    /// écrans ([`plan_des_cases`]) ; sinon, la rangée de cases égales.
    pub place: Option<[i32; 4]>,
    /// Ce que montre la case : normale, débranchée, pas vue. Débranchée ou pas vue l'emporte
    /// sur la veille.
    pub etat: EtatCase,
}

impl Case {
    /// Ce que la case montre vraiment : `etat` s'il n'est pas `Normal`, sinon `Debranche` si
    /// l'ancien `debranche` est vrai.
    pub fn etat_montre(&self) -> EtatCase {
        match self.etat {
            EtatCase::Normal if self.debranche => EtatCase::Debranche,
            e => e,
        }
    }
}

/// La plus petite hauteur (en points) d'une case du plan qui porte encore sa lettre ou sa
/// lune ; en dessous, la case n'est que sa couleur.
pub(super) const PLAN_CASE_H_MIN: f32 = 12.0;
/// Le vide entre le bord de la zone et le plan, en haut et en bas.
const PLAN_MARGE_V: f32 = 4.0;

/// Le plan des écrans : chaque place (`[x, y, largeur, hauteur]` en pixels du bureau, valeurs
/// quelconques) devient un rectangle dans `zone`. L'ensemble est mis à l'échelle (le plus petit
/// des deux rapports : les proportions sont gardées) et centré dans `zone` ; chaque case est
/// réduite de 1 point de chaque côté, pour que deux écrans collés ne se touchent pas.
/// Une place sans surface (largeur ou hauteur ≤ 0), une liste vide ou une zone sans surface :
/// une liste vide.
pub fn plan_des_cases(places: &[[i32; 4]], zone: Rect) -> Vec<Rect> {
    if places.is_empty()
        || places.iter().any(|p| p[2] <= 0 || p[3] <= 0)
        || zone.width() <= 0.0
        || zone.height() <= 0.0
    {
        return Vec::new();
    }
    // L'enveloppe de tous les écrans (en f64 : des pixels de bureau, sans dépassement).
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for p in places {
        let (x, y) = (f64::from(p[0]), f64::from(p[1]));
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x + f64::from(p[2]));
        y1 = y1.max(y + f64::from(p[3]));
    }
    let (largeur, hauteur) = (x1 - x0, y1 - y0);
    let echelle = (f64::from(zone.width()) / largeur).min(f64::from(zone.height()) / hauteur);
    let decalage_x = f64::from(zone.center().x) - largeur * echelle / 2.0;
    let decalage_y = f64::from(zone.center().y) - hauteur * echelle / 2.0;
    places
        .iter()
        .map(|p| {
            let gauche = decalage_x + (f64::from(p[0]) - x0) * echelle;
            let haut = decalage_y + (f64::from(p[1]) - y0) * echelle;
            let droite = gauche + f64::from(p[2]) * echelle;
            let bas = haut + f64::from(p[3]) * echelle;
            // Réduit de 1 point de chaque côté, sans jamais inverser la case.
            let (cx, cy) = ((gauche + droite) / 2.0, (haut + bas) / 2.0);
            let demi_l = ((droite - gauche) / 2.0 - 1.0).max(0.0);
            let demi_h = ((bas - haut) / 2.0 - 1.0).max(0.0);
            Rect::from_min_max(
                pos2((cx - demi_l) as f32, (cy - demi_h) as f32),
                pos2((cx + demi_l) as f32, (cy + demi_h) as f32),
            )
        })
        .collect()
}

/// Les places de toutes les cases, si TOUTES sont valides (largeur et hauteur > 0) ; sinon rien.
pub(super) fn places_valides(cases: &[Case]) -> Option<Vec<[i32; 4]>> {
    if cases.is_empty() {
        return None;
    }
    cases
        .iter()
        .map(|c| c.place.filter(|p| p[2] > 0 && p[3] > 0))
        .collect()
}

/// Comment dessiner une case : la rangée d'écrans égaux (lettre, lune, pied), ou une case du
/// plan (sans pied, qui toucherait l'écran du dessous ; seulement la couleur si elle est trop
/// petite pour porter une lettre).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Genre {
    Rangee,
    Plan,
    PlanCouleur,
}

/// Le genre des cases d'un plan : la couleur seule si la plus petite fait moins de
/// [`PLAN_CASE_H_MIN`] de haut (une lettre y serait écrasée, et il ne faut pas fausser les
/// proportions en agrandissant la case).
pub(super) fn genre_du_plan(rects: &[Rect]) -> Genre {
    let plus_petite = rects.iter().map(|r| r.height()).fold(f32::MAX, f32::min);
    if plus_petite < PLAN_CASE_H_MIN {
        Genre::PlanCouleur
    } else {
        Genre::Plan
    }
}

/// Le bord en tirets de 1 point d'une case (écran en veille ou débranché).
fn bord_en_tirets(peintre: &egui::Painter, rect: Rect, c: Rgb) {
    let (a, b, d, e) = (
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    );
    peintre.extend(egui::Shape::dashed_line(
        &[a, b, d, e, a],
        Stroke::new(1.0, couleur(c)),
        2.0,
        2.0,
    ));
}

/// Le pied d'un écran de la rangée (pas dans le plan : il tomberait sur l'écran du dessous).
fn pied(peintre: &egui::Painter, p: &Palette, rect: Rect) {
    let y = rect.bottom() + 3.0;
    peintre.line_segment(
        [pos2(rect.center().x - 5.0, y), pos2(rect.center().x + 5.0, y)],
        Stroke::new(2.0, couleur(p.texte_desactive)),
    );
}

/// Un écran débranché : sa case garde sa place, sa couleur et sa marque, mais toute en pâle
/// ([`OPACITE_DEBRANCHE`]), avec un bord en tirets clair. Dessiné à la place de la veille.
fn case_debranchee(ui: &Ui, p: &Palette, rect: Rect, c: &Case, genre: Genre, arrondi: CornerRadius) {
    let mut pale = ui.painter().clone();
    pale.multiply_opacity(OPACITE_DEBRANCHE);
    let fond = c.couleur.unwrap_or(p.controle);
    pale.rect_filled(rect, arrondi, couleur(fond));
    if genre != Genre::PlanCouleur {
        let teinte = if c.couleur.is_some() {
            couleur_lettre(fond)
        } else {
            p.texte_secondaire
        };
        marque_au_centre(&pale, rect, c.logo, c.lettre, TAILLE_PETIT, teinte);
    }
    bord_en_tirets(&pale, rect, BORD_DEBRANCHE);
    if genre == Genre::Rangee {
        pied(&pale, p, rect);
    }
}

/// Les couleurs d'une case pas vue, selon le thème : (fond, hachures, bord, logo). Le logo est
/// le texte secondaire du thème, lisible sur le fond (au moins 4,5:1).
pub(super) fn couleurs_pas_vue(p: &Palette) -> [Rgb; 4] {
    if p.sombre {
        [
            Rgb::hex(0x3A3A3A),
            Rgb::hex(0x5A5A5A),
            Rgb::hex(0x707070),
            p.texte_secondaire,
        ]
    } else {
        [
            Rgb::hex(0xE3E3E3),
            Rgb::hex(0xB4B4B4),
            Rgb::hex(0xA0A0A0),
            p.texte_secondaire,
        ]
    }
}

/// Des hachures en diagonale (de bas en haut, vers la droite), dans `rect` seulement.
fn hachures(peintre: &egui::Painter, rect: Rect, c: egui::Color32, pas: f32) {
    let dans = peintre.with_clip_rect(rect.intersect(peintre.clip_rect()));
    let mut x = rect.left() - rect.height();
    while x < rect.right() {
        dans.line_segment(
            [pos2(x, rect.bottom()), pos2(x + rect.height(), rect.top())],
            Stroke::new(1.0, c),
        );
        x += pas;
    }
}

/// Un écran que le PC ne voit pas : la case grise hachurée, bordée, et au centre le logo
/// « débranché » (la prise, barrée) sur une pastille du fond (les hachures ne passent pas sous
/// lui). Trop petite pour un logo (plan en couleurs seules) : les hachures seules.
fn case_pas_vue(ui: &Ui, p: &Palette, rect: Rect, genre: Genre, arrondi: CornerRadius) {
    let peintre = ui.painter();
    let [fond, hachure, bord, logo] = couleurs_pas_vue(p);
    peintre.rect_filled(rect, arrondi, couleur(fond));
    hachures(peintre, rect, couleur(hachure), PAS_HACHURES);
    peintre.rect_stroke(rect, arrondi, Stroke::new(1.0, couleur(bord)), StrokeKind::Inside);
    if genre != Genre::PlanCouleur
        && let Some(Marque::Logo(g)) = marque(Some(icones::DEBRANCHE), None, crate::polices::icone_disponible)
    {
        let taille = TAILLE_PETIT.min(rect.height() - 4.0).max(8.0);
        let c = rect.center();
        let fond_logo = Rect::from_center_size(c, vec2(taille + 2.0, taille + 2.0));
        peintre.rect_filled(fond_logo, CornerRadius::same(2), couleur(fond));
        icone(ui, c, g, taille, logo);
        // La barre du « débranché », sur un liseré du fond qui la détache de la prise.
        let d = taille / 2.0 - 1.0;
        let barre = [c + vec2(-d, -d), c + vec2(d, d)];
        peintre.line_segment(barre, Stroke::new(3.0, couleur(fond)));
        peintre.line_segment(barre, Stroke::new(1.25, couleur(logo)));
    }
    if genre == Genre::Rangee {
        pied(peintre, p, rect);
    }
}

fn case(ui: &Ui, p: &Palette, rect: Rect, c: &Case, genre: Genre) {
    let arrondi = CornerRadius::same(if genre == Genre::Rangee { 3 } else { 2 });
    // Débranché ou pas vu l'emporte sur la veille.
    match c.etat_montre() {
        EtatCase::Debranche => return case_debranchee(ui, p, rect, c, genre, arrondi),
        EtatCase::PasVue => return case_pas_vue(ui, p, rect, genre, arrondi),
        EtatCase::Normal => {}
    }
    if genre == Genre::PlanCouleur {
        // Seulement la couleur : le fond de la case, sans lettre ni lune.
        if c.veille {
            ui.painter().rect_filled(rect, arrondi, couleur(FOND_VEILLE));
            ui.painter().rect_stroke(
                rect,
                arrondi,
                Stroke::new(1.0, couleur(BORD_VEILLE)),
                StrokeKind::Inside,
            );
        } else if let Some(f) = c.couleur {
            ui.painter().rect_filled(rect, arrondi, couleur(f));
        } else {
            ui.painter().rect_filled(rect, arrondi, couleur(p.controle));
            ui.painter().rect_stroke(
                rect,
                arrondi,
                Stroke::new(1.0, couleur(p.bord_controle)),
                StrokeKind::Inside,
            );
        }
        return;
    }
    if c.veille {
        ui.painter().rect_filled(rect, arrondi, couleur(FOND_VEILLE));
        bord_en_tirets(ui.painter(), rect, BORD_VEILLE);
        icone(ui, rect.center(), icones::LUNE, 12.0, LUNE_VEILLE);
    } else if let Some(f) = c.couleur {
        carre(ui, p, rect, c.lettre, c.logo, f, false, TAILLE_PETIT);
    } else {
        ui.painter().rect_filled(rect, arrondi, couleur(p.controle));
        ui.painter().rect_stroke(
            rect,
            arrondi,
            Stroke::new(1.0, couleur(p.bord_controle)),
            StrokeKind::Inside,
        );
        match marque(c.logo, c.lettre, crate::polices::icone_disponible) {
            Some(Marque::Logo(g)) => icone(ui, rect.center(), g, TAILLE_PETIT + 2.0, p.texte_secondaire),
            Some(Marque::Lettre(l)) => {
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    l,
                    semibold(TAILLE_PETIT),
                    couleur(p.texte_secondaire),
                );
            }
            None => {}
        }
    }
    if genre == Genre::Rangee {
        pied(ui.painter(), p, rect);
    }
}

/// L'illustration d'un choix, dans sa ligne `rect` : à gauche, largeur fixe, de 1 à 4 cases ;
/// le vrai plan des écrans si toutes les cases ont une place, sinon la rangée.
pub(super) fn illustration(ui: &Ui, p: &Palette, rect: Rect, illustration: &[Case]) {
    let n = illustration.len().min(ILLUSTRE_CASES_MAX);
    let cases = &illustration[..n];
    if let Some(places) = places_valides(cases) {
        // Le vrai plan des écrans : la largeur d'aujourd'hui, toute la hauteur utile.
        let zone = Rect::from_min_max(
            pos2(rect.left() + ILLUSTRE_MARGE, rect.top() + PLAN_MARGE_V),
            pos2(
                rect.left() + ILLUSTRE_MARGE + ILLUSTRE_LARGEUR,
                rect.bottom() - PLAN_MARGE_V,
            ),
        );
        let rects = plan_des_cases(&places, zone);
        let genre = genre_du_plan(&rects);
        for (c, r) in cases.iter().zip(&rects) {
            case(ui, p, *r, c, genre);
        }
    } else {
        let haut = rect.center().y - (ILLUSTRE_CASE_H + 5.0) / 2.0;
        for (i, c) in cases.iter().enumerate() {
            let x = rect.left() + ILLUSTRE_MARGE + i as f32 * (ILLUSTRE_CASE_L + ILLUSTRE_CASE_ECART);
            case(
                ui,
                p,
                Rect::from_min_size(pos2(x, haut), vec2(ILLUSTRE_CASE_L, ILLUSTRE_CASE_H)),
                c,
                Genre::Rangee,
            );
        }
    }
}

#[cfg(test)]
#[path = "cases_essais.rs"]
mod essais;
