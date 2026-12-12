//! Le volet et le petit menu mis en page par egui seul, sans aucune fenêtre (rien ne s'ouvre
//! chez le propriétaire pendant les essais), avec un logiciel inventé, et les captures pour la
//! documentation. Les Paramètres sont dans `tests/sans_fenetre_parametres.rs` ; ce qu'ils
//! partagent, dans `tests/sans_fenetre/commun.rs`. La hauteur du volet (briques qui défilent,
//! pied fixe) est dans `sans_fenetre/hauteur_bornee.rs`.

#![allow(
    clippy::expect_used,
    reason = "un verrou empoisonné doit faire échouer l'essai"
)]

// Le logiciel inventé et les images sans fenêtre, partagés avec `sans_fenetre_parametres.rs`.
#[allow(dead_code, reason = "chaque fichier d'essais n'en prend qu'une partie")]
#[path = "sans_fenetre/commun.rs"]
mod commun;
#[path = "sans_fenetre/hauteur_bornee.rs"]
mod hauteur_bornee;

use commun::*;

use interface_commune::polices;
use interface_commune::surface::{self, LARGEUR, LARGEUR_MAX, LARGEUR_MENU};
use interface_commune::theme::Surface;

/// Le volet et le petit menu tiennent dans leur largeur à 100, 125, 150 et 200 %, et le petit
/// menu dessine ses lignes dans l'ordre des règles.
#[test]
fn volet_et_petit_menu_sans_fenetre() {
    let demo = Demo::new();
    for ppp in [1.0, 1.25, 1.5, 2.0] {
        let mut taille = egui::Vec2::ZERO;
        let textes = image(egui::vec2(800.0, 1200.0), ppp, |ui, p| {
            taille = surface::dessiner(ui, p, Surface::Volet, &demo).1;
        });
        assert!((LARGEUR..=LARGEUR_MAX).contains(&taille.x), "{ppp} : {taille:?}");
        if polices::polices().is_ok() {
            for (t, r) in &textes {
                assert!(
                    r.max.x <= taille.x + 0.5,
                    "{ppp} : « {t} » dépasse ({r:?}, {taille:?})"
                );
            }
            // La version est petite, à droite du gros titre, sur la même ligne ; elle n'est pas
            // répétée ailleurs.
            let (_, nom) = textes
                .iter()
                .find(|(t, _)| t == "Bureau du salon")
                .expect("le titre");
            let (_, version) = textes.iter().find(|(t, _)| t == "1.2.3").expect("la version");
            assert!(
                version.min.x > nom.max.x,
                "{ppp} : à droite du titre ({version:?} {nom:?})"
            );
            assert!(version.height() < nom.height(), "{ppp} : plus petite");
            assert!(
                version.center().y > nom.center().y && version.max.y <= nom.max.y + 1.0,
                "{ppp} : posée sur la ligne de base ({version:?} {nom:?})"
            );
            assert!(!textes.iter().any(|(t, _)| t.contains("Démo 1.2.3")), "{ppp}");
            // La roue des Paramètres est en haut à droite, sur la ligne du titre, au centre de
            // sa hauteur ; rien en dessous des réglages (plus de ligne du bas).
            let roue = textes
                .iter()
                .find(|(t, _)| t == interface_commune::icones::REGLAGES.to_string().as_str())
                .map(|(_, r)| *r)
                .expect("la roue");
            assert!(
                roue.center().x > taille.x - 36.0,
                "{ppp} : à droite ({roue:?} {taille:?})"
            );
            assert!(
                (roue.center().y - nom.center().y).abs() < 6.0,
                "{ppp} : sur la ligne du titre ({roue:?} {nom:?})"
            );
            let dernier = textes.iter().map(|(_, r)| r.max.y).fold(0.0, f32::max);
            assert!(
                roue.max.y < dernier - 100.0,
                "{ppp} : pas en bas ({roue:?} {dernier})"
            );
        }
        let mut taille = egui::Vec2::ZERO;
        let textes = image(egui::vec2(800.0, 1200.0), ppp, |ui, p| {
            taille = surface::dessiner(ui, p, Surface::Menu, &demo).1;
        });
        assert!(
            (LARGEUR_MENU..=LARGEUR_MAX).contains(&taille.x),
            "{ppp} : {taille:?}"
        );
        if polices::polices().is_ok() {
            let ordre: Vec<&str> = textes
                .iter()
                .map(|(t, _)| t.as_str())
                .filter(|t| t.chars().any(|c| c.is_alphabetic()))
                .collect();
            assert_eq!(
                ordre,
                [
                    "Relire les écrans",
                    "Paramètres",
                    "Rechercher une mise à jour",
                    "Ouvrir le journal",
                    "Quitter"
                ]
            );
        }
    }
}

