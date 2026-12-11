//! Deux briques du volet pour une rangée d'appareils et des choix illustrés : les pastilles
//! ([`crate::briques::Brique::Pastilles`]) et le choix illustré
//! ([`crate::briques::Brique::ChoixIllustre`]). Leurs types et leur dessin vivent ici (les
//! cases d'écran de l'illustration : [`cases`]) ; `briques.rs` les appelle comme les autres
//! briques. Mesures : [`crate::mesures`].

use egui::{Align2, CornerRadius, FontId, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::apparence::couleur;
use crate::briques::Geste;
use crate::dessin::{self, icone};
use crate::icones;
use crate::mesures::{
    ILLUSTRE_BARRE, ILLUSTRE_LARGEUR, ILLUSTRE_LIGNE, LIGNE_ARRONDI, LIGNE_ECART, LIGNE_ICONE,
    LIGNE_MARGE_DROITE, PASTILLE_HAUTEUR, PASTILLE_LARGEUR, VOLET_LIGNE, VOLET_SECTION,
};
use crate::polices::semibold;
use crate::theme::{Palette, Rgb, TAILLE_PETIT, TAILLE_TEXTE, Ton, contraste};
use crate::touches;

mod cases;
pub use cases::{Case, EtatCase, plan_des_cases};

const BLANC: Rgb = Rgb(255, 255, 255);
const NOIR: Rgb = Rgb(0, 0, 0);
/// Marge à gauche d'une pastille, et espace entre son carré et son nom.
const PASTILLE_MARGE: f32 = 8.0;
const PASTILLE_ESPACE: f32 = 8.0;
/// Marge à gauche de l'illustration d'un choix, et espace entre elle et le texte.
const ILLUSTRE_MARGE: f32 = 10.0;
const ILLUSTRE_ESPACE: f32 = 12.0;
/// Le jaune du badge « attention » (celui de Windows 11), et son contour en clair (sur un fond
/// clair, le jaune seul ne se détache pas).
const BADGE_JAUNE: Rgb = Rgb::hex(0xFCE100);
const BADGE_CONTOUR_CLAIR: Rgb = Rgb::hex(0x9D5D00);
const BADGE_POINT: Rgb = Rgb::hex(0x1A1A1A);

/// Un appareil de la rangée : un carré coloré avec sa lettre, son nom.
#[derive(Debug, Clone, PartialEq)]
pub struct Pastille {
    /// Avec une clé, un clic ferme le volet et la rend (`Reglages::action`).
    pub cle: Option<String>,
    /// La lettre du carré : aussi le repli quand `logo` manque dans la police d'icônes.
    pub lettre: char,
    /// Un glyphe de Segoe Fluent Icons dessiné dans le carré **à la place de la lettre**
    /// (le logo de l'appareil). `None` : la lettre, comme avant. Si la police d'icônes n'a pas
    /// ce glyphe (Windows 10 : Segoe MDL2 Assets), la lettre s'affiche : jamais un carré vide.
    pub logo: Option<char>,
    pub couleur: Rgb,
    pub nom: String,
    /// Une mention en secondaire après le nom (« ce PC »).
    pub mention: Option<String>,
    /// Un petit glyphe de Segoe Fluent Icons après la mention (une souris).
    pub glyphe: Option<char>,
    /// Absent : carré hachuré, texte grisé.
    pub absent: bool,
    /// Un badge en haut à droite du carré ; `None` : aucun. Il ne change ni la place ni le
    /// clic de la pastille.
    pub badge: Option<Badge>,
}

/// Ce qu'une pastille peut porter en haut à droite de son carré.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    /// Un petit triangle jaune « attention » (par exemple : ce PC ne voit pas ses écrans).
    Attention,
}

/// Ce qu'un carré montre : le logo (glyphe), ou la lettre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marque {
    Logo(char),
    Lettre(char),
}

/// Le logo si la police d'icônes l'a (`disponible`), sinon la lettre, sinon rien : jamais un
/// carré vide à la place d'un glyphe absent. Pure : la police est passée en paramètre.
pub fn marque(logo: Option<char>, lettre: Option<char>, disponible: impl Fn(char) -> bool) -> Option<Marque> {
    match logo {
        Some(g) if disponible(g) => Some(Marque::Logo(g)),
        _ => lettre.map(Marque::Lettre),
    }
}

