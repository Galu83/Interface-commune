//! Copier, couper et coller dans les champs (C-142), en calcul pur : ce que demande un raccourci,
//! ce qui se fait encore d'une demande qui a attendu, et le texte venu du presse-papiers tel qu'un
//! champ le reçoit. Ce texte vient d'un autre logiciel : il est borné, et jamais cru bien formé.

use std::time::Duration;

use super::Horodatage;

/// Une demande plus vieille que cela ne se fait plus : ni un texte collé, ni une copie posée,
/// longtemps après le geste.
pub(crate) const LIMITE: Duration = Duration::from_secs(2);

/// Le texte collé s'arrête là (en unités de Windows : un caractère ordinaire en fait une). Un
/// champ d'egui deviendrait très lent bien avant.
pub const TEXTE_MAX: usize = 100_000;

/// Ce que demande un raccourci.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestePressePapiers {
    /// Copier le texte choisi et le retirer du champ.
    Couper,
    /// Copier le texte choisi.
    Copier,
    /// Écrire dans le champ le texte du presse-papiers.
    Coller,
}

/// Les touches qui servent à copier, couper ou coller. Une lettre est celle que Windows donne, ou
/// la touche à sa place sur un clavier qui n'a pas nos lettres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchePressePapiers {
    /// Coupe, avec Ctrl.
    X,
    /// Copie, avec Ctrl.
    C,
    /// Colle, avec Ctrl.
    V,
    /// Coupe, avec Maj.
    Suppr,
    /// Copie avec Ctrl, colle avec Maj.
    Inser,
    /// La touche « Couper » de certains claviers.
    Couper,
    /// La touche « Copier » de certains claviers.
    Copier,
    /// La touche « Coller » de certains claviers.
    Coller,
}

/// Les touches tenues pendant l'appui.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tenues {
    /// Ctrl est tenue.
    pub ctrl: bool,
    /// Maj est tenue.
    pub maj: bool,
    /// Alt est tenue.
    pub alt: bool,
}

impl Tenues {
    fn ctrl_seul(self) -> bool {
        self.ctrl && !self.maj && !self.alt
    }
}

/// Les raccourcis qu'egui reconnaît lui-même sous Windows, ni plus ni moins.
pub fn geste(touche: TouchePressePapiers, tenues: Tenues) -> Option<GestePressePapiers> {
    match touche {
        TouchePressePapiers::Couper => Some(GestePressePapiers::Couper),
        TouchePressePapiers::Copier => Some(GestePressePapiers::Copier),
        TouchePressePapiers::Coller => Some(GestePressePapiers::Coller),
        TouchePressePapiers::X => tenues.ctrl_seul().then_some(GestePressePapiers::Couper),
        TouchePressePapiers::C => tenues.ctrl_seul().then_some(GestePressePapiers::Copier),
        TouchePressePapiers::V => tenues.ctrl_seul().then_some(GestePressePapiers::Coller),
        TouchePressePapiers::Suppr => tenues.maj.then_some(GestePressePapiers::Couper),
        TouchePressePapiers::Inser if tenues.ctrl => Some(GestePressePapiers::Copier),
        TouchePressePapiers::Inser => tenues.maj.then_some(GestePressePapiers::Coller),
    }
}

/// Cette demande a-t-elle trop attendu pour se faire encore ?
pub fn trop_tard<I: Horodatage>(demandee: I, maintenant: I) -> bool {
    maintenant.depuis_ou_zero(demandee) >= LIMITE
}

/// Un collage demandé, dont le texte n'est pas encore arrivé : la fenêtre et le champ qui
/// l'attendent, et depuis quand.
#[derive(Debug, Clone, Copy)]
pub struct Collage<F, C, I> {
    /// La fenêtre où le collage a été demandé.
    pub fenetre: F,
    /// Le champ où le texte doit arriver.
    pub champ: C,
    /// L'instant de la demande.
    pub depuis: I,
}

