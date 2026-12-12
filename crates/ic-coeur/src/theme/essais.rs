//! Les essais du thème : contrastes, accent de Windows, courbe et durées de l'animation, pas
//! d'une image en retard, relecture du thème avec une horloge inventée (le temps écoulé est
//! donné, jamais lu), lettre des pastilles, couverture d'une forme. Données inventées : le
//! logiciel « Fictif » et ses couleurs.

use std::time::Duration;

use super::animation::{OUVERTURE_OPACITE_DE_DEPART, PAS_MAX};
use super::couleurs::{BLANC, NOIR};
use super::relecture::faut_relire;
use super::*;

/// Le texte est lisible sur tous les fonds, en clair comme en sombre, quel que soit
/// l'accent de Windows (règle : pas de petit texte gris pâle).
#[test]
fn contrastes_suffisants() {
    let accents = [
        None,
        Some(Rgb(0, 120, 215)),
        Some(Rgb(255, 185, 0)),
        Some(Rgb(16, 124, 16)),
        Some(Rgb(232, 17, 35)),
        Some(Rgb(0, 0, 0)),
        Some(Rgb(255, 255, 255)),
    ];
    for sombre in [false, true] {
        for a in accents {
            let p = Palette::de(&ChoixWindows {
                sombre,
                barre_sombre: sombre,
                accent: a,
                nuances: None,
            });
            for fond in [p.fond, p.fond_menu, p.carte, p.survol, p.controle] {
                assert!(contraste(p.texte, fond) >= 7.0, "{p:?}");
                assert!(contraste(p.texte_secondaire, fond) >= 4.5, "{p:?}");
                for etat in [p.vert, p.orange, p.rouge] {
                    assert!(contraste(etat, fond) >= 3.0, "état peu lisible : {p:?}");
                }
            }
            assert!(contraste(p.sur_accent, p.accent) >= 3.0, "{p:?}");
        }
    }
}

#[test]
fn la_palette_de_windows_est_suivie() {
    let n = [
        Rgb(1, 1, 1),
        Rgb(2, 2, 2),
        Rgb(3, 3, 3),
        Rgb(4, 4, 4),
        Rgb(5, 5, 5),
        Rgb(6, 6, 6),
        Rgb(7, 7, 7),
    ];
    let c = |sombre| ChoixWindows {
        sombre,
        barre_sombre: true,
        accent: None,
        nuances: Some(n),
    };
    assert_eq!(Palette::de(&c(true)).accent, Rgb(2, 2, 2));
    assert_eq!(Palette::de(&c(false)).accent, Rgb(5, 5, 5));
}

/// Sans accent donné par Windows, le bleu de Windows 11 ; avec un accent sans ses nuances,
/// l'accent éclairci en sombre et foncé en clair.
#[test]
fn accent_par_defaut_et_accent_seul() {
    let sans = |sombre| ChoixWindows {
        sombre,
        ..ChoixWindows::default()
    };
    assert_eq!(Palette::de(&sans(false)).accent, Rgb::hex(0x005FB8));
    assert_eq!(Palette::de(&sans(true)).accent, Rgb::hex(0x60CDFF));
    let accent = Rgb::hex(0x7B57C9);
    let seul = |sombre| ChoixWindows {
        sombre,
        accent: Some(accent),
        ..ChoixWindows::default()
    };
    assert_eq!(Palette::de(&seul(true)).accent, accent.vers(BLANC, 0.35));
    assert_eq!(Palette::de(&seul(false)).accent, accent.vers(NOIR, 0.15));
}

/// La courbe de Windows : part de 0, arrive à 1, toujours croissante, et déjà bien
/// avancée à mi-temps (rapide au départ, ralentie à l'arrivée).
#[test]
fn courbe_rapide_puis_ralentie() {
    assert!(ralenti_a_l_arrivee(0.0).abs() < 1e-6);
    assert!((ralenti_a_l_arrivee(1.0) - 1.0).abs() < 1e-6);
    assert!(ralenti_a_l_arrivee(0.5) > 0.8, "{}", ralenti_a_l_arrivee(0.5));
    let mut avant = 0.0;
    for i in 1..=100 {
        let y = ralenti_a_l_arrivee(i as f32 / 100.0);
        assert!(y >= avant, "la courbe recule à {i} %");
        avant = y;
    }
    // Hors de 0 à 1 : bornée.
    assert!((ralenti_a_l_arrivee(2.0) - 1.0).abs() < 1e-6);
    assert!(ralenti_a_l_arrivee(-1.0).abs() < 1e-6);
}

/// Les durées de Windows 11 : ouvrir et fermer en 83 ms, la plus courte des durées des
/// contrôles de Windows (une ouverture plus longue se ressent comme une attente).
#[test]
fn durees_de_windows() {
    assert_eq!(OUVERTURE_FONDU_MS, 83);
    assert_eq!(FERMETURE_FONDU_MS, 83);
}

