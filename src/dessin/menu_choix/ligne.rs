//! Une ligne du menu de choix, dessinée : son fond quand elle est active, son carré coloré, ses
//! textes, sa coche, son contour de focus.

use egui::{Align2, CornerRadius, Rect, Role, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

use super::{ESPACE_CARRE, Forme, LigneMenuChoix, MARGE_GAUCHE, MenuChoix, nom_accessible};
use crate::dessin::couleur::couleur;
use crate::dessin::icone;
use crate::dessin::polices::{icone_posee, semibold};
use crate::icones;
use crate::mesures::{
    LIGNE_ARRONDI, LIGNE_ECART, LIGNE_ICONE, LIGNE_MARGE_DROITE, LOGO_EN_PLUS, PASTILLE_ARRONDI,
    PASTILLE_HAUTEUR, PASTILLE_LARGEUR,
};
use crate::pastilles::{Marque, couleur_lettre, marque};
use crate::theme::{Palette, Rgb, TAILLE_PETIT, TAILLE_TEXTE};

/// La ligne `i` : son fond actif, son carré, ses textes, sa coche, son contour de focus ;
/// rend vrai si on vient de la cliquer.
pub(super) fn une_ligne(
    ui: &mut Ui,
    p: &Palette,
    menu: &mut MenuChoix,
    i: usize,
    l: &LigneMenuChoix,
    forme: &Forme<'_>,
) -> bool {
    let (rect, r) = ui.allocate_exact_size(
        vec2(ui.available_width(), l.hauteur()),
        if l.grise { Sense::hover() } else { Sense::click() },
    );
    // La souris qui bouge sur une ligne libre la rend active (comme Windows).
    if !l.grise && r.hovered() && ui.input(|e| e.pointer.delta() != Vec2::ZERO) {
        menu.active = Some(i);
        menu.clavier = false;
    }
    let active = menu.active == Some(i) && !l.grise;
    if active {
        let f = if r.is_pointer_button_down_on() {
            p.appui
        } else {
            p.survol
        };
        ui.painter()
            .rect_filled(rect, CornerRadius::same(LIGNE_ARRONDI), couleur(f));
    }
    let cy = rect.center().y;
    let mut x = rect.left() + MARGE_GAUCHE;
    if forme.carre {
        let c = Rect::from_center_size(
            pos2(x + PASTILLE_LARGEUR / 2.0, cy),
            vec2(PASTILLE_LARGEUR, PASTILLE_HAUTEUR),
        );
        dessiner_carre(ui, p, c, l, l.grise);
        x += PASTILLE_LARGEUR + ESPACE_CARRE;
    }
    let droite = rect.right()
        - if forme.choix_unique {
            LIGNE_ECART + LIGNE_ICONE + LIGNE_MARGE_DROITE - LIGNE_ECART
        } else {
            LIGNE_MARGE_DROITE
        };
    dessiner_textes(ui, p, l, pos2(x, cy), droite);
    if l.coche {
        icone(
            ui,
            pos2(rect.right() - LIGNE_MARGE_DROITE - LIGNE_ICONE / 2.0, cy),
            icones::COCHE,
            LIGNE_ICONE,
            if l.grise { p.texte_desactive } else { p.accent },
        );
    }
    // Le contour de focus : seulement au clavier.
    if active && menu.clavier {
        crate::dessin::contour_de_focus(ui.painter(), p, rect, LIGNE_ARRONDI);
        ui.scroll_to_rect(rect, None);
    }
    let role = if forme.choix_unique {
        Role::MenuItemRadio
    } else {
        Role::MenuItem
    };
    let nom = nom_accessible(l, forme.mot_coche);
    r.widget_info(|| egui::WidgetInfo::selected(role, !l.grise, l.coche, &nom));
    !l.grise && r.clicked()
}

/// Le carré coloré d'une ligne (même dessin que la pastille d'un appareil).
fn dessiner_carre(ui: &Ui, p: &Palette, rect: Rect, l: &LigneMenuChoix, grise: bool) {
    let arrondi = CornerRadius::same(PASTILLE_ARRONDI);
    if let Some(fond) = l.couleur.filter(|_| !grise) {
        ui.painter().rect_filled(rect, arrondi, couleur(fond));
    } else {
        ui.painter().rect_filled(rect, arrondi, couleur(p.controle));
        ui.painter().rect_stroke(
            rect,
            arrondi,
            Stroke::new(1.0, couleur(p.bord_controle)),
            StrokeKind::Inside,
        );
    }
    // Blanc ou noir selon la couleur, comme la lettre d'une pastille (contraste ≥ 3:1) ;
    // sur un carré neutre, le texte secondaire de la palette.
    let c = match (l.couleur, grise) {
        (Some(f), false) => couleur_lettre(f),
        (_, true) => p.texte_desactive,
        (None, false) => p.texte_secondaire,
    };
    match marque(l.logo, l.lettre, |c| icone_posee(ui.ctx(), c)) {
        Some(Marque::Logo(g)) => icone(ui, rect.center(), g, TAILLE_PETIT + LOGO_EN_PLUS, c),
        Some(Marque::Lettre(t)) => {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                t,
                semibold(TAILLE_PETIT),
                couleur(c),
            );
        }
        None => {}
    }
}

/// Le texte de la ligne (et son sous-texte dessous), à partir de `debut` (gauche, milieu de la
/// ligne), coupés (« … ») avant `droite`.
fn dessiner_textes(ui: &Ui, p: &Palette, l: &LigneMenuChoix, debut: egui::Pos2, droite: f32) {
    let (texte, second) = if l.grise {
        (p.texte_desactive, p.texte_desactive)
    } else {
        (p.texte, p.texte_secondaire)
    };
    let (x, cy) = (debut.x, debut.y);
    let place = (droite - x).max(1.0);
    let coupe = |t: &str, taille: f32, c: Rgb| {
        let mut job = egui::text::LayoutJob::simple_singleline(
            t.to_string(),
            egui::FontId::proportional(taille),
            couleur(c),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(place);
        ui.painter().layout_job(job)
    };
    if let Some(s) = l.sous_texte.as_deref() {
        // Le texte au-dessus du milieu de la ligne, le sous-texte au-dessous, à cette distance.
        const DEMI_ECART: f32 = 9.0;
        let g = coupe(&l.texte, TAILLE_TEXTE, texte);
        ui.painter()
            .galley(pos2(x, cy - DEMI_ECART - g.size().y / 2.0), g, couleur(texte));
        let g = coupe(s, TAILLE_PETIT, second);
        ui.painter()
            .galley(pos2(x, cy + DEMI_ECART - g.size().y / 2.0), g, couleur(second));
    } else {
        let g = coupe(&l.texte, TAILLE_TEXTE, texte);
        ui.painter()
            .galley(pos2(x, cy - g.size().y / 2.0), g, couleur(texte));
    }
}