/// La lettre lisible sur ce fond : blanche, ou noire si le fond est clair (contraste
/// calculé, le plus fort des deux).
pub fn couleur_lettre(fond: Rgb) -> Rgb {
    if contraste(fond, BLANC) >= contraste(fond, NOIR) {
        BLANC
    } else {
        NOIR
    }
}

// ---- Les pastilles --------------------------------------------------------------------

fn mesure(ui: &Ui, t: &str, taille: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(t.to_string(), FontId::proportional(taille), egui::Color32::WHITE)
        .size()
        .x
}

fn texte_mention(m: &str) -> String {
    format!("· {m}")
}

/// La largeur d'une pastille (carré, nom, mention, glyphe).
fn largeur_pastille(ui: &Ui, pa: &Pastille) -> f32 {
    PASTILLE_MARGE
        + PASTILLE_LARGEUR
        + PASTILLE_ESPACE
        + mesure(ui, &pa.nom, TAILLE_TEXTE)
        + pa.mention
            .as_deref()
            .map_or(0.0, |m| 4.0 + mesure(ui, &texte_mention(m), TAILLE_PETIT))
        + pa.glyphe.map_or(0.0, |_| 6.0 + LIGNE_ICONE)
        + LIGNE_MARGE_DROITE
}

/// La largeur qu'il faut à la rangée : deux colonnes égales, de la plus large pastille.
pub fn largeur_pastilles(ui: &Ui, titre: Option<&str>, pastilles: &[Pastille]) -> f32 {
    let colonne = pastilles
        .iter()
        .map(|pa| largeur_pastille(ui, pa))
        .fold(0.0, f32::max);
    let colonnes = pastilles.len().clamp(1, 2) as f32;
    let titre = titre.map_or(0.0, |t| 2.0 * LIGNE_MARGE_DROITE + mesure(ui, t, TAILLE_PETIT));
    (colonne * colonnes).max(titre)
}

/// Le nombre de rangées de la grille (2 colonnes).
fn rangees(n: usize) -> usize {
    n.div_ceil(2)
}

/// Le titre d'une section (aussi celui des pastilles).
pub fn titre_section(ui: &mut Ui, p: &Palette, t: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), VOLET_SECTION), Sense::hover());
    ui.painter().text(
        pos2(rect.left() + LIGNE_MARGE_DROITE, rect.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        t,
        semibold(TAILLE_PETIT),
        couleur(p.texte_secondaire),
    );
}

/// Le carré coloré d'une pastille ou d'une case : un fond, sa lettre ; absent : hachuré.
#[allow(
    clippy::too_many_arguments,
    reason = "commun à la pastille, à la case et à la carte de couleur, qui n'ont pas de type en commun"
)]
pub(crate) fn carre(
    ui: &Ui,
    p: &Palette,
    rect: Rect,
    lettre: Option<char>,
    logo: Option<char>,
    fond: Rgb,
    absent: bool,
    taille: f32,
) {
    let arrondi = CornerRadius::same(4);
    let peintre = ui.painter();
    if absent {
        peintre.rect_filled(rect, arrondi, couleur(p.controle));
        let hachure = Stroke::new(1.0, couleur(fond).gamma_multiply(0.55));
        let dans = peintre.with_clip_rect(rect);
        let mut x = rect.left() - rect.height();
        while x < rect.right() {
            dans.line_segment(
                [pos2(x, rect.bottom()), pos2(x + rect.height(), rect.top())],
                hachure,
            );
            x += 5.0;
        }
        peintre.rect_stroke(
            rect,
            arrondi,
            Stroke::new(1.0, couleur(p.bord_controle)),
            StrokeKind::Inside,
        );
    } else {
        peintre.rect_filled(rect, arrondi, couleur(fond));
    }
    // Le glyphe prend la couleur de la lettre : blanc ou noir selon le fond (contraste au
    // moins 3:1, comme la lettre), en clair comme en sombre.
    let c = if absent {
        p.texte_desactive
    } else {
        couleur_lettre(fond)
    };
    marque_au_centre(peintre, rect, logo, lettre, taille, c);
}

