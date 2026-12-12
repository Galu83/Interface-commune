//! Les briques du volet : le logiciel décrit ses réglages rapides ([`Brique`]), la
//! bibliothèque les dessine, toutes aux mêmes marges, hauteurs et tailles de texte
//! ([`crate::mesures`]). Aucun logiciel ne dessine son volet lui-même (règles : interface
//! Windows 11, point 6).

use egui::{Align2, CornerRadius, FontId, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use crate::Valeur;
pub use crate::dessin::alerte::Alerte;
use crate::dessin::couleur::couleur;
use crate::dessin::polices::semibold;
use crate::dessin::{self, icone, interrupteur, ligne};
use crate::icones;
use crate::mesures::{
    LIGNE_ARRONDI, LIGNE_ECART, LIGNE_ICONE, LIGNE_ICONE_X, LIGNE_MARGE_DROITE, LIGNE_TEXTE_X, VOLET_ECART,
    VOLET_LIGNE, VOLET_RACCOURCI, VOLET_SECTION, VOLET_SEGMENTS,
};
use crate::pastilles;
pub use crate::pastilles::{Badge, Case, EtatCase, Pastille};
pub use crate::theme::Ton;
use crate::theme::{Palette, Rgb, TAILLE_PETIT, TAILLE_TEXTE};
use crate::touches;
use ic_coeur::textes::avec_unite;

mod appareil;
use appareil::texte_x;

/// Une brique du volet.
#[derive(Debug, Clone, PartialEq)]
pub enum Brique {
    /// Un réglage oui/non : un clic le change (`Reglages::changer`, `Valeur::Booleen`) sans
    /// fermer le volet.
    Interrupteur {
        /// La clé du réglage que le clic change.
        cle: String,
        /// Une icône à gauche (Segoe Fluent Icons).
        glyphe: Option<char>,
        /// Le nom du réglage.
        texte: String,
        /// Le réglage est sur « oui ».
        actif: bool,
    },
    /// Un choix parmi d'autres : coché ou non, un raccourci à droite ; un clic ferme le volet
    /// et rend `cle` (`Reglages::action`).
    Choix {
        /// L'action rendue au clic.
        cle: String,
        /// Une icône à gauche, remplacée par la coche quand il est choisi.
        glyphe: Option<char>,
        /// Ce qui s'affiche.
        texte: String,
        /// C'est le choix en cours : une coche en accent.
        coche: bool,
        /// Au format « ctrl+alt+k » ; il s'affiche en toutes lettres.
        raccourci: Option<String>,
    },
    /// Un choix segmenté (2 à 4 options) : un clic change `cle` (`Valeur::Texte`, la clé de
    /// l'option) sans fermer le volet.
    Segments {
        /// La clé du réglage que le clic change.
        cle: String,
        /// (clé, texte) de chaque option.
        options: Vec<(String, String)>,
        /// La clé de l'option en cours.
        choisie: String,
    },
    /// Un appareil : icône, nom, pourcentage et sa barre, une sous-ligne. Avec une clé, un
    /// clic ferme le volet et la rend.
    Appareil {
        /// L'action rendue au clic ; `None` : la ligne ne se clique pas.
        cle: Option<String>,
        /// L'icône (Segoe Fluent Icons), sauf si `plus` donne une image.
        glyphe: char,
        /// Le nom de l'appareil.
        nom: String,
        /// Son niveau, de 0 à 1 ; `None` : inconnu.
        pourcentage: Option<f32>,
        /// Une précision en petit, sous le nom.
        sous_ligne: Option<String>,
        /// Ce qui s'ajoute au besoin (image, couleur du niveau, charge, éteint, bouton) ;
        /// `Default` : l'appareil simple, un glyphe et la barre à la couleur d'accent.
        plus: PlusAppareil,
    },
    /// Un titre de section.
    Section(String),
    /// Une liste discrète de raccourcis : (ce qu'il fait, ses touches).
    Raccourcis(Vec<(String, String)>),
    /// Une action : un clic ferme le volet et rend `cle`.
    Action {
        /// L'action rendue au clic.
        cle: String,
        /// L'icône à gauche (Segoe Fluent Icons).
        glyphe: char,
        /// Ce qui s'affiche.
        texte: String,
    },
    /// Une rangée d'appareils (ordinateurs, claviers…) en pastilles colorées, sur 2 colonnes
    /// (retour à la ligne à partir de 3), sous un titre facultatif. Une pastille avec `cle` :
    /// un clic ferme le volet et rend la clé. Couleurs : [`ic_coeur::theme::couleurs_pastilles`].
    Pastilles {
        /// Le titre au-dessus de la rangée.
        titre: Option<String>,
        /// De gauche à droite, puis de haut en bas.
        pastilles: Vec<Pastille>,
    },
    /// Un choix à deux lignes avec l'illustration de ce qu'il fait (une case par écran, de 1 à
    /// 4) : texte et raccourci, sous-ligne et, quand il est actif, la coche et `etiquette_active`
    /// en accent, une barre d'accent à gauche. Un clic ferme le volet et rend `cle` ; avec
    /// `confirmer`, il montre d'abord l'alerte ([`crate::alerte`]).
    ChoixIllustre {
        /// L'action rendue au clic (ou par l'alerte, voir `confirmer`).
        cle: String,
        /// Le nom du choix.
        texte: String,
        /// Une précision en petit, sous le nom.
        sous_ligne: Option<String>,
        /// Les écrans, dans l'ordre de la rangée quand ils n'ont pas tous une place.
        illustration: Vec<Case>,
        /// Au format « ctrl+alt+k » ; il s'affiche en toutes lettres.
        raccourci: Option<String>,
        /// C'est le choix en cours.
        actif: bool,
        /// Un mot à côté de la coche (« Actif »), montré seulement s'il est en cours.
        etiquette_active: Option<String>,
        /// Le ton de la sous-ligne (`Ton::Attention` : jaune foncé en clair, jaune en sombre,
        /// avec le triangle devant) ; `None` : le gris d'avant.
        ton_sous_ligne: Option<Ton>,
        /// Un clic ne ferme pas le volet : il montre cette alerte, et seul son bouton
        /// « confirmer » rend `cle`. `None` : le clic rend `cle` tout de suite.
        confirmer: Option<Alerte>,
    },
}

/// L'image d'un appareil, dessinée par le logiciel : une texture du même contexte egui (par
/// exemple l'icône de l'appareil dans le style choisi par l'utilisateur).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageAppareil {
    /// La texture à dessiner, tenue en vie par le logiciel.
    pub texture: egui::TextureId,
    /// Son côté, en points : dessinée à sa taille réelle (pixels / pixels par point), jamais
    /// agrandie, au plus [`VOLET_TUILE`](crate::mesures::VOLET_TUILE) moins 6.
    pub cote: f32,
    /// Le fond de sa tuile (par exemple la couleur de la barre des tâches, que l'icône
    /// suppose) ; `None` : sans tuile.
    pub fond: Option<Rgb>,
}

