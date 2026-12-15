//! Ce qu'un carré coloré montre (bloc F) : le logo de l'appareil si la police d'icônes l'a,
//! sinon sa lettre ; ce qu'une case d'écran montre (allumée, en veille, débranchée, pas vue) ; et
//! le texte lisible sur la couleur d'une zone. Le dessin vit dans
//! `interface_commune::pastilles` et `interface_commune::seuils`.

use super::couleurs::{Palette, Rgb};
use super::mesures::PLAN_CASE_H_MIN;
use crate::placement::Emplacement;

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

/// Comment dessiner les cases d'écran d'un choix illustré : la rangée d'écrans égaux (lettre,
/// lune, pied), ou le vrai plan des écrans (sans pied, qui toucherait l'écran du dessous ;
/// seulement la couleur si une case est trop petite pour porter une lettre).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreCase {
    /// La rangée d'écrans égaux.
    Rangee,
    /// Une case du plan, avec sa lettre ou sa lune.
    Plan,
    /// Une case du plan, sa couleur seule.
    PlanCouleur,
}

/// Les places des écrans (pixels du bureau), si **toutes** ont une surface
/// ([`Emplacement::a_une_surface`]) : l'illustration est alors le vrai plan des écrans ; sinon
/// (une place manque ou ne vaut rien, ou aucune case), `None` : la rangée.
pub fn places_du_plan(places: impl IntoIterator<Item = Option<Emplacement>>) -> Option<Vec<Emplacement>> {
    let places: Vec<Emplacement> = places
        .into_iter()
        .map(|p| p.filter(|p| p.a_une_surface()))
        .collect::<Option<_>>()?;
    (!places.is_empty()).then_some(places)
}

/// Le genre des cases d'un plan, selon leurs hauteurs dessinées (points) : la couleur seule si
/// la plus petite fait moins de [`PLAN_CASE_H_MIN`] (une lettre y serait écrasée, et il ne
/// faut pas fausser les proportions en agrandissant la case).
pub fn genre_du_plan(hauteurs: impl IntoIterator<Item = f32>) -> GenreCase {
    let plus_petite = hauteurs.into_iter().fold(f32::MAX, f32::min);
    if plus_petite < PLAN_CASE_H_MIN {
        GenreCase::PlanCouleur
    } else {
        GenreCase::Plan
    }
}

#[cfg(test)]
mod essais {
    use super::super::couleurs::{ChoixWindows, contraste};
    use super::*;

    /// Le plan ne sert que si TOUTES les cases ont une place valide.
    #[test]
    fn plan_ou_rangee() {
        let e = Emplacement::de_la_place;
        let ok = [Some(e([0, 0, 100, 100])), Some(e([100, 0, 100, 100]))];
        assert_eq!(
            places_du_plan(ok),
            Some(vec![e([0, 0, 100, 100]), e([100, 0, 100, 100])])
        );
        assert_eq!(
            places_du_plan([Some(e([-5, -9, 1, 1]))]),
            Some(vec![e([-5, -9, 1, 1])])
        );
        for faux in [
            None,
            Some([0, 0, 0, 100]),
            Some([0, 0, 100, 0]),
            Some([0, 0, -1, 5]),
            Some([0, 0, 5, -1]),
        ] {
            assert_eq!(places_du_plan([ok[0], faux.map(e)]), None, "{faux:?}");
        }
        assert_eq!(places_du_plan([]), None);
    }

    /// La plus petite case fait-elle moins de 12 points ? Alors seulement la couleur.
    #[test]
    fn petite_case_en_couleur_seule() {
        assert_eq!(genre_du_plan([30.0, 20.0, 12.0]), GenreCase::Plan);
        assert_eq!(genre_du_plan([30.0, 11.9, 40.0]), GenreCase::PlanCouleur);
        assert_eq!(genre_du_plan([]), GenreCase::Plan);
        assert_eq!(PLAN_CASE_H_MIN, 12.0);
    }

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
}