/// Le logo (s'il est dans la police d'icônes) ou la lettre, au centre de `rect`.
fn marque_au_centre(
    peintre: &egui::Painter,
    rect: Rect,
    logo: Option<char>,
    lettre: Option<char>,
    taille: f32,
    c: Rgb,
) {
    match marque(logo, lettre, crate::polices::icone_disponible) {
        Some(Marque::Logo(g)) => {
            let t = (taille + 4.0).min(rect.height() - 4.0).max(taille);
            peintre.text(
                rect.center(),
                Align2::CENTER_CENTER,
                g,
                crate::polices::icones(t),
                couleur(c),
            );
        }
        Some(Marque::Lettre(l)) => {
            peintre.text(
                rect.center(),
                Align2::CENTER_CENTER,
                l,
                semibold(taille),
                couleur(c),
            );
        }
        None => {}
    }
}

/// Les trois sommets du triangle d'un badge posé sur le coin en haut à droite de `carre` :
/// 12 points de large, centré sur le coin (un point vers l'intérieur).
pub(crate) fn triangle_du_badge(carre: Rect) -> [egui::Pos2; 3] {
    let c = carre.right_top() + vec2(-1.0, 1.0);
    [c + vec2(0.0, -5.5), c + vec2(6.0, 4.5), c + vec2(-6.0, 4.5)]
}

/// Le badge « attention » : un petit triangle jaune avec son point d'exclamation, détaché du
/// carré par un liseré du fond de la pastille (`fond`).
fn badge(peintre: &egui::Painter, p: &Palette, carre: Rect, fond: Rgb) {
    let t = triangle_du_badge(carre);
    let centre = (t[0].to_vec2() + t[1].to_vec2() + t[2].to_vec2()) / 3.0;
    // Le liseré : le même triangle, agrandi de 1,5 point autour de son centre.
    let lisere = t.map(|s| centre.to_pos2() + (s.to_vec2() - centre) * 1.35);
    peintre.add(egui::Shape::convex_polygon(
        lisere.to_vec(),
        couleur(fond),
        Stroke::NONE,
    ));
    let contour = if p.sombre {
        Stroke::NONE
    } else {
        Stroke::new(1.0, couleur(BADGE_CONTOUR_CLAIR))
    };
    peintre.add(egui::Shape::convex_polygon(
        t.to_vec(),
        couleur(BADGE_JAUNE),
        contour,
    ));
    let x = t[0].x;
    let barre = Stroke::new(1.4, couleur(BADGE_POINT));
    peintre.line_segment([pos2(x, t[0].y + 3.5), pos2(x, t[1].y - 3.2)], barre);
    peintre.circle_filled(pos2(x, t[1].y - 1.4), 0.75, couleur(BADGE_POINT));
}

/// Peint le fond d'une pastille cliquable au survol ou à l'appui ; rend la couleur sous elle
/// (celle du volet sinon), que le badge reprend pour se détourer.
fn fond_de_pastille(ui: &Ui, p: &Palette, rect: Rect, r: &egui::Response, cliquable: bool) -> Rgb {
    let f = if !cliquable {
        None
    } else if r.is_pointer_button_down_on() {
        Some(p.appui)
    } else if r.hovered() || r.has_focus() {
        Some(p.survol)
    } else {
        None
    };
    match f {
        Some(f) => {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(LIGNE_ARRONDI), couleur(f));
            f
        }
        None => p.fond_menu,
    }
}

