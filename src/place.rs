//! Où ouvrir le volet et le petit menu de l'icône, et où rouvrir les Paramètres. Comme les
//! menus de Windows 11 : collé à la barre des tâches, en face de l'icône, en entier sur son
//! écran.
//!
//! Le calcul vit dans le cœur (`ic_coeur::placement`, bloc D) et y est testé sans fenêtre ;
//! ce module le reprend à ses chemins, avec l'instant de la bibliothèque
//! (`std::time::Instant`).
//!
//! Le cœur ne prend que des rectangles typés (`Limites`, `Emplacement`). Les tableaux [`Rect`]
//! et [`Place`] ne vivent qu'ici, pour l'API d'avant (`tests/compatibilite/`) : chaque fonction
//! publique ci-dessous les convertit, appelle le cœur et reconvertit.

use ic_coeur::placement as coeur;

pub(crate) use ic_coeur::placement::{
    ECART_MENU, Emplacement, Limites, Retenue, a_sa_taille, coin_d_arrivee, garder_visible, icone_de_repli,
    placer_au_point,
};
pub use ic_coeur::placement::{MARGE_LOIN, PlacementVolet};

/// Un rectangle en pixels, en tableau : gauche, haut, droite, bas (droite et bas exclus), comme
/// le `RECT` de Windows. Le cœur le lit en `Limites`.
pub type Rect = [i32; 4];

/// Une place de fenêtre, en tableau : gauche, haut, largeur, hauteur, en pixels. Le cœur la lit
/// en `Emplacement`.
pub type Place = [i32; 4];

/// La place des Paramètres à retenir d'une ouverture à l'autre ; `None` si elle n'a pas de
/// sens (fenêtre réduite : Windows la range très loin de l'écran ; taille minuscule).
pub fn place_valable(f: Place) -> Option<Place> {
    coeur::place_valable(Emplacement::de_la_place(f)).map(Emplacement::en_place)
}

/// Le centre d'un rectangle, sans débordement, juste aussi avec des coordonnées négatives (un
/// écran au-dessus ou à gauche de l'écran principal).
pub fn centre_de(r: Rect) -> [i32; 2] {
    Limites::du_rect(r).centre()
}

/// L'écran (son rang dans `ecrans`) qui contient la plus grande part de `r`, comme
/// `MonitorFromRect` de Windows ; `None` si `r` ne touche aucun écran.
pub fn ecran_de(r: Rect, ecrans: &[Rect]) -> Option<usize> {
    coeur::ecran_de(Limites::du_rect(r), ecrans.iter().copied().map(Limites::du_rect))
}

/// Où poser la fenêtre quand Windows change son échelle (`WM_DPICHANGED`) : le déplacement
/// `demande` (gauche, haut, largeur, hauteur) est remplacé par le rectangle `suggere` (gauche,
/// haut, droite, bas) de Windows, sauf ce que les drapeaux `SWP_NOMOVE` (`sans_place`) et
/// `SWP_NOSIZE` (`sans_taille`) interdisent (le pourquoi :
/// [`ic_coeur::placement::place_au_changement_d_echelle`]).
pub fn place_au_changement_d_echelle(
    demande: Place,
    sans_place: bool,
    sans_taille: bool,
    suggere: Rect,
) -> Place {
    coeur::place_au_changement_d_echelle(
        Emplacement::de_la_place(demande),
        sans_place,
        sans_taille,
        Limites::du_rect(suggere),
    )
    .en_place()
}

/// Le coin (gauche, haut) d'une fenêtre de `taille` (pixels) centrée dans la zone de
/// travail ; une fenêtre plus grande que la zone part de son coin.
pub fn centrer(taille: [i32; 2], travail: Rect) -> [i32; 2] {
    coeur::centrer(taille, Limites::du_rect(travail))
}

/// Le coin (gauche, haut) d'une fenêtre de `taille` (pixels) posée loin de `point` dans la zone
/// de travail ([`MARGE_LOIN`] au moins entre elle et lui, quand c'est possible ; la règle :
/// [`ic_coeur::placement::loin_de`]).
pub fn loin_de(taille: [i32; 2], travail: Rect, point: [i32; 2]) -> [i32; 2] {
    coeur::loin_de(taille, Limites::du_rect(travail), point)
}

/// Le suivi de la place d'une fenêtre ouverte ([`ic_coeur::placement::SuiviDePlace`]),
/// compté en `Instant`.
pub(crate) type SuiviDePlace = ic_coeur::placement::SuiviDePlace<std::time::Instant>;

/// Un rectangle egui vers celui du cœur ([`ic_coeur::placement::plan::Rectangle`]).
pub(crate) fn vers_le_coeur(r: egui::Rect) -> ic_coeur::placement::plan::Rectangle {
    ic_coeur::placement::plan::Rectangle::de_min_max([r.min.x, r.min.y], [r.max.x, r.max.y])
}

/// Un rectangle du cœur vers egui.
pub(crate) fn vers_egui(r: ic_coeur::placement::plan::Rectangle) -> egui::Rect {
    egui::Rect::from_min_max(egui::pos2(r.min[0], r.min[1]), egui::pos2(r.max[0], r.max[1]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les fonctions aux tableaux de l'API d'avant rendent ce que rend le cœur, une fois les
    /// tableaux lus dans le bon sens : (gauche, haut, droite, bas) pour un `Rect`, (gauche,
    /// haut, largeur, hauteur) pour une `Place`.
    #[test]
    fn tableaux_de_l_api_et_types_du_coeur() {
        let ecrans: [Rect; 2] = [[0, 0, 1920, 1200], [-320, -1440, 2240, 0]];
        assert_eq!(ecran_de([100, -700, 1100, 0], &ecrans), Some(1));
        assert_eq!(centre_de([533, -498, 1483, 172]), [1008, -163]);
        assert_eq!(place_valable([100, 80, 940, 660]), Some([100, 80, 940, 660]));
        assert_eq!(place_valable([-32_000, 80, 940, 660]), None);
        assert_eq!(
            place_au_changement_d_echelle([10, 20, 300, 400], false, false, [533, -498, 1483, 172]),
            [533, -498, 950, 670]
        );
        assert_eq!(centrer([200, 100], [-1920, 0, -920, 500]), [-1520, 200]);
        assert_eq!(
            loin_de([500, 300], [0, 0, 1920, 1040], [960, 520]),
            coeur::loin_de([500, 300], Limites::du_rect([0, 0, 1920, 1040]), [960, 520])
        );
    }

    /// L'aller et retour entre egui et le cœur ne change rien, pas même un rectangle vide ;
    /// le cœur calcule comme egui (largeur, centre, réduction, union).
    #[test]
    fn rectangles_egui_et_coeur() {
        let r = egui::Rect::from_min_size(egui::pos2(10.5, -3.25), egui::vec2(120.0, 44.75));
        assert_eq!(vers_egui(vers_le_coeur(r)), r);
        assert_eq!(vers_egui(vers_le_coeur(egui::Rect::NOTHING)), egui::Rect::NOTHING);
        let c = vers_le_coeur(r);
        assert_eq!(c.largeur(), r.width());
        assert_eq!(c.hauteur(), r.height());
        assert_eq!(c.centre(), [r.center().x, r.center().y]);
        assert_eq!(vers_egui(c.reduit(4.0)), r.shrink(4.0));
        let a = egui::Rect::from_min_max(egui::pos2(-7.0, 2.0), egui::pos2(3.0, 90.0));
        assert_eq!(vers_egui(c.union(vers_le_coeur(a))), r.union(a));
    }
}
