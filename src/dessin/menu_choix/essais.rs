//! Les essais du menu de choix : la ligne initiale, le nom pour le lecteur d'écran, le clavier et
//! la souris, la largeur, la lisibilité du glyphe.

use super::*;
use crate::pastilles::couleur_lettre;
use crate::theme::ChoixWindows;
use egui::pos2;
use ic_coeur::placement::plan::ECART_ANCRE;
use ic_coeur::theme::contraste;

// Les touches (`suivre`) et la ligne initiale sont essayées dans le cœur
// (`ic_coeur::gestes::choix`) ; ici, la reprise sur des lignes.
#[test]
fn ligne_initiale_est_la_cochee_sinon_la_premiere_libre() {
    let mut l = vec![
        LigneMenuChoix::new("a", "A"),
        LigneMenuChoix::new("b", "B"),
        LigneMenuChoix::new("c", "C"),
    ];
    assert_eq!(ligne_initiale(&l), Some(0));
    l[1].coche = true;
    assert_eq!(ligne_initiale(&l), Some(1));
    l[1].grise = true;
    assert_eq!(ligne_initiale(&l), Some(0), "la cochée est grisée");
    l[0].grise = true;
    assert_eq!(ligne_initiale(&l), Some(2));
    l[2].grise = true;
    assert_eq!(ligne_initiale(&l), None);
    assert_eq!(ligne_initiale(&[]), None);
}

#[test]
fn nom_pour_le_lecteur_d_ecran() {
    let mut l = LigneMenuChoix::new("fixe", "Fixe");
    assert_eq!(nom_accessible(&l, "coché"), "Fixe");
    l.sous_texte = Some("Ce PC".into());
    assert_eq!(nom_accessible(&l, "coché"), "Fixe, Ce PC");
    l.coche = true;
    assert_eq!(nom_accessible(&l, "coché"), "Fixe, Ce PC, coché");
    // La couleur n'entre pas dans le nom.
    l.couleur = Some(Rgb(1, 2, 3));
    assert_eq!(nom_accessible(&l, "coché"), "Fixe, Ce PC, coché");
}

fn lignes() -> Vec<LigneMenuChoix> {
    let mut a = LigneMenuChoix::new("fixe", "Fixe");
    a.lettre = Some('F');
    a.couleur = Some(crate::pastilles::couleurs_pastilles()[0]);
    a.coche = true;
    let mut b = LigneMenuChoix::new("portable", "Portable");
    b.sous_texte = Some("Hors ligne".into());
    b.grise = true;
    let mut c = LigneMenuChoix::new("tour", "Tour");
    c.lettre = Some('T');
    vec![a, b, c]
}

/// Une image du menu avec ces événements ; rend ce qu'il a rendu.
fn image(ctx: &egui::Context, menu: &mut MenuChoix, evts: Vec<egui::Event>) -> Option<Resultat> {
    let p = Palette::de(&ChoixWindows::default());
    let entree = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 300.0))),
        events: evts,
        time: Some(ctx.input(|i| i.time) + 0.1),
        ..Default::default()
    };
    let l = lignes();
    let mut rendu = None;
    let mut sortie = ctx.run_ui(entree, |ui| {
        let ancre = Rect::from_min_size(pos2(20.0, 20.0), vec2(120.0, 30.0));
        rendu = afficher(ui, &p, menu, Id::NULL.with("essai"), ancre, &l, "coché");
    });
    sortie.textures_delta.clear();
    rendu
}

fn touche(k: Key) -> Vec<egui::Event> {
    vec![egui::Event::Key {
        key: k,
        physical_key: Some(k),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }]
}

#[test]
fn au_clavier_les_fleches_sautent_la_ligne_grisee_et_entree_choisit() {
    let ctx = egui::Context::default();
    let mut m = MenuChoix::default();
    m.ouvrir(&lignes());
    assert_eq!(m.active(), Some(0), "la cochée");
    assert_eq!(image(&ctx, &mut m, vec![]), None);
    // La touche d'ouverture ne choisit pas : la première image ne lit pas le clavier.
    assert_eq!(image(&ctx, &mut m, touche(Key::ArrowDown)), None);
    assert_eq!(m.active(), Some(2), "la ligne 1 est grisée");
    assert_eq!(image(&ctx, &mut m, touche(Key::ArrowDown)), None);
    assert_eq!(m.active(), Some(0), "fait le tour");
    assert_eq!(image(&ctx, &mut m, touche(Key::End)), None);
    assert_eq!(image(&ctx, &mut m, touche(Key::Enter)), Some(Resultat::Choisi(2)));
    assert!(!m.est_ouvert());
}