/// Le petit menu a les mesures de Windows 11 ([`interface_commune::mesures`]) : lignes de 32
/// points séparées de 2, pour tous les logiciels.
#[test]
fn petit_menu_aux_mesures_communes() {
    use interface_commune::mesures::{MENU_ECART, MENU_LIGNE};
    if polices::polices().is_err() {
        return;
    }
    let demo = Demo::new();
    let textes = image(egui::vec2(800.0, 1200.0), 1.0, |ui, p| {
        surface::dessiner(ui, p, Surface::Menu, &demo);
    });
    let y = |t: &str| {
        textes
            .iter()
            .find(|(x, _)| x == t)
            .map(|(_, r)| r.center().y)
            .expect(t)
    };
    let pas = y("Rechercher une mise à jour") - y("Paramètres");
    assert!((pas - MENU_LIGNE - MENU_ECART).abs() < 0.6, "pas : {pas}");
}

/// Les captures pour la documentation : le volet, le petit menu et chaque page des Paramètres,
/// en clair et en sombre, en PNG, sans aucune fenêtre. Le dossier peut être choisi par
/// `CAPTURES_VERS` (pour les regarder à la main) ; sinon un dossier temporaire.
#[test]
fn captures_pour_la_documentation() {
    use interface_commune::capture::{self, Options};
    if polices::polices().is_err() {
        // Sans les polices de Windows, une capture serait sans texte : elle le refuse.
        assert!(capture::volet(&Demo::new(), Options::default()).is_err());
        return;
    }
    let demo = Demo::new();
    let clair = capture::volet(&demo, Options::default()).expect("volet");
    let sombre = capture::volet(
        &demo,
        Options {
            sombre: true,
            ..Options::default()
        },
    )
    .expect("volet sombre");
    assert_eq!((clair.largeur, clair.hauteur), (sombre.largeur, sombre.hauteur));
    assert!(
        (LARGEUR as u32..=LARGEUR_MAX as u32).contains(&clair.largeur),
        "{}",
        clair.largeur
    );
    assert_ne!(clair.rvba, sombre.rvba, "le thème change l'image");
    // Le texte est dessiné : plus d'une couleur dans l'image.
    let couleurs: std::collections::HashSet<[u8; 4]> =
        clair.rvba.as_chunks::<4>().0.iter().copied().collect();
    assert!(couleurs.len() > 8, "{} couleurs", couleurs.len());
    // L'échelle 2 donne deux fois plus de pixels.
    let net = capture::volet(
        &demo,
        Options {
            echelle: 2.0,
            ..Options::default()
        },
    )
    .expect("volet net");
    assert_eq!(net.largeur, clair.largeur * 2);

    let dossier = std::env::var_os("CAPTURES_VERS")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("CARGO_MANIFEST_DIR")
                .map_or_else(|| std::path::PathBuf::from("."), std::path::PathBuf::from)
                .join(".local")
                .join("essais")
                .join(format!("captures-{}", std::process::id()))
        });
    let faites = capture::toutes(&demo, &dossier, 1.0).expect("captures");
    // Volet + petit menu + Accueil, 2 pages propres, Général, Mise à jour, À propos : 8 × 2 thèmes.
    assert_eq!(faites.len(), 2 * (2 + 6), "{faites:?}");
    for f in &faites {
        let octets = std::fs::read(f).expect("fichier");
        assert_eq!(&octets[..8], b"\x89PNG\r\n\x1a\n", "{f:?}");
    }
    assert!(
        faites
            .iter()
            .any(|f| f.ends_with("parametres-mise-a-jour-sombre.png"))
    );
    if std::env::var_os("CAPTURES_VERS").is_none() {
        drop(std::fs::remove_dir_all(&dossier));
    }
}

/// Les raccourcis des briques s'affichent en toutes lettres, comme Windows en français :
/// jamais de symbole (⇧, ⌃, ⌘, →), quelle que soit l'écriture donnée par le logiciel.
#[test]
fn raccourcis_en_toutes_lettres() {
    use interface_commune::briques::{self, Brique};
    let liste = vec![
        Brique::Choix {
            cle: "a".into(),
            glyphe: None,
            texte: "Premier".into(),
            coche: false,
            raccourci: Some("ctrl+shift+k".into()),
        },
        Brique::Choix {
            cle: "b".into(),
            glyphe: None,
            texte: "Deuxième".into(),
            coche: false,
            raccourci: Some("⌃⇧→".into()),
        },
        Brique::Raccourcis(vec![
            ("Écran suivant".into(), "Win+Escape".into()),
            ("Écran précédent".into(), "Ctrl+Alt+←".into()),
        ]),
    ];
    let textes = image(egui::vec2(400.0, 400.0), 1.0, |ui, p| {
        briques::dessiner(ui, p, &liste);
    });
    if polices::polices().is_err() {
        return;
    }
    let vus: Vec<&str> = textes.iter().map(|(t, _)| t.as_str()).collect();
    for attendu in [
        "Ctrl+Maj+K",
        "Ctrl+Maj+Flèche droite",
        "Win+Échap",
        "Ctrl+Alt+Flèche gauche",
    ] {
        assert!(vus.contains(&attendu), "« {attendu} » absent de {vus:?}");
    }
    for t in vus {
        assert!(
            !t.contains(['⇧', '⌃', '⌥', '⌘', '→', '←']),
            "symbole dans « {t} »"
        );
    }
}