fn pastille(ui: &mut Ui, p: &Palette, rect: Rect, num: usize, pa: &Pastille) -> Option<Geste> {
    let r = ui.interact(
        rect,
        ui.scope_id().with(("pastille", num)),
        if pa.cle.is_some() {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let fond = fond_de_pastille(ui, p, rect, &r, pa.cle.is_some());
    let cy = rect.center().y;
    let carre_rect = Rect::from_min_size(
        pos2(rect.left() + PASTILLE_MARGE, cy - PASTILLE_HAUTEUR / 2.0),
        vec2(PASTILLE_LARGEUR, PASTILLE_HAUTEUR),
    );
    carre(
        ui,
        p,
        carre_rect,
        Some(pa.lettre),
        pa.logo,
        pa.couleur,
        pa.absent,
        TAILLE_PETIT,
    );
    match pa.badge {
        Some(Badge::Attention) => badge(ui.painter(), p, carre_rect, fond),
        None => {}
    }
    let (texte, second) = if pa.absent {
        (p.texte_desactive, p.texte_desactive)
    } else {
        (p.texte, p.texte_secondaire)
    };
    let mention = pa.mention.as_deref().map(texte_mention);
    let mention_l = mention
        .as_deref()
        .map_or(0.0, |m| 4.0 + mesure(ui, m, TAILLE_PETIT));
    let glyphe_l = pa.glyphe.map_or(0.0, |_| 6.0 + LIGNE_ICONE);
    let x0 = carre_rect.right() + PASTILLE_ESPACE;
    // Le nom se coupe (« … ») avant la mention et le glyphe, jamais par-dessus.
    let place = rect.right() - LIGNE_MARGE_DROITE - mention_l - glyphe_l - x0;
    let mut job = egui::text::LayoutJob::simple_singleline(
        pa.nom.clone(),
        FontId::proportional(TAILLE_TEXTE),
        couleur(texte),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(place.max(1.0));
    let g = ui.painter().layout_job(job);
    let nom_l = g.size().x;
    ui.painter()
        .galley(pos2(x0, cy - g.size().y / 2.0), g, couleur(texte));
    let mut x = x0 + nom_l;
    if let Some(m) = mention {
        x += 4.0;
        ui.painter().text(
            pos2(x, cy),
            Align2::LEFT_CENTER,
            &m,
            FontId::proportional(TAILLE_PETIT),
            couleur(second),
        );
        x += mesure(ui, &m, TAILLE_PETIT);
    }
    if let Some(gl) = pa.glyphe {
        icone(ui, pos2(x + 6.0 + LIGNE_ICONE / 2.0, cy), gl, LIGNE_ICONE, second);
    }
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, pa.cle.is_some(), &pa.nom));
    dessin::focus(ui, p, &r, LIGNE_ARRONDI);
    pa.cle
        .as_ref()
        .filter(|_| r.clicked())
        .map(|c| Geste::Action(c.clone()))
}

/// Dessine la rangée : le titre, puis les pastilles sur 2 colonnes (retour à la ligne).
pub fn dessiner_pastilles(
    ui: &mut Ui,
    p: &Palette,
    titre: Option<&str>,
    pastilles: &[Pastille],
) -> Option<Geste> {
    if let Some(t) = titre {
        titre_section(ui, p, t);
    }
    if pastilles.is_empty() {
        return None;
    }
    let (rect, _) = ui.allocate_exact_size(
        vec2(
            ui.available_width(),
            rangees(pastilles.len()) as f32 * VOLET_LIGNE,
        ),
        Sense::hover(),
    );
    let w = rect.width() / 2.0;
    let mut geste = None;
    for (i, pa) in pastilles.iter().enumerate() {
        let cellule = Rect::from_min_size(
            pos2(
                rect.left() + w * (i % 2) as f32,
                rect.top() + VOLET_LIGNE * (i / 2) as f32,
            ),
            vec2(w, VOLET_LIGNE),
        );
        if let Some(g) = pastille(ui, p, cellule, i, pa) {
            geste = Some(g);
        }
    }
    geste
}

// ---- Le choix illustré ----------------------------------------------------------------

/// Les 10 couleurs des pastilles et des cases : lisibles en clair comme en sombre (3 contre
/// 1 au moins avec le fond des deux modes, lettre à 4,5 contre 1), sans vert, orange, rouge
/// ni bleu d'accent, qui disent un état ou l'accent de Windows, et à un écart ΔE2000 d'au
/// moins 12 l'une de l'autre (contrôlé par `tests/palette_pastilles.rs`). Un logiciel prend la
/// suivante pour chaque appareil. Les 6 premières ne bougent jamais : un rang déjà enregistré
/// garde sa couleur ; les suivantes s'ajoutent derrière.
pub fn couleurs_pastilles() -> [Rgb; 10] {
    [
        Rgb::hex(0x7B57C9), // violet
        Rgb::hex(0xB03A9C), // magenta
        Rgb::hex(0x1D7F86), // sarcelle foncé
        Rgb::hex(0x94604F), // brun
        Rgb::hex(0x667A94), // ardoise
        Rgb::hex(0x857A2A), // olive
        Rgb::hex(0x3865F3), // indigo
        Rgb::hex(0xC0416B), // framboise
        Rgb::hex(0x8E679E), // prune
        Rgb::hex(0x7C6D61), // taupe
    ]
}

/// Ce que montre un choix illustré : les champs de `Brique::ChoixIllustre`, empruntés.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ChoixVu<'a> {
    pub cle: &'a str,
    pub texte: &'a str,
    pub sous_ligne: Option<&'a str>,
    /// Le ton de la sous-ligne ; `None` ou `Ton::Normal` : le gris secondaire d'avant.
    pub ton_sous_ligne: Option<Ton>,
    pub illustration: &'a [Case],
    pub raccourci: Option<&'a str>,
    pub actif: bool,
    pub etiquette: Option<&'a str>,
}

