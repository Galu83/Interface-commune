//! Essais des pages des Paramètres : l'ordre de la navigation, la ligne de commande, la
//! recherche, les lignes montrées, la largeur de la colonne (C-80) et la page gardée quand la
//! navigation est refaite.

use super::recherche::simplifier;
use super::*;
use crate::contrat::Page;
use crate::textes::{ANGLAIS, FRANCAIS};

fn propres() -> Vec<Page> {
    vec![
        Page::new("ecrans", "Écrans", '\u{E7F4}').avec_mots(&["Luminosité"]),
        // Une clé réservée : ignorée.
        Page::new("general", "Mon général", '\u{E713}'),
        Page::new("dispositions", "Dispositions", '\u{E8A9}'),
    ]
}

/// L'Accueil en premier, les pages propres, puis toujours Général, Mise à jour, À propos,
/// avec ces noms et ces icônes (E713, E895, E946).
#[test]
fn ordre_des_pages() {
    let n = navigation(&FRANCAIS, true, &propres());
    let cles: Vec<&str> = n.iter().map(|p| p.cle.as_str()).collect();
    assert_eq!(
        cles,
        [
            "accueil",
            "ecrans",
            "dispositions",
            "general",
            "mise_a_jour",
            "a_propos"
        ]
    );
    let fin: Vec<(&str, char)> = n[3..].iter().map(|p| (p.titre.as_str(), p.icone)).collect();
    assert_eq!(
        fin,
        [
            ("Général", '\u{E713}'),
            ("Mise à jour", '\u{E895}'),
            ("À propos", '\u{E946}')
        ]
    );
    assert_eq!(navigation(&FRANCAIS, false, &[]).len(), 3);
}

#[test]
fn ligne_de_commande() {
    assert_eq!(page_demandee(&["prog"]), None);
    assert_eq!(page_demandee(&["prog", "--parametres"]), Some(None));
    assert_eq!(
        page_demandee(&["prog", "--parametres", "Mise-a-jour"]),
        Some(Some("mise_a_jour".into()))
    );
    assert_eq!(
        page_demandee(&["--parametres=ecrans"]),
        Some(Some("ecrans".into()))
    );
    assert_eq!(page_demandee(&["--parametres", "--autre"]), Some(None));
    assert_eq!(page_demandee(&["--parametres", "../../x"]), Some(None));
    let long = "a".repeat(41);
    assert_eq!(page_demandee(&["--parametres", long.as_str()]), Some(None));
    let n = navigation(&FRANCAIS, false, &propres());
    assert_eq!(rang_de_page(&n, Some("a_propos")), 4);
    assert_eq!(rang_de_page(&n, Some("inconnue")), 0);
    assert_eq!(rang_de_page(&n, None), 0);
    assert_eq!(rang_de_cle(&n, "dispositions"), Some(1));
    assert_eq!(rang_de_cle(&n, "inconnue"), None);
}

#[test]
fn recherche_sans_accents() {
    let n = navigation(&FRANCAIS, true, &propres());
    assert_eq!(chercher(&n, "luminosite"), vec![1]);
    assert_eq!(chercher(&n, "DÉMARRER windows"), vec![3]);
    assert_eq!(chercher(&n, "  "), Vec::<usize>::new());
    assert_eq!(chercher(&n, "introuvable"), Vec::<usize>::new());
    assert_eq!(simplifier("Écran Évolué"), "ecran evolue");
    assert_eq!(simplifier("Œuvre, Cæsar, España"), "oeuvre, caesar, espana");
    assert!(section_trouvee("oeuvre", "L’œuvre en cours", &[]));
    assert!(section_trouvee("œuvre", "Oeuvre en cours", &[]));
}

/// La recherche ouvre une section : accents, plusieurs mots, rien de tapé.
#[test]
fn section_ouverte_par_la_recherche() {
    let mots = ["Luminosité", "Contraste"];
    assert!(section_trouvee("ecran", "Écrans", &mots));
    assert!(section_trouvee("LUMINOSITE", "Écrans", &mots));
    assert!(section_trouvee("contraste ecrans", "Écrans", &mots));
    assert!(section_trouvee("  contr ", "Écrans", &mots));
    assert!(!section_trouvee("contraste volume", "Écrans", &mots));
    assert!(!section_trouvee("", "Écrans", &mots));
    assert!(!section_trouvee("   ", "Écrans", &mots));
    assert!(!section_trouvee("son", "Écrans", &[]));
    assert!(section_trouvee("avancé", "Réglages avancés", &[]));
}

