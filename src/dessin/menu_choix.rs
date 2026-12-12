//! Le menu flottant de choix, au style des menus de Windows 11 : des lignes avec un glyphe sur
//! sa couleur (comme la pastille d'un appareil), un texte, un sous-texte et une coche.
//!
//! Il s'ouvre **dans la fenêtre** (une `egui::Area`), jamais dans une nouvelle fenêtre de
//! Windows, sous la case qui l'ouvre ou au-dessus si la place manque, sans sortir de la fenêtre.
//! Échap ou un clic à côté le ferme ; les flèches, Début, Fin et Entrée le conduisent au
//! clavier ; un contour de focus montre la ligne active.
//!
//! Deux parties, séparées :
//! - la **logique**, des fonctions pures testées sans fenêtre : [`suivre`] (ligne active,
//!   flèches, Début, Fin, Entrée, Échap, lignes grisées sautées), [`ligne_initiale`],
//!   [`placer`] (sous la case ou au-dessus), [`nom_accessible`] ;
//! - le **dessin** : [`afficher`], qui appelle ces fonctions (une ligne : `menu_choix/ligne.rs`).
//!
//! ```ignore
//! // Dans l'état du logiciel : `menu: MenuChoix`. Dans la page :
//! if r_case.clicked() {
//!     menu.basculer(&lignes);
//! }
//! match menu_choix::afficher(ui, p, &mut menu, id, r_case.rect, &lignes, "coché") {
//!     Some(Resultat::Choisi(rang)) => { /* lignes[rang].cle */ }
//!     Some(Resultat::Ferme) | None => {}
//! }
//! ```
//!
//! Le sens ne repose jamais sur la couleur seule : chaque ligne a son texte, et une coche
//! dessinée pour la ligne choisie. Chaque ligne a un nom pour le lecteur d'écran
//! ([`nom_accessible`] : texte, sous-texte, « coché »).

mod ligne;

use egui::{CornerRadius, Event, Id, Key, Modifiers, Order, Rect, Stroke, Ui, Vec2, vec2};

use crate::dessin::couleur::couleur;
use crate::dessin::polices::semibold;
use crate::mesures::{
    LARGEUR_MAX, LIGNE_ECART, LIGNE_ICONE, LIGNE_MARGE_DROITE, MENU_ECART, MENU_LARGEUR, MENU_LIGNE,
    MENU_MARGE, PASTILLE_LARGEUR,
};
use crate::place::{vers_egui, vers_le_coeur};
use crate::theme::{Palette, Rgb, TAILLE_PETIT, TAILLE_TEXTE};
use ligne::une_ligne;

/// Hauteur d'une ligne qui a un sous-texte.
pub(crate) const LIGNE_DOUBLE: f32 = 48.0;
/// Marge à gauche d'une ligne, et espace entre le carré coloré et le texte.
const MARGE_GAUCHE: f32 = 8.0;
const ESPACE_CARRE: f32 = 10.0;
/// Arrondi du menu (les menus de Windows 11).
const ARRONDI_MENU: u8 = 8;

// ---- Les lignes ------------------------------------------------------------------------

/// Une ligne du menu.
#[derive(Debug, Clone, PartialEq)]
pub struct LigneMenuChoix {
    /// Ce que le logiciel reçoit quand la ligne est choisie.
    pub cle: String,
    /// Un glyphe de Segoe Fluent Icons dans le carré coloré, à la place de la lettre. Absent
    /// de la police d'icônes : la lettre (jamais un carré vide).
    pub logo: Option<char>,
    /// La lettre du carré (aussi le repli du logo).
    pub lettre: Option<char>,
    /// La couleur du carré. `None` : un carré neutre (le fond des contrôles).
    pub couleur: Option<Rgb>,
    /// Ce qui s'affiche.
    pub texte: String,
    /// Une seconde ligne, en petit ; la ligne du menu est alors plus haute.
    pub sous_texte: Option<String>,
    /// La ligne choisie : une coche dessinée à droite.
    pub coche: bool,
    /// Une ligne grisée : on la voit, on ne la choisit pas, les flèches la sautent.
    pub grise: bool,
}

impl LigneMenuChoix {
    /// Une ligne simple : une clé et un texte, sans carré, sans coche.
    pub fn new(cle: impl Into<String>, texte: impl Into<String>) -> LigneMenuChoix {
        LigneMenuChoix {
            cle: cle.into(),
            logo: None,
            lettre: None,
            couleur: None,
            texte: texte.into(),
            sous_texte: None,
            coche: false,
            grise: false,
        }
    }