/// La couleur de la sous-ligne et son glyphe : un ton (autre que `Normal`) la colore ; les tons
/// qui alertent (`Attention`, `Probleme`) mettent aussi leur glyphe devant.
pub(crate) fn style_sous_ligne(ton: Option<Ton>, p: &Palette) -> (Rgb, Option<char>) {
    let teinte = match ton {
        None | Some(Ton::Normal) => p.texte_secondaire,
        Some(t) => t.couleur(p),
    };
    (teinte, glyphe_sous_ligne(ton))
}

/// Le glyphe devant une sous-ligne : seulement pour les tons qui alertent.
pub(crate) fn glyphe_sous_ligne(ton: Option<Ton>) -> Option<char> {
    match ton {
        Some(t @ (Ton::Attention | Ton::Probleme)) => Some(t.glyphe()),
        None | Some(Ton::Normal | Ton::Bon | Ton::EnCours) => None,
    }
}

/// La place du glyphe devant une sous-ligne (points).
const GLYPHE_SOUS_LIGNE: f32 = TAILLE_PETIT + 4.0;

/// La largeur qu'il faut à un choix illustré : l'illustration, puis la plus large de ses deux
/// lignes (texte et raccourci ; sous-ligne et étiquette).
pub fn largeur_choix(
    ui: &Ui,
    texte: &str,
    sous_ligne: Option<&str>,
    raccourci: Option<&str>,
    etiquette: Option<&str>,
) -> f32 {
    largeur_choix_avec(ui, texte, sous_ligne, false, raccourci, etiquette)
}

/// [`largeur_choix`], avec ou sans glyphe devant la sous-ligne.
pub(crate) fn largeur_choix_avec(
    ui: &Ui,
    texte: &str,
    sous_ligne: Option<&str>,
    glyphe: bool,
    raccourci: Option<&str>,
    etiquette: Option<&str>,
) -> f32 {
    let haut = mesure(ui, texte, TAILLE_TEXTE)
        + raccourci.map_or(0.0, |r| {
            LIGNE_ECART + mesure(ui, &touches::lisible(r), TAILLE_PETIT)
        });
    let bas = sous_ligne.map_or(0.0, |s| {
        mesure(ui, s, TAILLE_PETIT) + if glyphe { GLYPHE_SOUS_LIGNE } else { 0.0 }
    }) + etiquette.map_or(0.0, |e| {
        LIGNE_ECART + TAILLE_PETIT + 4.0 + mesure(ui, e, TAILLE_PETIT)
    });
    ILLUSTRE_MARGE + ILLUSTRE_LARGEUR + ILLUSTRE_ESPACE + haut.max(bas) + LIGNE_MARGE_DROITE
}

/// Où commence le texte d'un choix illustré, depuis son bord gauche : le même quel que soit
/// le nombre de cases.
pub fn texte_x() -> f32 {
    ILLUSTRE_MARGE + ILLUSTRE_LARGEUR + ILLUSTRE_ESPACE
}

/// Un texte sur une ligne, coupé (« … ») au-delà de `largeur`.
fn coupe(ui: &Ui, texte: &str, taille: f32, c: Rgb, largeur: f32) -> std::sync::Arc<egui::Galley> {
    let mut job =
        egui::text::LayoutJob::simple_singleline(texte.to_string(), FontId::proportional(taille), couleur(c));
    job.wrap = egui::text::TextWrapping::truncate_at_width(largeur.max(1.0));
    ui.painter().layout_job(job)
}

/// Dessine un choix illustré ; rend l'action de son clic.
#[allow(
    clippy::too_many_arguments,
    reason = "fonction publique, gardée pour les projets ; `dessiner_choix_vu` prend ces arguments en un seul"
)]
pub fn dessiner_choix(
    ui: &mut Ui,
    p: &Palette,
    cle: &str,
    texte: &str,
    sous_ligne: Option<&str>,
    illustration: &[Case],
    raccourci: Option<&str>,
    actif: bool,
    etiquette: Option<&str>,
) -> Option<Geste> {
    dessiner_choix_vu(
        ui,
        p,
        &ChoixVu {
            cle,
            texte,
            sous_ligne,
            ton_sous_ligne: None,
            illustration,
            raccourci,
            actif,
            etiquette,
        },
    )
}

