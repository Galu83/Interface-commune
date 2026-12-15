//! La fenêtre « simple », en calcul pur (bloc H, ce qui s'y décide) : la largeur de son contenu,
//! et ce que valident un clic ou Entrée sur ses boutons, avec la confirmation au second clic. Le
//! dessin vit dans `interface_commune::toutes_faites` (`src/dessin/toutes_faites/simple.rs`).

/// La largeur du contenu d'une fenêtre simple, par défaut (points).
pub const LARGEUR: f32 = 440.0;
/// La largeur du contenu d'une fenêtre simple, au moins (points).
pub const LARGEUR_MIN: f32 = 240.0;
/// La largeur du contenu d'une fenêtre simple, au plus (points).
pub const LARGEUR_MAX: f32 = 900.0;
/// La hauteur d'une fenêtre simple à son ouverture, avant que son contenu ne soit mesuré
/// (points) : elle prend ensuite la hauteur de son contenu.
pub const HAUTEUR_A_L_OUVERTURE: f32 = 160.0;

/// La largeur du contenu (points, sans les marges) pour la largeur voulue par le logiciel :
/// bornée entre [`LARGEUR_MIN`] et [`LARGEUR_MAX`] ; 0 (ou moins) : [`LARGEUR`].
pub fn largeur(voulue: f32) -> f32 {
    if voulue > 0.0 {
        voulue.clamp(LARGEUR_MIN, LARGEUR_MAX)
    } else {
        LARGEUR
    }
}

/// Un bouton du bas, tel que la décision le voit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoutonVu<'a> {
    /// Ce que le rappel reçoit quand on le valide.
    pub cle: &'a str,
    /// Entrée le valide : c'est un bouton d'accent, et il est actif.
    pub par_entree: bool,
    /// Non vide : un premier clic demande cette confirmation, le second valide.
    pub question: &'a str,
}

/// Le bouton cliqué, tel que le dessin le rend à [`valider`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoutonClique {
    /// Sa clé : ce que le rappel reçoit s'il est validé.
    pub cle: String,
    /// Sa question de confirmation ; vide : il valide au premier clic.
    pub question: String,
}

