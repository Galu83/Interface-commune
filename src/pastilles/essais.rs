//! Les essais des pastilles et du choix illustré : hauteurs, gestes, badge, ton de la
//! sous-ligne.

use super::*;
use crate::briques::{self, Brique};
use crate::theme::ChoixWindows;

fn pa(cle: Option<&str>, lettre: char, nom: &str) -> Pastille {
    Pastille {
        cle: cle.map(Into::into),
        lettre,
        logo: None,
        couleur: couleurs_pastilles()[0],
        nom: nom.into(),
        mention: None,
        glyphe: None,
        absent: false,
        badge: None,
    }
}

fn case_ecran(l: char) -> Case {
    Case {
        lettre: Some(l),
        couleur: Some(couleurs_pastilles()[0]),
        ..Default::default()
    }
}

fn liste() -> Vec<Brique> {
    vec![
        Brique::Pastilles {
            titre: Some("Ordinateurs".into()),
            pastilles: vec![
                // Le badge ne change ni la place ni le clic (essais `hauteurs` et `gestes`).
                Pastille {
                    badge: Some(Badge::Attention),
                    ..pa(Some("fixe"), 'F', "Fixe")
                },
                pa(None, 'P', "Portable"),
                pa(Some("tour"), 'T', "Tour"),
            ],
        },
        Brique::ChoixIllustre {
            cle: "bureau".into(),
            texte: "Bureau".into(),
            sous_ligne: Some("Fixe à gauche".into()),
            illustration: vec![case_ecran('F'), case_ecran('P')],
            raccourci: Some("Ctrl+Alt+Maj+F1".into()),
            actif: true,
            etiquette_active: Some("Affiché".into()),
            ton_sous_ligne: Some(Ton::Attention),
            confirmer: None,
        },
    ]
}

/// Une image de la liste ; rend le geste et les hauteurs des deux briques.
fn image(ctx: &egui::Context, evts: Vec<egui::Event>) -> (Option<Geste>, [f32; 2]) {
    let p = Palette::de(&ChoixWindows::default());
    let entree = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(320.0, 600.0))),
        events: evts,
        time: Some(ctx.input(|i| i.time) + 0.1),
        ..Default::default()
    };
    let mut rendu = (None, [0.0; 2]);
    let mut sortie = ctx.run_ui(entree, |ui| {
        let l = liste();
        let h0 = ui.cursor().top();
        let mut g = briques::dessiner(ui, &p, &l[..1]);
        let h1 = ui.cursor().top();
        g = g.or(briques::dessiner(ui, &p, &l[1..]));
        rendu = (g, [h1 - h0, ui.cursor().top() - h1]);
    });
    sortie.textures_delta.clear();
    rendu
}