/// Hors recherche : toutes les lignes, un espace avant Général (la première des trois pages
/// communes) ; sans page propre, pas d'espace en tête.
#[test]
fn lignes_et_espace_avant_les_pages_communes() {
    let n = navigation(&FRANCAIS, true, &propres());
    let l = lignes_de_navigation(&n, "");
    assert_eq!(l.iter().map(|x| x.rang).collect::<Vec<_>>(), [0, 1, 2, 3, 4, 5]);
    let espaces: Vec<usize> = l.iter().filter(|x| x.espace_avant).map(|x| x.rang).collect();
    assert_eq!(espaces, [3]);
    let seules = navigation(&FRANCAIS, false, &[]);
    assert!(lignes_de_navigation(&seules, "").iter().all(|x| !x.espace_avant));
}

/// C-68 : la recherche marche quel que soit le nombre de pages (ici trois, puis six) ; elle ne
/// montre que les pages trouvées, sans espace.
#[test]
fn la_recherche_marche_avec_peu_de_pages() {
    let ligne = |rang| LigneNavigation {
        rang,
        espace_avant: false,
    };
    let seules = navigation(&FRANCAIS, false, &[]);
    assert_eq!(lignes_de_navigation(&seules, "langue"), [ligne(0)]);
    let n = navigation(&FRANCAIS, true, &propres());
    assert_eq!(lignes_de_navigation(&n, "luminosite"), [ligne(1)]);
    assert_eq!(lignes_de_navigation(&n, "general"), [ligne(3)]);
    // Des espaces seuls : pas une recherche.
    assert_eq!(lignes_de_navigation(&n, "   ").len(), n.len());
    assert!(lignes_de_navigation(&n, "introuvable").is_empty());
}

/// C-68 : ce que la bibliothèque montre dans ses trois pages se trouve par le titre de sa carte
/// ou par son bouton, en français et en anglais.
#[test]
fn les_reglages_communs_se_cherchent() {
    for t in [&FRANCAIS, &ANGLAIS] {
        let n = navigation(t, false, &[]);
        let attendus: [&[&str]; 3] = [
            &[
                t.demarrer_avec_windows,
                t.langue,
                t.notifications,
                t.journal,
                t.ouvrir_le_journal,
                t.effacer_le_journal,
                t.journal_detaille,
                t.remise_a_zero,
                t.retablir,
            ],
            &[
                t.rechercher_mise_a_jour,
                t.chercher_mises_a_jour,
                t.dossier_installateurs,
                t.installer_maintenant,
                t.nouveautes,
            ],
            &[t.licence, t.voir_licences, t.credits],
        ];
        for (rang, textes) in attendus.into_iter().enumerate() {
            for texte in textes {
                assert!(chercher(&n, texte).contains(&rang), "{texte}");
            }
        }
    }
}

/// C-68 : ce que le logiciel ajoute à une page commune se trouve par ses mots ; les pages
/// propres n'en reçoivent pas par là.
#[test]
fn les_mots_des_pages_communes_se_cherchent() {
    let mut n = navigation(&FRANCAIS, true, &propres());
    assert!(chercher(&n, "reglage invente").is_empty());
    ajouter_mots_communs(&mut n, |cle| vec![format!("Réglage inventé {cle}")]);
    assert_eq!(chercher(&n, "reglage invente"), [0, 3, 4, 5]);
    for (cle, rang) in [(ACCUEIL, 0), (GENERAL, 3), (MISE_A_JOUR, 4), (A_PROPOS, 5)] {
        assert_eq!(chercher(&n, &format!("invente {cle}")), [rang]);
    }
    // Les mots de la bibliothèque restent.
    assert_eq!(chercher(&n, "demarrer avec windows"), [3]);
}

/// C-80 : la largeur suit l'en-tête et le plus long nom de page, marges comprises, arrondie
/// au point du dessus, bornée entre 250 et 340 points.
#[test]
fn largeur_de_la_colonne() {
    // En-tête : 8 + 32 + 4 + 8 + 100 = 152 ; ligne : 46 + 120,3 + 32 = 198,3 ; marges 16.
    assert_eq!(largeur_navigation(100.0, 80.0, 8.0, [120.3, 60.0]), 250.0);
    // 46 + 200,2 + 32 + 16 = 294,2 → 295.
    assert_eq!(largeur_navigation(100.0, 80.0, 8.0, [200.2]), 295.0);
    // L'en-tête l'emporte : 8 + 32 + 4 + 8 + 230 + 16 = 298 (la version, plus longue).
    assert_eq!(largeur_navigation(100.0, 230.0, 8.0, [10.0]), 298.0);
    assert_eq!(largeur_navigation(100.0, 80.0, 8.0, [500.0]), 340.0);
    assert_eq!(largeur_navigation(0.0, 0.0, 0.0, []), 250.0);
}

