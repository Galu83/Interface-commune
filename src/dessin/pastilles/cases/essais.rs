//! Les essais des cases d'écran : le plan des écrans, débranchée et pas vue.

use super::*;
use crate::briques::{self, Brique};
use crate::mesures::ILLUSTRE_LIGNE;
use crate::pastilles::{ChoixVu, couleurs_pastilles, dessiner_choix_vu, texte_x};
use crate::theme::ChoixWindows;

fn case_ecran(l: char) -> Case {
    Case {
        lettre: Some(l),
        couleur: Some(couleurs_pastilles()[0]),
        ..Default::default()
    }
}

fn avec_place(place: Option<[i32; 4]>) -> Case {
    Case {
        place,
        ..case_ecran('A')
    }
}

fn zone() -> Rect {
    Rect::from_min_max(pos2(10.0, 4.0), pos2(115.0, 48.0))
}

/// Le cas du propriétaire (valeurs inventées) : un fixe 2560×1440 à gauche, un portable
/// 2560×1440 à droite, et sous lui l'écran intégré, plus petit, 1920×1200.
fn cas_proprietaire() -> Vec<[i32; 4]> {
    vec![
        [0, 0, 2560, 1440],
        [2560, 0, 2560, 1440],
        [2560, 1440, 1920, 1200],
    ]
}

fn proche(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// Le plan ne sert que si TOUTES les cases ont une place valide (la règle : le cœur,
/// `places_du_plan`) : ici, la place lue de chaque case.
#[test]
fn plan_ou_rangee() {
    let ok = [Some([0, 0, 100, 100]), Some([100, 0, 100, 100])];
    let c: Vec<Case> = ok.iter().map(|p| avec_place(*p)).collect();
    assert_eq!(
        places_du_plan(c.iter().map(|c| c.place.map(Emplacement::de_la_place))).map(|v| v.len()),
        Some(2)
    );
    let c = [avec_place(ok[0]), avec_place(None)];
    assert_eq!(
        places_du_plan(c.iter().map(|c| c.place.map(Emplacement::de_la_place))),
        None
    );
}

/// La plus petite case fait-elle moins de 12 points ? Alors seulement la couleur.
#[test]
fn plan_petite_case_en_couleur_seule() {
    let r = plan_des_cases(&cas_proprietaire(), zone());
    assert_eq!(
        genre_du_plan(r.iter().map(Rect::height)),
        Genre::Plan,
        "le cas du propriétaire garde ses lettres"
    );
    // Un petit écran à côté d'un très grand : sa case tombe sous 12 points.
    let r = plan_des_cases(&[[0, 0, 3840, 2160], [3840, 0, 800, 480]], zone());
    assert!(r[1].height() < ic_coeur::theme::mesures::PLAN_CASE_H_MIN);
    assert_eq!(genre_du_plan(r.iter().map(Rect::height)), Genre::PlanCouleur);
    // Les proportions ne sont pas faussées : la case garde son rapport 5/3.
    assert!(proche(
        (r[1].width() + 2.0) / (r[1].height() + 2.0),
        800.0 / 480.0
    ));
}

/// Le plan se dessine dans le volet (3 cases, puis une place manquante : la rangée, puis
/// 5 cases : 4 au plus), sans changer la hauteur de la ligne.
#[test]
fn plan_dans_le_volet() {
    let p = Palette::de(&ChoixWindows::default());
    let ctx = egui::Context::default();
    let cas = |cases: Vec<Case>| {
        let mut h = 0.0;
        let mut sortie = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 300.0))),
                ..Default::default()
            },
            |ui| {
                let h0 = ui.cursor().top();
                let choix = ChoixVu {
                    cle: "c",
                    texte: "Choix",
                    sous_ligne: Some("sous"),
                    ton_sous_ligne: None,
                    illustration: &cases,
                    raccourci: None,
                    actif: true,
                    etiquette: None,
                };
                dessiner_choix_vu(ui, &p, &choix);
                h = ui.cursor().top() - h0;
            },
        );
        sortie.textures_delta.clear();
        h
    };
    let places = cas_proprietaire();
    let trois: Vec<Case> = places.iter().map(|q| avec_place(Some(*q))).collect();
    // La référence : la rangée d'aujourd'hui (sans place).
    let rangee = cas(vec![case_ecran('A'); 3]);
    assert!(
        (ILLUSTRE_LIGNE..=ILLUSTRE_LIGNE + 8.0).contains(&rangee),
        "{rangee}"
    );
    assert_eq!(cas(trois.clone()), rangee);
    let mut manque = trois.clone();
    manque[2].place = None;
    assert_eq!(cas(manque), rangee);
    let cinq: Vec<Case> = (0..5).map(|i| avec_place(Some([i * 100, 0, 100, 100]))).collect();
    assert_eq!(cas(cinq), rangee);
}