#[test]
fn echap_ferme_le_menu() {
    let ctx = egui::Context::default();
    let mut m = MenuChoix::default();
    m.ouvrir(&lignes());
    image(&ctx, &mut m, vec![]);
    assert_eq!(image(&ctx, &mut m, touche(Key::Escape)), Some(Resultat::Ferme));
    assert!(!m.est_ouvert());
    // Fermé : il ne rend plus rien.
    assert_eq!(image(&ctx, &mut m, touche(Key::Enter)), None);
}

fn bouton(pos: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn un_clic_a_cote_ferme_et_un_clic_sur_la_case_ne_ferme_pas() {
    let ctx = egui::Context::default();
    let mut m = MenuChoix::default();
    m.ouvrir(&lignes());
    image(&ctx, &mut m, vec![]);
    // Sur la case qui l'ouvre : le menu reste (c'est à la case de le basculer).
    assert_eq!(image(&ctx, &mut m, vec![bouton(pos2(40.0, 30.0), true)]), None);
    assert!(m.est_ouvert());
    // À côté, loin de tout.
    assert_eq!(
        image(&ctx, &mut m, vec![bouton(pos2(380.0, 290.0), true)]),
        Some(Resultat::Ferme)
    );
    assert!(!m.est_ouvert());
}

#[test]
fn un_clic_sur_une_ligne_la_choisit_et_la_grisee_ne_se_choisit_pas() {
    let ctx = egui::Context::default();
    let mut m = MenuChoix::default();
    m.ouvrir(&lignes());
    image(&ctx, &mut m, vec![]);
    // Le menu est sous la case : x = 20, y = 50 + 4, marge 4, puis les lignes de 32.
    let haut = 20.0 + 30.0 + ECART_ANCRE + MENU_MARGE + 1.0;
    let sur = |rang_y: f32| pos2(80.0, haut + rang_y);
    // La ligne 1 (grisée, double : 48) : un clic ne la choisit pas.
    let y1 = MENU_LIGNE + MENU_ECART + 10.0;
    image(&ctx, &mut m, vec![egui::Event::PointerMoved(sur(y1))]);
    image(&ctx, &mut m, vec![bouton(sur(y1), true)]);
    assert_eq!(image(&ctx, &mut m, vec![bouton(sur(y1), false)]), None);
    assert!(m.est_ouvert());
    // La ligne 2 (« Tour ») : après la ligne 0 (32) et la ligne 1 (48).
    let y2 = MENU_LIGNE + MENU_ECART + LIGNE_DOUBLE + MENU_ECART + 10.0;
    image(&ctx, &mut m, vec![egui::Event::PointerMoved(sur(y2))]);
    image(&ctx, &mut m, vec![bouton(sur(y2), true)]);
    assert_eq!(
        image(&ctx, &mut m, vec![bouton(sur(y2), false)]),
        Some(Resultat::Choisi(2))
    );
}

#[test]
fn la_largeur_reste_entre_les_bornes() {
    let ctx = egui::Context::default();
    let mut sortie = ctx.run_ui(Default::default(), |ui| {
        let l = lignes();
        let w = largeur_menu(ui, &l);
        assert!((MENU_LARGEUR..=LARGEUR_MAX).contains(&w), "{w}");
        let mut long = LigneMenuChoix::new("x", "x".repeat(400));
        long.coche = true;
        assert_eq!(largeur_menu(ui, &[long]), LARGEUR_MAX);
    });
    sortie.textures_delta.clear();
}

/// Le glyphe a la couleur de la lettre : contraste d'au moins 3:1 avec le carré, pour
/// chacune des couleurs des pastilles, en clair comme en sombre (la lettre est même à 4,5:1).
#[test]
fn le_glyphe_est_lisible_sur_chaque_couleur() {
    for f in crate::pastilles::couleurs_pastilles() {
        assert!(contraste(f, couleur_lettre(f)) >= 3.0, "{f:?}");
    }
    for sombre in [false, true] {
        let p = Palette::de(&ChoixWindows {
            sombre,
            ..Default::default()
        });
        // Un carré neutre : le glyphe est le texte secondaire sur le fond des contrôles.
        assert!(
            contraste(p.texte_secondaire, p.controle) >= 3.0,
            "sombre : {sombre}"
        );
    }
}