/// Ce que valide un geste sur les boutons : `clic`, le bouton cliqué ;
/// `entree`, Entrée pressée. Sans clic ni confirmation en attente, Entrée vaut un clic sur le
/// premier bouton que [`BoutonVu::par_entree`] désigne. Un bouton qui a une question ne valide
/// qu'au second geste : le premier le met en attente (`confirmer`). Rend la clé validée.
pub fn valider<'a>(
    confirmer: &mut Option<String>,
    clic: Option<BoutonClique>,
    entree: bool,
    boutons: impl IntoIterator<Item = BoutonVu<'a>>,
) -> Option<String> {
    let clic = match clic {
        Some(c) => Some(c),
        None if entree && confirmer.is_none() => {
            boutons.into_iter().find(|b| b.par_entree).map(|b| BoutonClique {
                cle: b.cle.to_string(),
                question: b.question.to_string(),
            })
        }
        None => None,
    };
    let BoutonClique { cle, question } = clic?;
    if !question.is_empty() && confirmer.as_deref() != Some(cle.as_str()) {
        *confirmer = Some(cle);
        None
    } else {
        *confirmer = None;
        Some(cle)
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn largeur_bornee_ou_par_defaut() {
        assert_eq!(largeur(0.0), LARGEUR);
        assert_eq!(largeur(-5.0), LARGEUR);
        assert_eq!(largeur(0.5), LARGEUR_MIN);
        assert_eq!(largeur(100.0), LARGEUR_MIN);
        assert_eq!(largeur(LARGEUR_MIN), LARGEUR_MIN);
        assert_eq!(largeur(500.0), 500.0);
        assert_eq!(largeur(LARGEUR_MAX), LARGEUR_MAX);
        assert_eq!(largeur(5_000.0), LARGEUR_MAX);
        assert_eq!((LARGEUR_MIN, LARGEUR, LARGEUR_MAX), (240.0, 440.0, 900.0));
    }

    fn boutons() -> [BoutonVu<'static>; 3] {
        [
            BoutonVu {
                cle: "effacer",
                par_entree: false,
                question: "Tout effacer ?",
            },
            BoutonVu {
                cle: "garder",
                par_entree: true,
                question: "",
            },
            BoutonVu {
                cle: "encore",
                par_entree: true,
                question: "",
            },
        ]
    }

    fn clic(cle: &str, question: &str) -> Option<BoutonClique> {
        Some(BoutonClique {
            cle: cle.into(),
            question: question.into(),
        })
    }

    /// Rien de cliqué, pas d'Entrée : rien.
    #[test]
    fn sans_geste_rien() {
        let mut attente = None;
        assert_eq!(valider(&mut attente, None, false, boutons()), None);
        assert_eq!(attente, None);
    }

    /// Un clic sur un bouton sans question le valide tout de suite.
    #[test]
    fn un_clic_valide() {
        let mut attente = None;
        assert_eq!(
            valider(&mut attente, clic("garder", ""), false, boutons()),
            Some("garder".into())
        );
        assert_eq!(attente, None);
    }

    /// Un bouton à confirmer : le premier clic attend, le second valide ; un autre bouton
    /// cliqué entre les deux remet l'attente à zéro.
    #[test]
    fn confirmation_au_second_clic() {
        let mut attente = None;
        let q = "Tout effacer ?";
        assert_eq!(valider(&mut attente, clic("effacer", q), false, boutons()), None);
        assert_eq!(attente.as_deref(), Some("effacer"));
        assert_eq!(
            valider(&mut attente, clic("effacer", q), false, boutons()),
            Some("effacer".into())
        );
        assert_eq!(attente, None);
        // Premier clic, puis un autre bouton : il valide, et l'attente tombe.
        assert_eq!(valider(&mut attente, clic("effacer", q), false, boutons()), None);
        assert_eq!(
            valider(&mut attente, clic("garder", ""), false, boutons()),
            Some("garder".into())
        );
        assert_eq!(attente, None);
    }

    /// Entrée valide le premier bouton d'accent actif ; pas quand une confirmation attend, ni
    /// quand un clic arrive en même temps (le clic l'emporte).
    #[test]
    fn entree_valide_le_bouton_d_accent() {
        let mut attente = None;
        assert_eq!(
            valider(&mut attente, None, true, boutons()),
            Some("garder".into())
        );
        assert_eq!(
            valider(&mut attente, clic("encore", ""), true, boutons()),
            Some("encore".into())
        );
        // Une confirmation attend : Entrée ne fait rien, l'attente reste.
        let mut attente = Some("effacer".to_string());
        assert_eq!(valider(&mut attente, None, true, boutons()), None);
        assert_eq!(attente.as_deref(), Some("effacer"));
        // Aucun bouton pour Entrée : rien.
        let mut attente = None;
        let sans = boutons().map(|b| BoutonVu {
            par_entree: false,
            ..b
        });
        assert_eq!(valider(&mut attente, None, true, sans), None);
    }

    /// Le bouton d'Entrée peut lui-même demander confirmation : Entrée deux fois.
    #[test]
    fn entree_sur_un_bouton_a_confirmer() {
        let a_confirmer = [BoutonVu {
            cle: "quitter",
            par_entree: true,
            question: "Quitter ?",
        }];
        let mut attente = None;
        assert_eq!(valider(&mut attente, None, true, a_confirmer), None);
        assert_eq!(attente.as_deref(), Some("quitter"));
        // Entrée, une confirmation attendant : rien ; le second clic valide.
        assert_eq!(valider(&mut attente, None, true, a_confirmer), None);
        assert_eq!(
            valider(&mut attente, clic("quitter", "Quitter ?"), false, a_confirmer),
            Some("quitter".into())
        );
    }
}
