//! Ce qu'un carré coloré montre (bloc F) : le logo de l'appareil si la police d'icônes l'a,
//! sinon sa lettre ; ce qu'une case d'écran montre (allumée, en veille, débranchée, pas vue) ; et
//! le texte lisible sur la couleur d'une zone. Le dessin vit dans
//! `interface_commune::pastilles` et `interface_commune::seuils`.

use super::couleurs::{Palette, Rgb, contraste};

/// Ce qu'un carré montre : le logo (glyphe), ou la lettre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marque {
    /// Un caractère de la police d'icônes.
    Logo(char),
    /// Une lettre ordinaire.
    Lettre(char),
}

/// Le logo si la police d'icônes l'a (`disponible`), sinon la lettre, sinon rien : jamais un
/// carré vide à la place d'un glyphe absent. La police est passée en paramètre.
pub fn marque(logo: Option<char>, lettre: Option<char>, disponible: impl Fn(char) -> bool) -> Option<Marque> {
    logo.filter(|&g| disponible(g))
        .map(Marque::Logo)
        .or_else(|| lettre.map(Marque::Lettre))
}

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

/// L'état que montre une case : `etat` s'il n'est pas `Normal`, sinon `Debranche` si l'ancien
/// drapeau `debranche` est vrai.
pub fn etat_montre(etat: EtatCase, debranche: bool) -> EtatCase {
    match etat {
        EtatCase::Normal if debranche => EtatCase::Debranche,
        EtatCase::Normal | EtatCase::Debranche | EtatCase::PasVue => etat,
    }
}

/// Le dessin d'une case d'écran dans un choix illustré, son état et sa veille réunis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VueCase {
    /// L'écran marche : sa couleur et sa marque.
    Allume,
    /// En veille : un fond sombre, un bord en tirets, la lune.
    Veille,
    /// Débranché : la case garde sa place, mais toute en pâle ([`OPACITE_DEBRANCHE`]).
    Debranche,
    /// Pas vu par le PC : une case grise hachurée ([`couleurs_pas_vue`]).
    PasVue,
}

/// L'opacité d'une case d'écran débranché : tout son dessin (fond, marque, bord, pied).
pub const OPACITE_DEBRANCHE: f32 = 0.4;

/// Le dessin d'une case : débranchée ou pas vue l'emporte sur la veille (un écran que le PC n'a
/// pas ne peut pas être en veille).
pub fn vue_case(etat: EtatCase, veille: bool) -> VueCase {
    match etat {
        EtatCase::Debranche => VueCase::Debranche,
        EtatCase::PasVue => VueCase::PasVue,
        EtatCase::Normal if veille => VueCase::Veille,
        EtatCase::Normal => VueCase::Allume,
    }
}

/// Les couleurs d'une case pas vue, selon le thème : (fond, hachures, bord, logo). Le logo est
/// le texte secondaire du thème, lisible sur le fond (au moins 4,5:1).
pub fn couleurs_pas_vue(p: &Palette) -> [Rgb; 4] {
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

/// Un texte lisible (noir ou blanc) sur la couleur d'une zone : pour écrire dans une zone ou
/// sur une pastille de sa couleur. À contraste égal, le noir.
pub fn texte_sur(zone: Rgb) -> Rgb {
    let (noir, blanc) = (Rgb(0, 0, 0), Rgb(255, 255, 255));
    if contraste(zone, noir) >= contraste(zone, blanc) {
        noir
    } else {
        blanc
    }
}

#[cfg(test)]
mod essais {
    use super::super::couleurs::ChoixWindows;
    use super::*;

    #[test]
    fn le_logo_si_la_police_l_a_sinon_la_lettre() {
        let tout = |_: char| true;
        let rien = |_: char| false;
        assert_eq!(
            marque(Some('\u{E7F4}'), Some('A'), tout),
            Some(Marque::Logo('\u{E7F4}'))
        );
        assert_eq!(
            marque(Some('\u{E7F4}'), Some('A'), rien),
            Some(Marque::Lettre('A'))
        );
        assert_eq!(marque(None, Some('A'), tout), Some(Marque::Lettre('A')));
        assert_eq!(marque(Some('\u{E7F4}'), None, rien), None);
        assert_eq!(marque(None, None, tout), None);
    }

    #[test]
    fn debranche_l_emporte_sur_la_veille() {
        assert_eq!(vue_case(EtatCase::Normal, false), VueCase::Allume);
        assert_eq!(vue_case(EtatCase::Normal, true), VueCase::Veille);
        assert_eq!(vue_case(EtatCase::Debranche, false), VueCase::Debranche);
        assert_eq!(vue_case(EtatCase::Debranche, true), VueCase::Debranche);
    }

    #[test]
    fn pas_vue_l_emporte_sur_la_veille() {
        assert_eq!(vue_case(EtatCase::PasVue, false), VueCase::PasVue);
        assert_eq!(vue_case(EtatCase::PasVue, true), VueCase::PasVue);
    }

    /// L'ancien `debranche` vaut `EtatCase::Debranche` ; un état donné l'emporte.
    #[test]
    fn ancien_debranche_et_etat() {
        assert_eq!(etat_montre(EtatCase::default(), false), EtatCase::Normal);
        assert_eq!(etat_montre(EtatCase::Normal, true), EtatCase::Debranche);
        assert_eq!(etat_montre(EtatCase::Debranche, false), EtatCase::Debranche);
        assert_eq!(etat_montre(EtatCase::PasVue, true), EtatCase::PasVue);
    }

    /// La case pas vue se lit dans les deux thèmes : le logo ressort de son fond (au moins
    /// 4,5:1), les hachures se voient sur le fond, et le fond n'est ni celui du volet ni blanc.
    #[test]
    fn pas_vue_lisible_en_clair_et_en_sombre() {
        for sombre in [false, true] {
            let p = Palette::de(&ChoixWindows {
                sombre,
                ..Default::default()
            });
            let [fond, hachure, bord, logo] = couleurs_pas_vue(&p);
            assert!(contraste(logo, fond) >= 4.5, "logo, sombre = {sombre}");
            assert!(contraste(hachure, fond) >= 1.3, "hachures, sombre = {sombre}");
            assert!(contraste(bord, p.fond_menu) >= 1.3, "bord, sombre = {sombre}");
            assert_ne!(fond, p.fond_menu);
        }
    }

    #[test]
    fn le_texte_sur_une_zone_est_lisible() {
        assert_eq!(texte_sur(Rgb(255, 255, 0)), Rgb(0, 0, 0));
        assert_eq!(texte_sur(Rgb(0, 40, 160)), Rgb(255, 255, 255));
    }
}