/// Ce qu'une brique « appareil » peut montrer de plus que son glyphe, son nom et son niveau.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlusAppareil {
    /// Une image dans une tuile de [`VOLET_TUILE`](crate::mesures::VOLET_TUILE) points, à la place du glyphe ; la ligne
    /// prend alors au moins la hauteur de la tuile.
    pub image: Option<ImageAppareil>,
    /// La couleur de la barre et de l'éclair (vert, orange, rouge selon le niveau…) ; `None` :
    /// l'accent.
    pub teinte: Option<Rgb>,
    /// Le texte du niveau à la place de « 42 % » (« ≈ 50 % » pour un niveau approché).
    pub niveau: Option<String>,
    /// En charge : un éclair devant le niveau.
    pub en_charge: bool,
    /// Éteint : nom et niveau en texte secondaire, image pâlie.
    pub eteint: bool,
    /// Un petit bouton à droite de la sous-ligne : (clé rendue à `Reglages::action`, volet
    /// fermé ; texte), par exemple « Oublier » un appareil éteint.
    pub bouton: Option<(String, String)>,
    /// Une bulle d'aide sur le niveau (par exemple ce que veut dire « ≈ »).
    pub aide_niveau: Option<String>,
}

/// Ce que fait un clic sur une brique.
#[derive(Debug, Clone, PartialEq)]
pub enum GesteBrique {
    /// Fermer le volet, puis faire cette action.
    Action(String),
    /// Changer ce réglage tout de suite, le volet reste ouvert.
    Changer(String, Valeur),
}