/// Dessine un choix illustré (avec le ton de sa sous-ligne) ; rend l'action de son clic.
pub(crate) fn dessiner_choix_vu(ui: &mut Ui, p: &Palette, c: &ChoixVu<'_>) -> Option<Geste> {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ILLUSTRE_LIGNE), Sense::click());
    let arrondi = CornerRadius::same(LIGNE_ARRONDI);
    let accent = p.accent;
    if c.actif {
        let alpha = if r.is_pointer_button_down_on() {
            52
        } else if r.hovered() || r.has_focus() {
            44
        } else {
            30
        };
        ui.painter().rect_filled(
            rect,
            arrondi,
            egui::Color32::from_rgba_unmultiplied(accent.0, accent.1, accent.2, alpha),
        );
        let barre = Rect::from_center_size(
            pos2(rect.left() + ILLUSTRE_BARRE[0] / 2.0, rect.center().y),
            vec2(ILLUSTRE_BARRE[0], ILLUSTRE_BARRE[1]),
        );
        ui.painter()
            .rect_filled(barre, CornerRadius::same(2), couleur(accent));
    } else if r.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, arrondi, couleur(p.appui));
    } else if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, arrondi, couleur(p.survol));
    }
    // L'illustration : à gauche, largeur fixe, de 1 à 4 cases.
    cases::illustration(ui, p, rect, c.illustration);
    lignes_du_choix(ui, p, rect, c);
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, c.actif, c.texte));
    dessin::focus(ui, p, &r, LIGNE_ARRONDI);
    r.clicked().then(|| Geste::Action(c.cle.to_string()))
}

/// Les deux lignes de texte d'un choix illustré : le texte et son raccourci ; la sous-ligne
/// (dans son ton) et, actif, la coche et l'étiquette en accent.
fn lignes_du_choix(ui: &Ui, p: &Palette, rect: Rect, c: &ChoixVu<'_>) {
    let accent = p.accent;
    let x0 = rect.left() + texte_x();
    let x1 = rect.right() - LIGNE_MARGE_DROITE;
    let (y1, y2) = (rect.top() + 17.0, rect.top() + 37.0);
    let petit = FontId::proportional(TAILLE_PETIT);
    let mut fin1 = x1;
    if let Some(rac) = c.raccourci {
        let g =
            ui.painter()
                .layout_no_wrap(touches::lisible(rac), petit.clone(), couleur(p.texte_secondaire));
        fin1 -= g.size().x;
        ui.painter()
            .galley(pos2(fin1, y1 - g.size().y / 2.0), g, couleur(p.texte_secondaire));
    }
    let g = coupe(ui, c.texte, TAILLE_TEXTE, p.texte, fin1 - LIGNE_ECART / 2.0 - x0);
    ui.painter()
        .galley(pos2(x0, y1 - g.size().y / 2.0), g, couleur(p.texte));
    let mut fin2 = x1;
    if c.actif {
        if let Some(e) = c.etiquette {
            let g = ui
                .painter()
                .layout_no_wrap(e.to_string(), petit.clone(), couleur(accent));
            fin2 -= g.size().x;
            ui.painter()
                .galley(pos2(fin2, y2 - g.size().y / 2.0), g, couleur(accent));
            fin2 -= 4.0 + TAILLE_PETIT;
        } else {
            fin2 -= TAILLE_PETIT;
        }
        icone(
            ui,
            pos2(fin2 + TAILLE_PETIT / 2.0, y2),
            icones::COCHE,
            TAILLE_PETIT,
            accent,
        );
    }
    if let Some(s) = c.sous_ligne {
        let (teinte, glyphe) = style_sous_ligne(c.ton_sous_ligne, p);
        let mut x = x0;
        if let Some(gl) = glyphe {
            icone(ui, pos2(x + TAILLE_PETIT / 2.0, y2), gl, TAILLE_PETIT, teinte);
            x += GLYPHE_SOUS_LIGNE;
        }
        let g = coupe(ui, s, TAILLE_PETIT, teinte, fin2 - LIGNE_ECART / 2.0 - x);
        ui.painter()
            .galley(pos2(x, y2 - g.size().y / 2.0), g, couleur(teinte));
    }
}

#[cfg(test)]
mod essais;