/// Sans synchronisation verticale, les fondus se cadencent eux-mêmes : environ 60 images par
/// seconde, sans tourner à vide (pas moins de 10 ms entre deux images) ni saccader (pas plus de
/// 20 ms), et plusieurs images dans chaque fondu.
#[test]
fn la_cadence_des_fondus_se_tient_seule() {
    assert!(IMAGE_DE_FONDU >= Duration::from_millis(10));
    assert!(IMAGE_DE_FONDU <= Duration::from_millis(20));
    let fondu = Duration::from_millis(u64::from(OUVERTURE_FONDU_MS.min(FERMETURE_FONDU_MS)));
    assert!(fondu >= IMAGE_DE_FONDU * 3, "{fondu:?}");
}

/// L'ouverture est vive : la première image montrée est déjà visible (jamais
/// transparente), lisible (80 % d'opacité) au plus tard à la deuxième image d'un écran à
/// 60 Hz, opaque et finie en 83 ms, toujours croissante.
#[test]
fn ouverture_vive() {
    let debut = ouverture(0, true);
    assert_eq!(debut.opacite, OUVERTURE_OPACITE_DE_DEPART);
    assert!(debut.opacite >= 128, "{}", debut.opacite);
    assert!(!debut.finie);
    assert!(
        ouverture(17, true).opacite >= 204,
        "{}",
        ouverture(17, true).opacite
    );
    let mut avant = 0;
    for ms in 0..=OUVERTURE_FONDU_MS {
        let i = ouverture(ms, true);
        assert!(i.opacite >= avant, "{ms} ms");
        avant = i.opacite;
    }
    let fin = ouverture(OUVERTURE_FONDU_MS, true);
    assert_eq!(fin.opacite, 255);
    assert!(fin.finie);
    // Fermeture : un fondu court.
    assert_eq!(fermeture(0, true).opacite, 255);
    assert!(!fermeture(40, true).finie);
    assert!(fermeture(FERMETURE_FONDU_MS, true).finie);
}

/// « Effets d'animation » coupé dans Windows : aucune animation.
#[test]
fn sans_effets_aucune_animation() {
    let i = ouverture(0, false);
    assert_eq!(i.opacite, 255);
    assert!(i.finie);
    assert!(fermeture(0, false).finie);
}

/// Après un retard de l'écran (une image échangée 300 ms trop tard), l'animation ne saute
/// pas à la fin : elle n'avance que d'un pas, et se joue ensuite en entier.
#[test]
fn un_retard_ne_fait_pas_sauter_l_animation() {
    let retard = avancer(Duration::ZERO, Duration::from_millis(300));
    assert_eq!(retard, PAS_MAX);
    let ms = u32::try_from(retard.as_millis()).unwrap_or(u32::MAX);
    assert!(!ouverture(ms, true).finie);
    // Des images régulières à 60 Hz : finie en 5 ou 6 images, comme prévu.
    // Bornée : une ouverture qui ne finirait jamais fait échouer l'essai, sans le bloquer.
    let mut anime = Duration::ZERO;
    let mut images = 0;
    while !ouverture(u32::try_from(anime.as_millis()).unwrap_or(u32::MAX), true).finie {
        assert!(images < 60, "l'ouverture ne finit pas");
        anime = avancer(anime, Duration::from_micros(16_667));
        images += 1;
    }
    assert!((5..=6).contains(&images), "{images}");
}

/// Le choix de Windows inventé pour les essais de relecture : sombre ou clair, avec un accent.
fn windows(sombre: bool, accent: u32) -> ChoixWindows {
    ChoixWindows {
        sombre,
        barre_sombre: sombre,
        accent: Some(Rgb::hex(accent)),
        nuances: None,
    }
}

/// C-90 : Windows est relu toutes les 2 s, jamais avant ; l'horloge est inventée (le temps
/// écoulé est donné à la fonction).
#[test]
fn relecture_toutes_les_deux_secondes() {
    assert_eq!(RELECTURE, Duration::from_secs(2));
    assert!(!faut_relire(Duration::ZERO));
    assert!(!faut_relire(Duration::from_millis(1_999)));
    assert!(faut_relire(Duration::from_secs(2)));
    assert!(faut_relire(Duration::from_secs(60)));
}