/// Un niveau de 0 à 1 en pourcentage, avec l'espace insécable : « 42\u{a0}% » (C-98).
fn pourcent(v: f32) -> String {
    avec_unite(format!("{:.0}", v.clamp(0.0, 1.0) * 100.0), "%")
}

/// La largeur qu'il faut aux briques pour tout montrer sur une ligne (points).
pub(crate) fn largeur(ui: &Ui, briques: &[Brique]) -> f32 {
    let mesure = |t: &str, taille: f32| {
        ui.painter()
            .layout_no_wrap(t.to_string(), FontId::proportional(taille), egui::Color32::WHITE)
            .size()
            .x
    };
    briques
        .iter()
        .map(|b| match b {
            Brique::Interrupteur { texte, .. } => {
                dessin::largeur_ligne(mesure(texte, TAILLE_TEXTE), Some(40.0))
            }
            Brique::Choix { texte, raccourci, .. } => dessin::largeur_ligne(
                mesure(texte, TAILLE_TEXTE),
                raccourci
                    .as_deref()
                    .map(|r| mesure(&touches::lisible(r), TAILLE_PETIT)),
            ),
            Brique::Segments { options, .. } => {
                options
                    .iter()
                    .map(|(_, t)| mesure(t, TAILLE_TEXTE) + 24.0)
                    .fold(0.0, f32::max)
                    * options.len() as f32
                    + 2.0 * LIGNE_MARGE_DROITE
            }
            Brique::Appareil {
                nom,
                sous_ligne,
                plus,
                ..
            } => {
                let niveau = mesure(plus.niveau.as_deref().unwrap_or("100\u{a0}%"), TAILLE_PETIT)
                    + if plus.en_charge { TAILLE_PETIT + 4.0 } else { 0.0 };
                let bouton = plus
                    .bouton
                    .as_ref()
                    .map_or(0.0, |(_, t)| mesure(t, TAILLE_PETIT) + 20.0 + LIGNE_ECART);
                let sous = sous_ligne.as_deref().map_or(0.0, |s| mesure(s, TAILLE_PETIT)) + bouton;
                dessin::largeur_ligne(mesure(nom, TAILLE_TEXTE).max(sous), Some(niveau))
                    + (texte_x(plus) - LIGNE_TEXTE_X)
            }
            Brique::Section(t) => LIGNE_MARGE_DROITE * 2.0 + mesure(t, TAILLE_PETIT),
            Brique::Raccourcis(l) => l
                .iter()
                .map(|(t, k)| {
                    2.0 * LIGNE_MARGE_DROITE
                        + mesure(t, TAILLE_PETIT)
                        + LIGNE_ECART
                        + mesure(&touches::lisible(k), TAILLE_PETIT)
                })
                .fold(0.0, f32::max),
            Brique::Action { texte, .. } => dessin::largeur_ligne(mesure(texte, TAILLE_TEXTE), None),
            Brique::Pastilles { titre, pastilles } => {
                pastilles::largeur_pastilles(ui, titre.as_deref(), pastilles)
            }
            Brique::ChoixIllustre {
                texte,
                sous_ligne,
                raccourci,
                etiquette_active,
                ton_sous_ligne,
                ..
            } => pastilles::largeur_choix_avec(
                ui,
                texte,
                sous_ligne.as_deref(),
                pastilles::glyphe_sous_ligne(*ton_sous_ligne).is_some(),
                raccourci.as_deref(),
                etiquette_active.as_deref(),
            ),
        })
        .fold(0.0, f32::max)
}

/// Dessine les briques, de haut en bas ; rend le geste de l'utilisateur.
pub fn dessiner(ui: &mut Ui, p: &Palette, briques: &[Brique]) -> Option<GesteBrique> {
    let mut geste = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = VOLET_ECART;
        for b in briques {
            if let Some(g) = brique(ui, p, b) {
                geste = Some(g);
            }
        }
    });
    geste
}

