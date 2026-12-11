//! Le bandeau, le badge, la case « pas vue », le ton d'une sous-ligne et l'alerte d'un choix à
//! confirmer (C-118 à C-122), la place loin d'un point (C-124).

use interface_commune as ic;
use interface_commune::briques::{Badge, Brique, Case, Confirmation, EtatCase, Pastille, Ton};

#[test]
fn les_noms_et_les_signatures_restent() {
    let _: fn(&mut egui::Ui, &ic::Palette, &ic::bandeau::Bandeau) = ic::bandeau::dessiner;
    let _: fn(Ton, &ic::Palette) -> ic::Rgb = ic::bandeau::couleur_glyphe;
    let _: fn(&dyn ic::Logiciel) -> Option<ic::bandeau::Bandeau> = |l| l.bandeau();
    let _: fn(&egui::Context, &str) = ic::alerte::montrer;
    let _: fn(&egui::Context) = ic::alerte::retirer;
    let _: fn(f32, f32, f32, Option<f32>) -> f32 = ic::alerte::haut_des_boutons;
    let _: (f64, f32) = (ic::alerte::DELAI_BOUTONS, ic::alerte::MARGE_SOURIS);
    let _: fn(
        &dyn ic::Logiciel,
        &str,
        ic::capture::Options,
    ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::volet_alerte;
    let _: fn([i32; 2], [i32; 4], [i32; 2]) -> [i32; 2] = ic::place::loin_de;
    let _: i32 = ic::place::MARGE_LOIN;
    let _: char = ic::icones::DEBRANCHE;
    let _: fn(Ton, &ic::Palette) -> ic::Rgb = Ton::couleur;
    let _: fn(Ton) -> char = Ton::glyphe;
    let _: fn(Ton, bool) -> ic::Rgb = Ton::fond_bandeau;
    let _: fn(&Case) -> EtatCase = Case::etat_montre;
}

/// Les nouveaux champs s'écrivent en entier, et chaque type est le même à tous ses chemins.
#[test]
fn les_champs_et_les_chemins_restent() {
    let _ = ic::bandeau::Bandeau {
        ton: Ton::Bon,
        titre: String::new(),
        phrase: String::new(),
    };
    let confirmer: ic::alerte::Confirmation = Confirmation {
        titre: String::new(),
        phrase: String::new(),
        confirmer: String::new(),
        annuler: String::new(),
    };
    let tons: [ic::theme::Ton; 5] = [
        ic::toutes_faites::Ton::Normal,
        Ton::Bon,
        Ton::EnCours,
        Ton::Attention,
        Ton::Probleme,
    ];
    let etats: [ic::pastilles::EtatCase; 3] = [EtatCase::Normal, EtatCase::Debranche, EtatCase::PasVue];
    let badge: ic::pastilles::Badge = Badge::Attention;
    let _ = Pastille {
        cle: None,
        lettre: 'A',
        couleur: ic::Rgb(0, 0, 0),
        nom: String::new(),
        mention: None,
        logo: None,
        glyphe: None,
        absent: false,
        badge: Some(badge),
    };
    let _ = Brique::ChoixIllustre {
        cle: String::new(),
        texte: String::new(),
        sous_ligne: None,
        illustration: vec![Case {
            lettre: None,
            logo: None,
            couleur: None,
            veille: false,
            debranche: false,
            place: None,
            etat: etats[2],
        }],
        raccourci: None,
        actif: false,
        etiquette_active: None,
        ton_sous_ligne: Some(tons[3]),
        confirmer: Some(confirmer),
    };
}