    fn a_un_carre(&self) -> bool {
        self.logo.is_some() || self.lettre.is_some() || self.couleur.is_some()
    }

    fn hauteur(&self) -> f32 {
        if self.sous_texte.is_some() {
            LIGNE_DOUBLE
        } else {
            MENU_LIGNE
        }
    }
}

/// Le nom d'une ligne pour le lecteur d'écran : le texte, le sous-texte, puis `mot_coche`
/// (« coché ») si elle est choisie. La couleur n'y est pour rien. Calcul pur, dans le cœur
/// ([`ic_coeur::gestes::choix::nom_accessible`], bloc F).
pub fn nom_accessible(l: &LigneMenuChoix, mot_coche: &str) -> String {
    ic_coeur::gestes::choix::nom_accessible(&l.texte, l.sous_texte.as_deref(), l.coche, mot_coche)
}

// ---- La logique (pure, dans le cœur) ---------------------------------------------------

// Les touches du menu et ce qu'elles font : du calcul pur, dans le cœur (bloc F), repris ici à
// leurs chemins d'aujourd'hui.
pub use ic_coeur::gestes::choix::{Effet, Touche, suivre};

/// La ligne active à l'ouverture : la ligne cochée si elle est libre, sinon la première
/// ligne libre, sinon aucune ([`ic_coeur::gestes::choix::initiale`]).
pub fn ligne_initiale(lignes: &[LigneMenuChoix]) -> Option<usize> {
    let cochees: Vec<bool> = lignes.iter().map(|l| l.coche).collect();
    let grisees: Vec<bool> = lignes.iter().map(|l| l.grise).collect();
    ic_coeur::gestes::choix::initiale(&cochees, &grisees)
}

/// Où poser un menu de `taille` pour la case `ancre`, dans `fenetre` : **sous la case** s'il y
/// a la place, sinon **au-dessus**, sinon du côté qui en a le plus (la hauteur est alors
/// réduite, le menu défile) ; jamais hors de la fenêtre. Calcul pur, dans le cœur
/// ([`ic_coeur::placement::plan::placer_le_menu`], bloc D) et testé là.
pub fn placer(ancre: Rect, taille: Vec2, fenetre: Rect) -> Rect {
    let place = ic_coeur::placement::plan::placer_le_menu(
        vers_le_coeur(ancre),
        [taille.x, taille.y],
        vers_le_coeur(fenetre),
    );
    vers_egui(place)
}

/// La hauteur du menu : ses lignes, leurs écarts et ses marges.
pub fn hauteur_totale(lignes: &[LigneMenuChoix]) -> f32 {
    let somme: f32 = lignes.iter().map(LigneMenuChoix::hauteur).sum();
    let ecarts = MENU_ECART * lignes.len().saturating_sub(1) as f32;
    somme + ecarts + 2.0 * MENU_MARGE
}

// ---- L'état et le dessin ---------------------------------------------------------------

/// Ce que le menu rend quand il se passe quelque chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultat {
    /// La ligne de ce rang est choisie (souris, Entrée) ; le menu est fermé.
    Choisi(usize),
    /// Fermé sans choix (Échap, clic à côté) ; le focus revient à la case.
    Ferme,
}

/// L'état d'un menu : ouvert ou non, la ligne active. Le logiciel en garde un par menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuChoix {
    ouvert: bool,
    active: Option<usize>,
    /// Le contour de focus ne se voit qu'au clavier.
    clavier: bool,
    /// Vrai une fois que le menu a été dessiné : la touche ou le clic qui l'a ouvert ne le
    /// refermera pas dans la même image.
    pret: bool,
}

impl MenuChoix {
    /// Le menu est montré.
    pub fn est_ouvert(&self) -> bool {
        self.ouvert
    }

    /// La ligne active (le rang), s'il y en a une.
    pub fn active(&self) -> Option<usize> {
        self.active
    }

    /// Ouvre le menu : la ligne cochée est active.
    pub fn ouvrir(&mut self, lignes: &[LigneMenuChoix]) {
        *self = MenuChoix {
            ouvert: true,
            active: ligne_initiale(lignes),
            clavier: true,
            pret: false,
        };
    }

    /// Ferme le menu, sans choix.
    pub fn fermer(&mut self) {
        *self = MenuChoix::default();
    }