fn clic(ctx: &egui::Context, pos: egui::Pos2) -> Option<Geste> {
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

/// La lettre est blanche sur un fond foncé, noire sur un fond clair.
#[test]
fn lettre_selon_le_fond() {
    assert_eq!(couleur_lettre(Rgb(0x30, 0x20, 0x70)), BLANC);
    assert_eq!(couleur_lettre(Rgb(0xF0, 0xE0, 0x90)), NOIR);
    assert_eq!(couleur_lettre(NOIR), BLANC);
    assert_eq!(couleur_lettre(BLANC), NOIR);
}

/// 3 pastilles : 2 colonnes, donc 2 rangées ; le choix illustré a sa hauteur propre.
#[test]
fn hauteurs() {
    let ctx = egui::Context::default();
    let (_, h) = image(&ctx, vec![]);
    assert!(
        (h[0] - (VOLET_SECTION + 2.0 * VOLET_LIGNE + 2.0 * 2.0)).abs() <= 8.0,
        "{h:?}"
    );
    assert!((h[1] - ILLUSTRE_LIGNE).abs() <= 8.0, "{h:?}");
    assert_eq!(rangees(1), 1);
    assert_eq!(rangees(2), 1);
    assert_eq!(rangees(3), 2);
    assert_eq!(rangees(4), 2);
}

/// Une pastille avec clé rend sa clé ; sans clé, un clic ne fait rien ; le choix illustré
/// rend la sienne.
#[test]
fn gestes() {
    let ctx = egui::Context::default();
    image(&ctx, vec![]);
    let y = VOLET_SECTION + 2.0 + VOLET_LIGNE / 2.0;
    assert_eq!(clic(&ctx, pos2(40.0, y)), Some(Geste::Action("fixe".into())));
    assert_eq!(clic(&ctx, pos2(200.0, y)), None, "pastille sans clé");
    // Rangée 2, colonne 1 : « Tour ».
    assert_eq!(
        clic(&ctx, pos2(40.0, y + VOLET_LIGNE)),
        Some(Geste::Action("tour".into()))
    );
    let (_, h) = image(&ctx, vec![]);
    let y_choix = VOLET_SECTION + 2.0 + 2.0 * VOLET_LIGNE + 2.0 + 20.0;
    assert!(h[0] > 0.0);
    assert_eq!(
        clic(&ctx, pos2(200.0, y_choix)),
        Some(Geste::Action("bureau".into()))
    );
}

/// La largeur de l'illustration est fixe : 1 ou 4 cases, le texte est au même endroit.
#[test]
fn texte_au_meme_endroit() {
    assert!(texte_x() >= ILLUSTRE_LARGEUR);
    let ctx = egui::Context::default();
    let mut largeur = 0.0;
    let mut sortie = ctx.run_ui(Default::default(), |ui| {
        largeur = briques::largeur(ui, &liste());
    });
    sortie.textures_delta.clear();
    assert!(largeur >= texte_x() + LIGNE_MARGE_DROITE, "{largeur}");
}

/// Le triangle du badge est posé sur le coin en haut à droite du carré, reste dans la hauteur
/// de la pastille et ne mord pas sur le nom.
#[test]
fn badge_sur_le_coin_du_carre() {
    let carre = Rect::from_min_size(
        pos2(8.0, (VOLET_LIGNE - PASTILLE_HAUTEUR) / 2.0),
        vec2(PASTILLE_LARGEUR, PASTILLE_HAUTEUR),
    );
    let t = triangle_du_badge(carre);
    let boite = Rect::from_points(&t);
    assert!(boite.contains(carre.right_top() + vec2(-1.0, 1.0)), "{boite:?}");
    assert!(boite.top() >= 0.0 && boite.bottom() <= VOLET_LIGNE, "{boite:?}");
    assert!(boite.right() < carre.right() + PASTILLE_ESPACE, "{boite:?}");
    assert!((boite.width() - 12.0).abs() < 0.01);
}

/// Le badge se dessine (les formes changent) sans changer la hauteur de la rangée.
#[test]
fn badge_dessine_sans_changer_la_hauteur() {
    let p = Palette::de(&ChoixWindows::default());
    let rendu = |badge: Option<Badge>| {
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::polices::polices_ou_vides());
        let l = vec![Brique::Pastilles {
            titre: None,
            pastilles: vec![Pastille {
                badge,
                ..pa(Some("portable"), 'P', "Portable")
            }],
        }];
        let mut h = 0.0;
        let mut sortie = ctx.run_ui(Default::default(), |ui| {
            let h0 = ui.cursor().top();
            briques::dessiner(ui, &p, &l);
            h = ui.cursor().top() - h0;
        });
        sortie.textures_delta.clear();
        (sortie.shapes.len(), h)
    };
    let (sans, h_sans) = rendu(None);
    let (avec, h_avec) = rendu(Some(Badge::Attention));
    assert!(avec > sans, "{avec} formes contre {sans}");
    assert_eq!(h_avec, h_sans);
}

/// Le ton de la sous-ligne : rien ou `Normal`, le gris d'avant sans glyphe ; `Attention`, le
/// jaune foncé (clair) ou jaune (sombre) de Windows avec le triangle ; `Probleme`, le rouge et
/// sa croix ; `Bon` et `EnCours`, leur couleur seule.
#[test]
fn ton_de_la_sous_ligne() {
    for sombre in [false, true] {
        let p = Palette::de(&ChoixWindows {
            sombre,
            ..Default::default()
        });
        assert_eq!(style_sous_ligne(None, &p), (p.texte_secondaire, None));
        assert_eq!(
            style_sous_ligne(Some(Ton::Normal), &p),
            (p.texte_secondaire, None)
        );
        assert_eq!(
            style_sous_ligne(Some(Ton::Attention), &p),
            (p.orange, Some(icones::ATTENTION))
        );
        assert_eq!(
            style_sous_ligne(Some(Ton::Probleme), &p),
            (p.rouge, Some(icones::PROBLEME))
        );
        assert_eq!(style_sous_ligne(Some(Ton::Bon), &p), (p.vert, None));
        // Lisible sur le fond du volet, en clair comme en sombre.
        assert!(contraste(p.orange, p.fond_menu) >= 4.5, "sombre = {sombre}");
    }
    let ctx = egui::Context::default();
    let mut avec = 0.0;
    let mut sans = 0.0;
    let mut sortie = ctx.run_ui(Default::default(), |ui| {
        sans = largeur_choix_avec(
            ui,
            "Bureau",
            Some("Écran 2 : pas vu par le Portable"),
            false,
            None,
            None,
        );
        avec = largeur_choix_avec(
            ui,
            "Bureau",
            Some("Écran 2 : pas vu par le Portable"),
            true,
            None,
            None,
        );
    });
    sortie.textures_delta.clear();
    assert!(avec >= sans + GLYPHE_SOUS_LIGNE - 0.01, "{avec} {sans}");
}