impl<F: PartialEq, C: PartialEq, I: Horodatage> Collage<F, C, I> {
    /// L'image de cette fenêtre regarde-t-elle si le texte est arrivé ? Une autre fenêtre le laisse
    /// à celle qui l'attend, sauf s'il est trop tard : elle libère alors la place.
    pub fn se_regarde(&self, fenetre: F, maintenant: I) -> bool {
        self.fenetre == fenetre || trop_tard(self.depuis, maintenant)
    }

    /// Le texte arrivé se colle-t-il ? Seulement à temps, dans la même fenêtre et le même champ
    /// (`champ` : celui qui a le clavier) ; sinon, il est jeté.
    pub fn se_colle(&self, fenetre: F, champ: Option<C>, maintenant: I) -> bool {
        self.fenetre == fenetre && champ.as_ref() == Some(&self.champ) && !trop_tard(self.depuis, maintenant)
    }
}

/// Le texte lu dans le presse-papiers de Windows (UTF-16) : jusqu'au premier zéro ; un caractère
/// coupé en deux par la limite est retiré, et ce qui n'est pas un caractère devient « � ».
pub fn texte_des_unites(unites: &[u16]) -> String {
    let texte = unites.split(|u| *u == 0).next().unwrap_or_default();
    let entier = match texte {
        [debut @ .., 0xD800..=0xDBFF] => debut,
        tout => tout,
    };
    String::from_utf16_lossy(entier)
}

/// Le texte tel qu'un champ l'attend ; rien s'il n'en reste rien.
pub fn pour_un_champ(texte: &str) -> Option<String> {
    let texte = texte.replace("\r\n", "\n").replace('\0', "");
    (!texte.is_empty()).then_some(texte)
}

#[cfg(test)]
mod essais {
    use super::*;

    const SANS: Tenues = Tenues {
        ctrl: false,
        maj: false,
        alt: false,
    };
    const CTRL: Tenues = Tenues { ctrl: true, ..SANS };
    const MAJ: Tenues = Tenues { maj: true, ..SANS };

    /// Chaque touche, avec chaque combinaison de touches tenues : rien d'autre ne copie ni ne colle.
    #[test]
    fn les_raccourcis_de_windows_ni_plus_ni_moins() {
        use GestePressePapiers::{Coller, Copier, Couper};
        // Dans l'ordre : sans rien, Ctrl, Maj, Ctrl+Maj, puis de même avec Alt.
        let cas = [
            (
                TouchePressePapiers::X,
                [None, Some(Couper), None, None, None, None, None, None],
            ),
            (
                TouchePressePapiers::C,
                [None, Some(Copier), None, None, None, None, None, None],
            ),
            (
                TouchePressePapiers::V,
                [None, Some(Coller), None, None, None, None, None, None],
            ),
            (
                TouchePressePapiers::Suppr,
                [None, None, Some(Couper), Some(Couper)]
                    .repeat(2)
                    .try_into()
                    .unwrap(),
            ),
            (
                TouchePressePapiers::Inser,
                [None, Some(Copier), Some(Coller), Some(Copier)]
                    .repeat(2)
                    .try_into()
                    .unwrap(),
            ),
            (TouchePressePapiers::Couper, [Some(Couper); 8]),
            (TouchePressePapiers::Copier, [Some(Copier); 8]),
            (TouchePressePapiers::Coller, [Some(Coller); 8]),
        ];
        for (touche, attendus) in cas {
            for (n, attendu) in attendus.into_iter().enumerate() {
                let tenues = Tenues {
                    ctrl: n & 1 != 0,
                    maj: n & 2 != 0,
                    alt: n & 4 != 0,
                };
                assert_eq!(geste(touche, tenues), attendu, "{touche:?} {tenues:?}");
            }
        }
        assert_eq!(geste(TouchePressePapiers::V, CTRL), Some(Coller));
        assert_eq!(geste(TouchePressePapiers::Inser, MAJ), Some(Coller));
    }