/// Le texte ne bouge pas, avec ou sans plan : la zone du plan garde la largeur d'aujourd'hui.
#[test]
fn plan_ne_deplace_pas_le_texte() {
    assert!(ILLUSTRE_MARGE + ILLUSTRE_LARGEUR <= texte_x());
}

/// Les formes dessinées pour un choix illustré de ces cases (rangée, ou plan avec places).
fn formes_du_choix(cases: Vec<Case>) -> Vec<egui::epaint::ClippedShape> {
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::polices::polices_ou_vides());
    let p = Palette::de(&ChoixWindows::default());
    let l = vec![Brique::ChoixIllustre {
        cle: "c".into(),
        texte: "Choix".into(),
        sous_ligne: None,
        illustration: cases,
        raccourci: None,
        actif: false,
        etiquette_active: None,
        ton_sous_ligne: None,
        confirmer: None,
    }];
    let mut formes = Vec::new();
    for _ in 0..2 {
        let entree = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 200.0))),
            ..Default::default()
        };
        let mut sortie = ctx.run_ui(entree, |ui| {
            briques::dessiner(ui, &p, &l);
        });
        sortie.textures_delta.clear();
        formes = sortie.shapes;
    }
    formes
}

/// Un écran à la fois débranché et en veille se dessine comme un écran débranché, dans la
/// rangée comme dans le plan ; et ce dessin n'est pas celui de la veille.
#[test]
fn debranche_l_emporte_sur_la_veille() {
    let places = [Some([0, 0, 1920, 1080]), Some([1920, 0, 1920, 1080])];
    // Sans places : la rangée ; avec : le plan des écrans.
    for place in [[None, None], places] {
        let choix = |veille: bool, debranche: bool| {
            let mut b = case_ecran('B');
            b.veille = veille;
            b.debranche = debranche;
            vec![
                Case {
                    place: place[0],
                    ..case_ecran('A')
                },
                Case { place: place[1], ..b },
            ]
        };
        let les_deux = formes_du_choix(choix(true, true));
        assert_eq!(les_deux, formes_du_choix(choix(false, true)), "{place:?}");
        assert_ne!(les_deux, formes_du_choix(choix(true, false)), "{place:?}");
        assert_ne!(les_deux, formes_du_choix(choix(false, false)), "{place:?}");
    }
}

/// L'ancien `debranche` vaut `EtatCase::Debranche` ; un `etat` donné l'emporte ; le dessin de
/// `debranche: true` est exactement celui de `etat: Debranche` (rien ne change pour KVMSoft).
#[test]
fn ancien_debranche_et_etat() {
    let base = case_ecran('B');
    assert_eq!(base.etat_montre(), EtatCase::Normal);
    let ancien = Case {
        debranche: true,
        ..base
    };
    assert_eq!(ancien.etat_montre(), EtatCase::Debranche);
    let nouveau = Case {
        etat: EtatCase::Debranche,
        ..base
    };
    assert_eq!(nouveau.etat_montre(), EtatCase::Debranche);
    let pas_vue = Case {
        etat: EtatCase::PasVue,
        debranche: true,
        ..base
    };
    assert_eq!(pas_vue.etat_montre(), EtatCase::PasVue);
    assert_eq!(
        formes_du_choix(vec![case_ecran('A'), ancien]),
        formes_du_choix(vec![case_ecran('A'), nouveau])
    );
}

/// Une case pas vue : son propre dessin (ni celui de la case normale, ni celui de la case
/// débranchée), qui l'emporte sur la veille, dans la rangée comme dans le plan.
#[test]
fn pas_vue_se_distingue_et_l_emporte_sur_la_veille() {
    let places = [Some([0, 0, 1920, 1080]), Some([1920, 0, 1920, 1080])];
    for place in [[None, None], places] {
        let choix = |veille: bool, etat: EtatCase| {
            vec![
                Case {
                    place: place[0],
                    ..case_ecran('A')
                },
                Case {
                    place: place[1],
                    veille,
                    etat,
                    ..case_ecran('B')
                },
            ]
        };
        let pas_vue = formes_du_choix(choix(false, EtatCase::PasVue));
        assert_eq!(
            pas_vue,
            formes_du_choix(choix(true, EtatCase::PasVue)),
            "{place:?}"
        );
        assert_ne!(
            pas_vue,
            formes_du_choix(choix(false, EtatCase::Debranche)),
            "{place:?}"
        );
        assert_ne!(
            pas_vue,
            formes_du_choix(choix(false, EtatCase::Normal)),
            "{place:?}"
        );
        assert_ne!(
            pas_vue,
            formes_du_choix(choix(true, EtatCase::Normal)),
            "{place:?}"
        );
    }
}