fn texte_ligne(ui: &Ui, p: &Palette, rect: egui::Rect, y: f32, texte: &str, taille: f32, secondaire: bool) {
    ui.painter().text(
        pos2(rect.left() + LIGNE_TEXTE_X, y),
        Align2::LEFT_CENTER,
        texte,
        FontId::proportional(taille),
        couleur(if secondaire { p.texte_secondaire } else { p.texte }),
    );
}

fn fond_survol(ui: &Ui, p: &Palette, rect: egui::Rect, r: &egui::Response) {
    let f = if r.is_pointer_button_down_on() {
        Some(p.appui)
    } else if r.hovered() || r.has_focus() {
        Some(p.survol)
    } else {
        None
    };
    if let Some(f) = f {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(LIGNE_ARRONDI), couleur(f));
    }
}

fn brique(ui: &mut Ui, p: &Palette, b: &Brique) -> Option<GesteBrique> {
    match b {
        Brique::Interrupteur {
            cle,
            glyphe,
            texte,
            actif,
        } => brique_interrupteur(ui, p, cle, *glyphe, texte, *actif),
        Brique::Choix {
            cle,
            glyphe,
            texte,
            coche,
            raccourci,
        } => brique_choix(ui, p, cle, *glyphe, texte, *coche, raccourci.as_deref()),
        Brique::Segments {
            cle,
            options,
            choisie,
        } => brique_segments(ui, p, cle, options, choisie),
        Brique::Appareil {
            cle,
            glyphe,
            nom,
            pourcentage,
            sous_ligne,
            plus,
        } => appareil::appareil(
            ui,
            p,
            cle.as_deref(),
            *glyphe,
            nom,
            *pourcentage,
            sous_ligne.as_deref(),
            plus,
        ),
        Brique::Section(t) => {
            brique_section(ui, p, t);
            None
        }
        Brique::Raccourcis(liste) => {
            brique_raccourcis(ui, p, liste);
            None
        }
        Brique::Action { cle, glyphe, texte } => ligne(ui, p, *glyphe, p.texte, texte, None)
            .clicked()
            .then(|| GesteBrique::Action(cle.clone())),
        Brique::Pastilles { titre, pastilles } => {
            pastilles::dessiner_pastilles(ui, p, titre.as_deref(), pastilles)
        }
        Brique::ChoixIllustre {
            cle,
            texte,
            sous_ligne,
            illustration,
            raccourci,
            actif,
            etiquette_active,
            ton_sous_ligne,
            confirmer: _,
        } => pastilles::dessiner_choix_vu(
            ui,
            p,
            &pastilles::ChoixVu {
                cle,
                texte,
                sous_ligne: sous_ligne.as_deref(),
                ton_sous_ligne: *ton_sous_ligne,
                illustration,
                raccourci: raccourci.as_deref(),
                actif: *actif,
                etiquette: etiquette_active.as_deref(),
            },
        ),
    }
}

/// Un réglage oui/non : la ligne entière ou l'interrupteur le change.
fn brique_interrupteur(
    ui: &mut Ui,
    p: &Palette,
    cle: &str,
    glyphe: Option<char>,
    texte: &str,
    actif: bool,
) -> Option<GesteBrique> {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), VOLET_LIGNE), Sense::click());
    fond_survol(ui, p, rect, &r);
    if let Some(g) = glyphe {
        icone(
            ui,
            pos2(rect.left() + LIGNE_ICONE_X, rect.center().y),
            g,
            LIGNE_ICONE,
            p.texte,
        );
    }
    texte_ligne(ui, p, rect, rect.center().y, texte, TAILLE_TEXTE, false);
    let mut v = actif;
    let place = egui::Rect::from_center_size(
        pos2(rect.right() - LIGNE_MARGE_DROITE - 20.0, rect.center().y),
        vec2(40.0, crate::mesures::BOUTON_HAUTEUR),
    );
    let bascule = ui.put(place, |ui: &mut Ui| interrupteur(ui, p, &mut v));
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, actif, texte));
    dessin::focus(ui, p, &r, LIGNE_ARRONDI);
    (r.clicked() || bascule.clicked()).then(|| GesteBrique::Changer(cle.to_string(), Valeur::Booleen(!actif)))
}

