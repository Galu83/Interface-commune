//! Les essais des briques du volet : leurs hauteurs communes, leurs gestes, l'appareil, le
//! pourcentage.

use super::appareil::hauteur_appareil;
use super::*;
use crate::mesures::{VOLET_BOUTON, VOLET_SECTION, VOLET_SOUS_LIGNE, VOLET_TUILE};

fn toutes() -> Vec<Brique> {
    vec![
        Brique::Section("Écrans".into()),
        Brique::Interrupteur {
            cle: "auto".into(),
            glyphe: Some('\u{E7F4}'),
            texte: "Changer tout seul".into(),
            actif: false,
        },
        Brique::Choix {
            cle: "salon".into(),
            glyphe: None,
            texte: "Bureau du salon".into(),
            coche: true,
            raccourci: Some("Ctrl+Alt+1".into()),
        },
        Brique::Segments {
            cle: "mode".into(),
            options: vec![("a".into(), "Un".into()), ("b".into(), "Deux".into())],
            choisie: "a".into(),
        },
        Brique::Appareil {
            cle: None,
            glyphe: '\u{E7F4}',
            nom: "Souris".into(),
            pourcentage: Some(0.42),
            sous_ligne: Some("Chargée il y a 2 jours".into()),
            plus: PlusAppareil::default(),
        },
        Brique::Appareil {
            cle: None,
            glyphe: '\u{E7F4}',
            nom: "Casque éteint".into(),
            pourcentage: Some(0.22),
            sous_ligne: Some("Éteint · vu il y a 2 h".into()),
            plus: PlusAppareil {
                teinte: Some(crate::Rgb(0x80, 0x80, 0x80)),
                en_charge: true,
                eteint: true,
                bouton: Some(("oublier".into(), "Oublier".into())),
                niveau: Some("≈ 20 %".into()),
                ..Default::default()
            },
        },
        Brique::Raccourcis(vec![("Écran suivant".into(), "Ctrl+Alt+→".into())]),
        Brique::Action {
            cle: "relire".into(),
            glyphe: '\u{E72C}',
            texte: "Relire les écrans".into(),
        },
    ]
}

/// Une image des briques ; rend le geste et la hauteur dessinée.
fn image(ctx: &egui::Context, evts: Vec<egui::Event>) -> (Option<GesteBrique>, f32) {
    let p = Palette::de(&crate::theme::ChoixWindows::default());
    let entree = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 800.0))),
        events: evts,
        time: Some(ctx.input(|i| i.time) + 0.1),
        ..Default::default()
    };
    let mut rendu = (None, 0.0);
    let mut sortie = ctx.run_ui(entree, |ui| {
        let haut = ui.cursor().top();
        rendu.0 = dessiner(ui, &p, &toutes());
        rendu.1 = ui.cursor().top() - haut;
    });
    sortie.textures_delta.clear();
    rendu
}

fn clic(ctx: &egui::Context, pos: egui::Pos2) -> Option<GesteBrique> {
    let bouton = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    };
    image(ctx, vec![egui::Event::PointerMoved(pos)]);
    image(ctx, vec![bouton(true)]);
    image(ctx, vec![bouton(false)]).0
}

/// Un appareil avec son image prend la hauteur de sa tuile et décale son texte ; son
/// bouton agrandit la sous-ligne.
#[test]
fn appareil_avec_image_et_bouton() {
    let simple = PlusAppareil::default();
    assert_eq!(hauteur_appareil(true, &simple), VOLET_LIGNE + VOLET_SOUS_LIGNE);
    assert_eq!(texte_x(&simple), LIGNE_TEXTE_X);
    let image = PlusAppareil {
        image: Some(ImageAppareil {
            texture: egui::TextureId::Managed(1),
            cote: 38.0,
            fond: None,
        }),
        ..Default::default()
    };
    assert_eq!(hauteur_appareil(false, &image), VOLET_TUILE + 10.0);
    assert!(texte_x(&image) > 8.0 + VOLET_TUILE);
    let bouton = PlusAppareil {
        bouton: Some(("oublier".into(), "Oublier".into())),
        ..Default::default()
    };
    assert_eq!(hauteur_appareil(true, &bouton), VOLET_LIGNE + VOLET_BOUTON + 4.0);
}

/// Chaque brique a sa hauteur commune, les briques sont séparées du même écart.
#[test]
fn hauteurs_communes() {
    let ctx = egui::Context::default();
    let (_, h) = image(&ctx, vec![]);
    let briques = VOLET_SECTION
        + VOLET_LIGNE
        + VOLET_LIGNE
        + VOLET_SEGMENTS
        + VOLET_LIGNE
        + VOLET_SOUS_LIGNE
        // L'appareil éteint avec son bouton « Oublier » : sa sous-ligne est plus haute.
        + VOLET_LIGNE
        + VOLET_BOUTON
        + 4.0
        + VOLET_RACCOURCI
        + VOLET_LIGNE;
    // Sept écarts entre les huit briques, plus l'espace qu'egui laisse après le groupe.
    let ecarts = h - briques;
    assert!(
        (7.0 * VOLET_ECART - 0.5..=7.0 * VOLET_ECART + 8.0).contains(&ecarts),
        "{h} : {ecarts}"
    );
}

/// L'interrupteur et le choix segmenté changent le réglage ; le choix et l'action
/// rendent leur clé.
#[test]
fn gestes() {
    let ctx = egui::Context::default();
    image(&ctx, vec![]);
    let y_inter = VOLET_SECTION + VOLET_ECART + VOLET_LIGNE / 2.0;
    assert_eq!(
        clic(&ctx, pos2(100.0, y_inter)),
        Some(GesteBrique::Changer("auto".into(), Valeur::Booleen(true)))
    );
    let y_choix = y_inter + VOLET_LIGNE + VOLET_ECART;
    assert_eq!(
        clic(&ctx, pos2(100.0, y_choix)),
        Some(GesteBrique::Action("salon".into()))
    );
    let y_seg = y_choix + VOLET_LIGNE / 2.0 + VOLET_ECART + VOLET_SEGMENTS / 2.0;
    assert_eq!(
        clic(&ctx, pos2(250.0, y_seg)),
        Some(GesteBrique::Changer("mode".into(), Valeur::Texte("b".into())))
    );
    assert_eq!(clic(&ctx, pos2(80.0, y_seg)), None, "l'option déjà choisie");
}

/// R2 (C-98) : le niveau d'un appareil prend l'espace insécable avant « % », borné à 0 et 100.
#[test]
fn le_pourcentage_a_l_espace_insecable() {
    assert_eq!(pourcent(0.42), "42\u{a0}%");
    assert_eq!(pourcent(0.0), "0\u{a0}%");
    assert_eq!(pourcent(1.7), "100\u{a0}%");
    assert_eq!(pourcent(-0.2), "0\u{a0}%");
    assert!(!pourcent(0.5).contains(' '), "aucune espace simple");
}