    /// Ouvre s'il est fermé, ferme s'il est ouvert : le clic sur la case.
    pub fn basculer(&mut self, lignes: &[LigneMenuChoix]) {
        if self.ouvert {
            self.fermer();
        } else {
            self.ouvrir(lignes);
        }
    }
}

fn largeur_texte(ui: &Ui, t: &str, taille: f32, gras: bool) -> f32 {
    let police = if gras {
        semibold(taille)
    } else {
        egui::FontId::proportional(taille)
    };
    ui.painter()
        .layout_no_wrap(t.to_string(), police, egui::Color32::WHITE)
        .size()
        .x
}

/// La largeur du menu : la plus large ligne (carré, texte, sous-texte, coche), entre
/// [`MENU_LARGEUR`] et [`LARGEUR_MAX`].
pub fn largeur_menu(ui: &Ui, lignes: &[LigneMenuChoix]) -> f32 {
    let carre = lignes.iter().any(LigneMenuChoix::a_un_carre);
    let coche = lignes.iter().any(|l| l.coche);
    let gauche = MARGE_GAUCHE
        + if carre {
            PASTILLE_LARGEUR + ESPACE_CARRE
        } else {
            0.0
        };
    let droite = if coche {
        LIGNE_ECART + LIGNE_ICONE + LIGNE_MARGE_DROITE
    } else {
        LIGNE_MARGE_DROITE
    };
    let texte = lignes
        .iter()
        .map(|l| {
            largeur_texte(ui, &l.texte, TAILLE_TEXTE, false).max(
                l.sous_texte
                    .as_deref()
                    .map_or(0.0, |s| largeur_texte(ui, s, TAILLE_PETIT, false)),
            )
        })
        .fold(0.0, f32::max);
    (gauche + texte + droite + 2.0 * MENU_MARGE).clamp(MENU_LARGEUR, LARGEUR_MAX)
}

/// Les touches du clavier de cette image, consommées : le menu les prend, rien d'autre ne
/// les voit tant qu'il est ouvert.
fn touches_de_l_image(ui: &Ui) -> Vec<Touche> {
    let table = [
        (Key::ArrowUp, Touche::Haut),
        (Key::ArrowDown, Touche::Bas),
        (Key::Home, Touche::Debut),
        (Key::End, Touche::Fin),
        (Key::Enter, Touche::Entree),
        (Key::Escape, Touche::Echap),
    ];
    // Dans l'ordre où elles sont arrivées (deux flèches dans une image avancent de deux).
    let mut vues: Vec<(usize, Touche)> = Vec::new();
    ui.input_mut(|e| {
        for (rang, ev) in e.events.iter().enumerate() {
            if let Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = ev
                && modifiers.is_none()
                && let Some((_, t)) = table.iter().find(|(k, _)| k == key)
            {
                vues.push((rang, *t));
            }
        }
        for (k, _) in table {
            e.consume_key(Modifiers::NONE, k);
        }
    });
    vues.into_iter().map(|(_, t)| t).collect()
}

/// Dessine le menu s'il est ouvert, et le conduit (souris et clavier). `ancre` : la case qui
/// l'ouvre (le menu se place par rapport à elle) ; `id` : une clé propre à ce menu ;
/// `mot_coche` : « coché », pour le lecteur d'écran.
///
/// Rend `Some(Choisi(rang))` ou `Some(Ferme)` l'image où cela arrive (le menu est alors déjà
/// fermé), sinon `None`.
pub fn afficher(
    ui: &mut Ui,
    p: &Palette,
    menu: &mut MenuChoix,
    id: Id,
    ancre: Rect,
    lignes: &[LigneMenuChoix],
    mot_coche: &str,
) -> Option<Resultat> {
    if !menu.ouvert {
        return None;
    }
    if lignes.is_empty() {
        menu.fermer();
        return Some(Resultat::Ferme);
    }
    let dessinee_avant = menu.pret;
    menu.pret = true;

    // Le clavier : pas dans l'image d'ouverture (la touche qui ouvre ne choisit pas).
    if dessinee_avant && let Some(fin) = suivre_le_clavier(ui, menu, lignes) {
        return Some(fin);
    }

    let fenetre = ui.ctx().content_rect();
    let largeur = largeur_menu(ui, lignes);
    let complet = vec2(largeur, hauteur_totale(lignes));
    let place = placer(ancre, complet, fenetre);
    let defile = place.height() < complet.y - 0.5;
    let forme = Forme {
        carre: lignes.iter().any(LigneMenuChoix::a_un_carre),
        choix_unique: lignes.iter().any(|l| l.coche),
        mot_coche,
    };

    let mut choisi = None;
    let reponse = egui::Area::new(id)
        .order(Order::Foreground)
        .fixed_pos(place.min)
        .constrain(false)
        .fade_in(false)
        .show(ui.ctx(), |ui| {
            choisi = cadre(ui, p, menu, place, defile, lignes, &forme);
        });

    if let Some(i) = choisi {
        menu.fermer();
        return Some(Resultat::Choisi(i));
    }
    // Un clic à côté (ni dans le menu, ni sur la case) le ferme.
    if dessinee_avant && clic_dehors(ui, reponse.response.rect, ancre) {
        menu.fermer();
        return Some(Resultat::Ferme);
    }
    None
}