/// Un nom de logiciel long, avec sa version, ne passe jamais sous la roue des Paramètres : le
/// titre se coupe par « … », la version reste entière, et la roue garde sa place à droite.
#[test]
fn titre_long_ne_chevauche_pas_la_roue() {
    if polices::polices().is_err() {
        return;
    }
    let mut demo = Demo::new();
    demo.identite.version = "12.34.56".into();
    let long = "Un nom de logiciel vraiment beaucoup trop long pour tenir sur une seule ligne du volet";
    *demo.titre.lock().expect("verrou") = Some(long.into());
    let roue_texte = interface_commune::icones::REGLAGES.to_string();
    for ppp in [1.0, 1.25, 1.5, 2.0] {
        let mut taille = egui::Vec2::ZERO;
        let textes = image(egui::vec2(800.0, 1200.0), ppp, |ui, p| {
            taille = surface::dessiner(ui, p, Surface::Volet, &demo).1;
        });
        let roue = textes
            .iter()
            .find(|(t, _)| *t == roue_texte)
            .map(|(_, r)| *r)
            .expect("la roue");
        let titre = textes
            .iter()
            .find(|(t, _)| t.starts_with("Un nom de logiciel"))
            .map(|(t, r)| (t.clone(), *r))
            .expect("le titre");
        let (_, version) = textes.iter().find(|(t, _)| t == "12.34.56").expect("la version");
        // Le bouton fait 36 de large, centré sur l'icône : son bord gauche.
        let bord = roue.center().x - 18.0;
        assert!(
            titre.1.max.x <= bord - 8.0 + 0.5,
            "{ppp} : titre sous la roue ({:?} {roue:?})",
            titre.1
        );
        assert!(
            version.max.x <= bord - 8.0 + 0.5,
            "{ppp} : version sous la roue ({version:?} {roue:?})"
        );
        assert!(
            version.min.x >= titre.1.max.x,
            "{ppp} : version à droite du titre"
        );
        assert!(
            roue.center().x > taille.x - 36.0,
            "{ppp} : la roue reste à droite"
        );
        assert!((LARGEUR..=LARGEUR_MAX).contains(&taille.x), "{ppp} : {taille:?}");
    }
}

/// Les choix illustrés : l'illustration a une largeur fixe, donc le texte et la sous-ligne
/// commencent au même endroit pour 1 ou 4 cases ; l'actif montre la coche et son étiquette ;
/// les pastilles montrent le nom et la mention.
#[test]
fn choix_illustres_alignes() {
    use interface_commune::briques::{self, Brique, Case, Pastille};
    if polices::polices().is_err() {
        return;
    }
    let c = |l| Case {
        lettre: Some(l),
        logo: None,
        couleur: Some(interface_commune::apparence::couleurs_pastilles()[0]),
        ..Default::default()
    };
    let choix = |cle: &str, texte: &str, n: usize, actif: bool| Brique::ChoixIllustre {
        cle: cle.into(),
        texte: texte.into(),
        sous_ligne: Some(format!("sous {texte}")),
        illustration: (0..n).map(|_| c('A')).collect(),
        raccourci: Some("ctrl+alt+shift+1".into()),
        actif,
        etiquette_active: Some("Affiché".into()),
        ton_sous_ligne: None,
        confirmer: None,
    };
    let liste = vec![
        Brique::Pastilles {
            titre: Some("Ordinateurs".into()),
            pastilles: vec![Pastille {
                cle: None,
                lettre: 'F',
                logo: None,
                couleur: interface_commune::apparence::couleurs_pastilles()[1],
                nom: "Fixe".into(),
                mention: Some("ce PC".into()),
                badge: None,
                glyphe: None,
                absent: false,
            }],
        },
        choix("un", "Un", 1, true),
        choix("quatre", "Quatre", 4, false),
    ];
    let textes = image(egui::vec2(400.0, 400.0), 1.0, |ui, p| {
        briques::dessiner(ui, p, &liste);
    });
    let x = |t: &str| {
        textes
            .iter()
            .find(|(s, _)| s == t)
            .unwrap_or_else(|| panic!("« {t} » absent de {textes:?}"))
            .1
            .min
            .x
    };
    assert!((x("Un") - x("Quatre")).abs() < 0.5, "texte décalé");
    assert!(
        (x("sous Un") - x("sous Quatre")).abs() < 0.5,
        "sous-ligne décalée"
    );
    assert!((x("Un") - x("sous Un")).abs() < 0.5);
    for attendu in ["Affiché", "Ctrl+Alt+Maj+1", "Fixe", "· ce PC", "Ordinateurs"] {
        x(attendu);
    }
}