    /// À 2 s tout juste, c'est trop tard ; une horloge qui recule ne compte pas.
    #[test]
    fn au_bout_de_deux_secondes_rien_ne_se_fait() {
        let s = Duration::from_millis;
        assert!(!trop_tard(s(500), s(500)));
        assert!(!trop_tard(s(500), s(2_499)));
        assert!(trop_tard(s(500), s(2_500)));
        assert!(!trop_tard(s(500), s(0)));
    }

    #[test]
    fn le_texte_ne_se_colle_que_la_ou_il_est_attendu() {
        let s = Duration::from_millis;
        let c = Collage {
            fenetre: "volet",
            champ: 1,
            depuis: s(0),
        };
        assert!(c.se_regarde("volet", s(100)) && c.se_colle("volet", Some(1), s(100)));
        // Un autre champ, ou plus aucun : jeté.
        assert!(!c.se_colle("volet", Some(2), s(100)));
        assert!(!c.se_colle("volet", None, s(100)));
        // Une autre fenêtre le laisse à la sienne, même au champ du même nom.
        assert!(!c.se_regarde("autre", s(100)));
        assert!(!c.se_colle("autre", Some(1), s(100)));
        // Trop tard : n'importe quelle fenêtre le jette.
        for fenetre in ["volet", "autre"] {
            assert!(c.se_regarde(fenetre, s(2_000)));
            assert!(!c.se_colle(fenetre, Some(1), s(2_000)));
        }
    }

    #[test]
    fn le_texte_s_arrete_au_zero_et_jamais_au_milieu_d_un_caractere() {
        let unites: Vec<u16> = "aé😀".encode_utf16().collect();
        assert_eq!(texte_des_unites(&unites), "aé😀");
        assert_eq!(texte_des_unites(&unites[..3]), "aé");
        assert_eq!(texte_des_unites(&[97, 0, 98]), "a");
        assert_eq!(texte_des_unites(&[0, 98]), "");
        assert_eq!(texte_des_unites(&[]), "");
    }

    /// Un texte mal formé, venu de n'importe où : remplacé, jamais une panique.
    #[test]
    fn un_texte_mal_forme_passe_quand_meme() {
        assert_eq!(texte_des_unites(&[0xDC00, 97]), "\u{FFFD}a");
        assert_eq!(texte_des_unites(&[0xD800, 97]), "\u{FFFD}a");
        assert_eq!(texte_des_unites(&[97, 0xD83D, 0, 98]), "a");
    }

    #[test]
    fn les_fins_de_ligne_et_les_zeros() {
        assert_eq!(pour_un_champ("a\r\nb\0c\nd").as_deref(), Some("a\nbc\nd"));
        assert_eq!(pour_un_champ("\0\0"), None);
        assert_eq!(pour_un_champ(""), None);
    }

    proptest::proptest! {
        /// Des unités quelconques venues d'un autre logiciel (le presse-papiers est à tous) :
        /// jamais de panique, rien après le premier zéro, jamais plus long que ce qui a été lu ;
        /// le champ reçoit un texte sans zéro, ou rien.
        #[test]
        fn des_unites_quelconques_ne_font_rien_de_mal(
            unites in proptest::collection::vec(proptest::prelude::any::<u16>(), 0..512)
        ) {
            let texte = texte_des_unites(&unites);
            let avant_le_zero = unites.iter().take_while(|u| **u != 0).count();
            proptest::prop_assert!(!texte.contains('\0'));
            proptest::prop_assert!(texte.encode_utf16().count() <= avant_le_zero);
            if let Some(champ) = pour_un_champ(&texte) {
                proptest::prop_assert!(!champ.is_empty() && !champ.contains('\0'));
                proptest::prop_assert!(champ.len() <= texte.len());
            }
        }
    }
}