/// Les touches de l'image ; rend la fin du menu (choisi ou fermé) si l'une d'elles le ferme.
fn suivre_le_clavier(ui: &Ui, menu: &mut MenuChoix, lignes: &[LigneMenuChoix]) -> Option<Resultat> {
    let grisees: Vec<bool> = lignes.iter().map(|l| l.grise).collect();
    for t in touches_de_l_image(ui) {
        menu.clavier = true;
        match suivre(&grisees, menu.active, t) {
            Effet::Rien => {}
            Effet::Active(i) => menu.active = Some(i),
            Effet::Choisir(i) => {
                menu.fermer();
                return Some(Resultat::Choisi(i));
            }
            Effet::Fermer => {
                menu.fermer();
                return Some(Resultat::Ferme);
            }
        }
    }
    None
}

/// Vrai si un bouton de la souris a été pressé hors du menu et hors de la case qui l'ouvre.
fn clic_dehors(ui: &Ui, menu: Rect, ancre: Rect) -> bool {
    ui.input(|e| {
        e.events.iter().any(|ev| {
            matches!(ev, Event::PointerButton { pressed: true, pos, .. }
                if !menu.contains(*pos) && !ancre.contains(*pos))
        })
    })
}

/// Ce que toutes les lignes d'un menu partagent : un carré devant, une coche (choix unique),
/// le mot « coché » pour le lecteur d'écran.
struct Forme<'a> {
    carre: bool,
    choix_unique: bool,
    mot_coche: &'a str,
}

/// Le cadre du menu (fond, bord, ombre), qui défile s'il ne tient pas ; rend le rang de la
/// ligne cliquée.
fn cadre(
    ui: &mut Ui,
    p: &Palette,
    menu: &mut MenuChoix,
    place: Rect,
    defile: bool,
    lignes: &[LigneMenuChoix],
    forme: &Forme<'_>,
) -> Option<usize> {
    egui::Frame::new()
        .fill(couleur(p.fond_menu))
        .stroke(Stroke::new(1.0, couleur(p.bord_carte)))
        .corner_radius(CornerRadius::same(ARRONDI_MENU))
        .shadow(egui::Shadow {
            offset: [0, 4],
            blur: 16,
            spread: 0,
            color: egui::Color32::from_black_alpha(if p.sombre { 110 } else { 50 }),
        })
        .inner_margin(egui::Margin::same(MENU_MARGE as i8))
        .show(ui, |ui| {
            // Les marges, et le bord du cadre (un point de chaque côté).
            let autour = 2.0 * MENU_MARGE + 2.0;
            ui.set_width(place.width() - autour);
            ui.spacing_mut().item_spacing = vec2(0.0, MENU_ECART);
            if defile {
                egui::ScrollArea::vertical()
                    .max_height(place.height() - autour)
                    .show(ui, |ui| lignes_du_menu(ui, p, menu, lignes, forme))
                    .inner
            } else {
                lignes_du_menu(ui, p, menu, lignes, forme)
            }
        })
        .inner
}

/// Les lignes, l'une sous l'autre ; rend le rang de celle qu'on vient de cliquer.
fn lignes_du_menu(
    ui: &mut Ui,
    p: &Palette,
    menu: &mut MenuChoix,
    lignes: &[LigneMenuChoix],
    forme: &Forme<'_>,
) -> Option<usize> {
    let mut clic = None;
    for (i, l) in lignes.iter().enumerate() {
        if une_ligne(ui, p, menu, i, l, forme) {
            clic = Some(i);
        }
    }
    clic
}

#[cfg(test)]
mod essais;
