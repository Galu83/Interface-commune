//! « Rechercher un paramètre » (C-68), mis en page par egui seul, sans aucune fenêtre : le champ
//! est là quel que soit le nombre de pages, dit quand rien n'est trouvé, et trouve ce qu'un
//! logiciel ajoute à une page commune.

#![allow(
    clippy::expect_used,
    reason = "dans un essai, un verrou empoisonné doit faire échouer l'essai"
)]

// Partagé avec `sans_fenetre.rs` : chaque fichier d'essais n'en prend qu'une partie.
#[allow(dead_code, reason = "chaque fichier d'essais n'en prend qu'une partie")]
#[path = "sans_fenetre/commun.rs"]
mod commun;

use std::sync::atomic::{AtomicBool, Ordering};

use commun::{Dessine, identite, image_parametres};
use interface_commune::parametres::Parametres;
use interface_commune::parametres::modele::{ACCUEIL, GENERAL};
use interface_commune::{Communs, Identite, Page, Reglages, Textes, Valeur, polices, textes};

/// Un logiciel inventé, avec l'Accueil et une page propre (cinq pages), qui donne les mots de ce
/// qu'il ajoute à l'Accueil et à Général.
struct Essai {
    identite: Identite,
    anglais: AtomicBool,
}

impl Essai {
    fn new() -> Essai {
        Essai {
            identite: identite(),
            anglais: AtomicBool::new(false),
        }
    }
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
    }

    fn textes(&self) -> &Textes {
        if self.anglais.load(Ordering::Relaxed) {
            &textes::ANGLAIS
        } else {
            &textes::FRANCAIS
        }
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn accueil(&self) -> bool {
        true
    }

    fn pages(&self) -> Vec<Page> {
        vec![Page::new("ecrans", "Écrans", '\u{E7F4}').avec_mots(&["Luminosité"])]
    }

    fn mots_communs(&self, cle: &str) -> Vec<String> {
        match cle {
            ACCUEIL => vec!["Résumé de la journée".into()],
            GENERAL => vec!["Démarrer au réveil".into(), "Écrans de veille".into()],
            _ => Vec::new(),
        }
    }

    fn communs(&self) -> Communs {
        Communs::default()
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

/// Un logiciel qui ne donne aucun mot pour les pages communes : il n'a rien à écrire.
struct SansMots(Identite);

impl Reglages for SansMots {
    fn identite(&self) -> &Identite {
        &self.0
    }

    fn action(&self, _: &str) {}

    fn rechercher_mise_a_jour(&self) {}

    fn communs(&self) -> Communs {
        Communs::default()
    }

    fn changer(&self, _: &str, _: Valeur) {}
}

/// Les textes écrits à gauche de la page (la navigation), quand `tape` est cherché.
fn navigation(l: &dyn Reglages, tape: &str) -> Vec<String> {
    let mut s = Parametres::new(l, None);
    let largeur = 250.0;
    s.recherche = tape.into();
    image_parametres(&mut s, l)
        .into_iter()
        .filter_map(|d| match d {
            // Les icônes sont des signes seuls.
            Dessine::Texte { texte, rect, .. } if rect.left() < largeur && texte.chars().count() > 1 => {
                Some(texte)
            }
            Dessine::Texte { .. } | Dessine::Image(_) | Dessine::Rond(..) => None,
        })
        .collect()
}

/// Sans les trois lignes du haut : le nom, la version, le champ de recherche.
fn pages(l: &dyn Reglages, tape: &str) -> Vec<String> {
    navigation(l, tape).split_off(3)
}

/// Le champ est montré même avec trois pages ; rien de tapé, toutes les pages sont là.
#[test]
fn le_champ_est_toujours_montre() {
    if polices::polices().is_err() {
        return;
    }
    let l = SansMots(identite());
    assert_eq!(
        navigation(&l, ""),
        [
            "Démo",
            "Version 1.2.3",
            "Rechercher un paramètre",
            "Général",
            "Mise à jour",
            "À propos"
        ]
    );
    assert_eq!(pages(&l, "langue"), ["Général"]);
    assert_eq!(navigation(&Essai::new(), "")[2], "Rechercher un paramètre");
}

/// Rien de trouvé : une phrase le dit, dans la langue du logiciel, au lieu d'une colonne vide.
/// Quelque chose de trouvé, ou rien de tapé : pas de phrase.
#[test]
fn rien_de_trouve_se_dit() {
    if polices::polices().is_err() {
        return;
    }
    let l = Essai::new();
    assert_eq!(pages(&l, "introuvable"), ["Aucun paramètre trouvé"]);
    assert!(!navigation(&l, "").contains(&"Aucun paramètre trouvé".to_string()));
    assert!(!navigation(&l, "  ").contains(&"Aucun paramètre trouvé".to_string()));
    l.anglais.store(true, Ordering::Relaxed);
    assert_eq!(pages(&l, "nowhere"), ["No settings found"]);
}

/// Un réglage qu'un logiciel ajoute à une page commune se trouve par la recherche, à côté des
/// pages propres et des mots de la bibliothèque.
#[test]
fn un_reglage_ajoute_a_une_page_commune_se_trouve() {
    if polices::polices().is_err() {
        return;
    }
    let l = Essai::new();
    assert_eq!(pages(&l, "reveil"), ["Général"]);
    assert_eq!(pages(&l, "JOURNEE"), ["Accueil"]);
    assert_eq!(pages(&l, "ecrans"), ["Écrans", "Général"]);
    assert_eq!(pages(&l, "demarrer avec windows"), ["Général"]);
    // Une autre langue refait la navigation : les mots restent.
    let mut s = Parametres::new(&l, None);
    l.anglais.store(true, Ordering::Relaxed);
    s.suivre(&l);
    let general = s.pages.iter().find(|p| p.cle == GENERAL).expect("Général");
    assert!(general.mots.contains(&"Démarrer au réveil".to_string()));
}