/// La navigation refaite : les mêmes clés ne la refont pas ; une page partie renvoie à
/// Général, une page gardée garde son nouveau rang.
#[test]
fn page_gardee_quand_les_pages_changent() {
    let avant = propres();
    let suivi = SuiviNavigation::de(true, &avant);
    assert!(suivi.memes_pages(true, &avant));
    assert!(!suivi.memes_pages(false, &avant));
    // Un titre change, pas une clé : la même navigation.
    let mut renommees = avant.clone();
    renommees[0].titre = "Moniteurs".into();
    assert!(suivi.memes_pages(true, &renommees));
    assert!(!suivi.memes_pages(true, &avant[..2]));
    let mut inverse = avant.clone();
    inverse.swap(0, 2);
    assert!(!suivi.memes_pages(true, &inverse));
    assert!(SuiviNavigation::default().memes_pages(false, &[]));
    // « Écrans » disparaît : Général ; « Dispositions » passe au rang 1.
    let apres = navigation(&FRANCAIS, true, &avant[2..]);
    assert_eq!(page_suivie(&apres, "ecrans"), PageSuivie::Perdue(2));
    assert_eq!(page_suivie(&apres, "dispositions"), PageSuivie::Gardee(1));
    assert_eq!(page_suivie(&apres, A_PROPOS), PageSuivie::Gardee(4));
}

/// Les rangs des pages communes (`PageCommune::rang`, un `match` complet vérifié à la
/// compilation contre `TOUTES`) couvrent exactement 0..n, chacun une fois, dans l'ordre de
/// `TOUTES`.
#[test]
fn les_rangs_couvrent_exactement_0_a_n() {
    let rangs: Vec<usize> = PageCommune::TOUTES.iter().map(|p| p.rang()).collect();
    let attendus: Vec<usize> = (0..PageCommune::TOUTES.len()).collect();
    assert_eq!(rangs, attendus);
    for p in PageCommune::TOUTES {
        assert_eq!(PageCommune::TOUTES.get(p.rang()), Some(&p));
    }
}

/// Chaque page commune a sa clé et se retrouve par elle ; toute autre clé est une page du
/// logiciel. L'Accueil est la première de `TOUTES`, les autres sont toutes en bas de la
/// navigation, dans l'ordre de `TOUTES` : aucune ne peut y manquer.
#[test]
fn chaque_page_commune_a_sa_cle() {
    for p in PageCommune::TOUTES {
        assert_eq!(PageCommune::de_cle(p.cle()), Some(p));
    }
    for t in [&FRANCAIS, &ANGLAIS] {
        let communes: Vec<String> = std::iter::once(page_accueil(t))
            .chain(pages_communes(t))
            .map(|p| p.cle)
            .collect();
        let toutes: Vec<&str> = PageCommune::TOUTES.iter().map(|p| p.cle()).collect();
        assert_eq!(communes, toutes);
        // Avec l'Accueil et sans page propre, la navigation est exactement `TOUTES`.
        let n: Vec<String> = navigation(t, true, &[]).into_iter().map(|p| p.cle).collect();
        assert_eq!(n, toutes);
    }
    assert_eq!(PageCommune::de_cle("ecrans"), None);
    // Une page propre qui prend une clé commune est écartée de la navigation.
    let n = navigation(&FRANCAIS, true, &[Page::new(GENERAL, "Mon Général", 'x')]);
    assert_eq!(n.iter().filter(|p| p.cle == GENERAL).count(), 1);
}

/// Les clés que la racine ré-exporte en entier (`pages::cles`) sont exactement celles des
/// pages de [`PageCommune::TOUTES`] : une page de plus sans sa clé dans `cles`, ou une clé sans
/// page, casse cet essai (la liste de la racine n'est tenue nulle part à la main).
#[test]
fn chaque_page_commune_a_sa_cle_exportee() {
    let source = include_str!("pages.rs");
    let (_, bloc) = source.split_once("pub mod cles {").expect("le module des clés");
    let (bloc, _) = bloc.split_once("\n}\n").expect("la fin du module des clés");
    let mut declarees: Vec<&str> = bloc
        .lines()
        .filter(|l| l.trim_start().starts_with("pub const "))
        .map(|l| l.split('"').nth(1).expect("une clé entre guillemets"))
        .collect();
    let mut attendues: Vec<&str> = PageCommune::TOUTES.iter().map(|p| p.cle()).collect();
    declarees.sort_unstable();
    attendues.sort_unstable();
    assert_eq!(declarees, attendues);
}