/// C-90 : le logiciel « Fictif » suit un Windows clair ; Windows passe en sombre : la palette
/// change ; relu une seconde fois sans changement : rien ne change.
#[test]
fn le_theme_de_windows_est_suivi() {
    let clair = windows(false, 0x3865F3);
    let sombre = windows(true, 0x3865F3);
    assert_eq!(relu(&clair, clair.clone(), None), None);
    let Some((choix, palette)) = relu(&clair, sombre.clone(), None) else {
        panic!("Windows passé en sombre : la palette doit changer");
    };
    assert_eq!(choix, sombre);
    assert_eq!(palette, Palette::de(&sombre));
    assert!(palette.sombre);
    assert_eq!(relu(&choix, sombre.clone(), None), None);
    // L'accent seul change : la palette suit aussi.
    let autre = windows(true, 0xC0416B);
    let Some((_, palette)) = relu(&sombre, autre.clone(), None) else {
        panic!("l'accent a changé : la palette doit suivre");
    };
    assert_eq!(palette.accent, Palette::de(&autre).accent);
}

/// C-127 : ces quatre messages de Windows annoncent un changement du thème, et eux seuls.
#[test]
fn messages_du_theme() {
    let trouves: Vec<u32> = (0..=0xFFFF).filter(|m| est_un_message_du_theme(*m)).collect();
    assert_eq!(trouves, [0x0015, 0x001A, 0x031A, 0x0320]);
}

/// C-127 : quand une fenêtre écoute Windows, le thème n'est relu que sur un changement, si
/// longtemps qu'on attende, et aucune image n'est demandée ; sinon (C-90), relu toutes les
/// 2 s, une image demandée pour cela.
#[test]
fn relu_sur_message_ou_toutes_les_deux_secondes() {
    let suite = |relire, revenir| SuiteDUneImage { relire, revenir };
    for depuis in [Duration::ZERO, RELECTURE, Duration::from_secs(3_600)] {
        assert_eq!(suite_d_une_image(true, false, depuis), suite(false, false));
        assert_eq!(suite_d_une_image(true, true, depuis), suite(true, false));
    }
    let tot = RELECTURE - Duration::from_millis(1);
    for change in [false, true] {
        assert_eq!(suite_d_une_image(false, change, tot), suite(false, true));
        assert_eq!(suite_d_une_image(false, change, RELECTURE), suite(true, true));
    }
}

/// C-90 : un thème imposé (captures, essais) l'emporte sur Windows ; l'accent reste celui de
/// Windows.
#[test]
fn un_theme_impose_l_emporte() {
    let clair = windows(false, 0x7B57C9);
    let impose_sombre = impose(clair.clone(), Some(true));
    assert!(impose_sombre.sombre);
    assert_eq!(impose_sombre.accent, clair.accent);
    assert_eq!(impose(clair.clone(), None), clair);
    // Imposé sombre, les applications de Windows passent de sombre à clair (la barre des
    // tâches reste sombre) : rien ne change.
    let actuel = impose(windows(true, 0x7B57C9), Some(true));
    let applis_claires = ChoixWindows {
        sombre: false,
        ..windows(true, 0x7B57C9)
    };
    assert_eq!(relu(&actuel, applis_claires, Some(true)), None);
    // La barre des tâches change, elle : le choix suivi change (l'icône près de l'horloge).
    assert!(relu(&actuel, windows(false, 0x7B57C9), Some(true)).is_some());
    // Imposé clair, mais l'accent change : la palette suit l'accent, reste claire.
    let actuel = impose(windows(false, 0x7B57C9), Some(false));
    let Some((choix, palette)) = relu(&actuel, windows(true, 0x857A2A), Some(false)) else {
        panic!("l'accent a changé : la palette doit suivre");
    };
    assert!(!choix.sombre);
    assert!(!palette.sombre);
}

/// La lettre est blanche sur un fond foncé, noire sur un fond clair.
#[test]
fn lettre_selon_le_fond() {
    assert_eq!(couleur_lettre(Rgb(0x30, 0x20, 0x70)), BLANC);
    assert_eq!(couleur_lettre(Rgb(0xF0, 0xE0, 0x90)), NOIR);
    assert_eq!(couleur_lettre(NOIR), BLANC);
    assert_eq!(couleur_lettre(BLANC), NOIR);
}

/// La couverture d'une forme : un pixel entièrement dedans vaut 255, entièrement dehors 0,
/// à moitié dedans 127 (8 points sur 16).
#[test]
fn couverture_d_une_forme() {
    let gauche = |x: f32, _y: f32| x < 1.0;
    assert_eq!(couverture(0, 0, 1.0, gauche), 255);
    assert_eq!(couverture(1, 0, 1.0, gauche), 0);
    assert_eq!(couverture(0, 0, 2.0, |x: f32, _y: f32| x < 0.25), 127);
}

/// La couverture compte aussi la hauteur : une forme coupée en haut ou en bas se dessine comme
/// une forme coupée à gauche ou à droite.
#[test]
fn couverture_selon_la_hauteur() {
    let haut = |_x: f32, y: f32| y < 1.0;
    assert_eq!(couverture(0, 0, 1.0, haut), 255);
    assert_eq!(couverture(0, 1, 1.0, haut), 0);
    assert_eq!(couverture(0, 0, 2.0, |_x: f32, y: f32| y < 0.25), 127);
    // Deux pixels par unité : le pixel du bas couvre la seconde moitié de l'unité.
    assert_eq!(couverture(0, 1, 2.0, |_x: f32, y: f32| y >= 0.5), 255);
    assert_eq!(couverture(0, 1, 2.0, |_x: f32, y: f32| y < 0.75), 127);
}