/// Un choix parmi d'autres : la coche s'il est choisi, sinon son glyphe ; le raccourci à droite.
fn brique_choix(
    ui: &mut Ui,
    p: &Palette,
    cle: &str,
    glyphe: Option<char>,
    texte: &str,
    coche: bool,
    raccourci: Option<&str>,
) -> Option<GesteBrique> {
    let (g, c) = if coche {
        (icones::COCHE, p.accent)
    } else {
        (glyphe.unwrap_or(' '), p.texte)
    };
    let raccourci = raccourci.map(touches::lisible);
    ligne(ui, p, g, c, texte, raccourci.as_deref())
        .clicked()
        .then(|| GesteBrique::Action(cle.to_string()))
}

/// Des segments côte à côte : un clic sur un autre segment le choisit.
fn brique_segments(
    ui: &mut Ui,
    p: &Palette,
    cle: &str,
    options: &[(String, String)],
    choisie: &str,
) -> Option<GesteBrique> {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), VOLET_SEGMENTS), Sense::hover());
    let rect = rect.shrink2(vec2(LIGNE_MARGE_DROITE, 0.0));
    let n = options.len().max(1) as f32;
    let w = rect.width() / n;
    let mut geste = None;
    for (i, (k, t)) in options.iter().enumerate() {
        let case = egui::Rect::from_min_size(
            pos2(rect.left() + w * i as f32, rect.top()),
            vec2(w, rect.height()),
        );
        let r = ui.interact(case, ui.scope_id().with(("segment", cle, k)), Sense::click());
        let oui = k == choisie;
        let fond = if oui {
            p.accent
        } else if r.hovered() {
            p.survol
        } else {
            p.controle
        };
        ui.painter()
            .rect_filled(case.shrink(1.0), CornerRadius::same(LIGNE_ARRONDI), couleur(fond));
        ui.painter().text(
            case.center(),
            Align2::CENTER_CENTER,
            t,
            FontId::proportional(TAILLE_TEXTE),
            couleur(if oui { p.sur_accent } else { p.texte }),
        );
        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, oui, t));
        dessin::focus(ui, p, &r, LIGNE_ARRONDI);
        if r.clicked() && !oui {
            geste = Some(GesteBrique::Changer(cle.to_string(), Valeur::Texte(k.clone())));
        }
    }
    ui.painter().rect_stroke(
        rect,
        CornerRadius::same(LIGNE_ARRONDI),
        Stroke::new(1.0, couleur(p.bord_controle)),
        StrokeKind::Inside,
    );
    geste
}

/// Un titre de section, en petit et en gras.
fn brique_section(ui: &mut Ui, p: &Palette, t: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), VOLET_SECTION), Sense::hover());
    ui.painter().text(
        pos2(rect.left() + LIGNE_MARGE_DROITE, rect.bottom() - 6.0),
        Align2::LEFT_BOTTOM,
        t,
        semibold(TAILLE_PETIT),
        couleur(p.texte_secondaire),
    );
}

/// Des raccourcis rappelés : le texte à gauche, la touche en toutes lettres à droite.
fn brique_raccourcis(ui: &mut Ui, p: &Palette, liste: &[(String, String)]) {
    for (t, k) in liste {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), VOLET_RACCOURCI), Sense::hover());
        let y = rect.center().y;
        let petit = FontId::proportional(TAILLE_PETIT);
        ui.painter().text(
            pos2(rect.left() + LIGNE_MARGE_DROITE, y),
            Align2::LEFT_CENTER,
            t,
            petit.clone(),
            couleur(p.texte_secondaire),
        );
        ui.painter().text(
            pos2(rect.right() - LIGNE_MARGE_DROITE, y),
            Align2::RIGHT_CENTER,
            touches::lisible(k),
            petit,
            couleur(p.texte_secondaire),
        );
    }
}

#[cfg(test)]
mod essais;