/// L'illustration d'un choix illustré a la place de ses quatre cases d'écran et des trois
/// écarts entre elles, ni plus ni moins : 4 × 24 + 3 × 3 points.
#[test]
fn largeur_de_l_illustration() {
    assert_eq!(mesures::ILLUSTRE_LARGEUR, 105.0);
}

/// La place d'un petit glyphe dans une ligne (la prise devant « En charge », par exemple) : le
/// glyphe à la taille du texte secondaire, puis le petit écart avant le texte, ni plus ni moins :
/// 12 + 4 points.
#[test]
fn place_d_un_petit_glyphe() {
    assert_eq!(mesures::PLACE_PETIT_GLYPHE, 16.0);
    assert_eq!(mesures::PLACE_PETIT_GLYPHE - TAILLE_PETIT, mesures::ECART_PETIT);
}

/// La luminance de WCAG : 0 pour le noir, 1 pour le blanc ; une couleur très sombre est sur
/// la partie droite de la courbe (valeur / 12,92), un gris moyen sur la courbe en puissance
/// 2,4 (valeurs de référence de WCAG).
#[test]
fn luminance_de_wcag() {
    let proche = |a: f32, b: f32| (a - b).abs() < 1e-5;
    assert!(proche(NOIR.luminance(), 0.0));
    assert!(proche(BLANC.luminance(), 1.0));
    let sombre = Rgb(10, 10, 10).luminance();
    assert!(proche(sombre, 10.0 / 255.0 / 12.92), "{sombre}");
    let gris = Rgb(128, 128, 128).luminance();
    assert!(proche(gris, 0.215_861), "{gris}");
    // Le contraste du blanc sur ce gris : 3,95 (WCAG).
    assert!((contraste(BLANC, Rgb(128, 128, 128)) - 3.95).abs() < 0.01);
}

/// Le mélange de deux couleurs : à un quart du chemin, un quart de l'écart sur chaque
/// composante, dans les deux sens ; borné entre les deux couleurs.
#[test]
fn melange_de_deux_couleurs() {
    let a = Rgb(0, 100, 200);
    let b = Rgb(200, 100, 0);
    assert_eq!(a.vers(b, 0.25), Rgb(50, 100, 150));
    assert_eq!(b.vers(a, 0.25), Rgb(150, 100, 50));
    assert_eq!(a.vers(b, 0.0), a);
    assert_eq!(a.vers(b, 1.0), b);
    assert_eq!(a.vers(b, 3.0), b, "au-delà de 1 : l'autre couleur");
    assert_eq!(a.vers(b, -1.0), a, "en deçà de 0 : cette couleur");
}

/// L'ouverture suit la courbe de Windows de l'opacité de départ (128) à l'opacité entière
/// (255), image par image : ni d'un coup, ni au-delà.
#[test]
fn l_ouverture_suit_la_courbe_de_windows() {
    let depart = f32::from(OUVERTURE_OPACITE_DE_DEPART);
    for ms in 0..OUVERTURE_FONDU_MS {
        let part = ralenti_a_l_arrivee(ms as f32 / OUVERTURE_FONDU_MS as f32);
        let attendue = depart + (255.0 - depart) * part;
        let vue = f32::from(ouverture(ms, true).opacite);
        assert!(
            (vue - attendue).abs() <= 0.5,
            "{ms} ms : {vue} au lieu de {attendue}"
        );
    }
    // À 1 ms, l'ouverture vient à peine de commencer.
    assert!(ouverture(1, true).opacite < 150, "{}", ouverture(1, true).opacite);
}

/// La fermeture est un fondu régulier : l'opacité baisse d'autant à chaque milliseconde, de
/// 255 à 0 en 83 ms ; à mi-chemin, environ la moitié.
#[test]
fn la_fermeture_est_un_fondu_regulier() {
    for ms in 0..FERMETURE_FONDU_MS {
        let attendue = 255.0 * (FERMETURE_FONDU_MS - ms) as f32 / FERMETURE_FONDU_MS as f32;
        let vue = f32::from(fermeture(ms, true).opacite);
        assert!(
            (vue - attendue).abs() <= 0.5,
            "{ms} ms : {vue} au lieu de {attendue}"
        );
        assert!(!fermeture(ms, true).finie);
    }
    assert_eq!(fermeture(1, true).opacite, 252);
    assert_eq!(fermeture(40, true).opacite, 132);
    assert_eq!(fermeture(82, true).opacite, 3);
}
