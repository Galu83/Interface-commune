//! Ce que KVMSoft prend de la bibliothèque.

use interface_commune as ic;
#[rustfmt::skip]
use interface_commune::{Communs as _, Credit as _, Etat as _, EtatMiseAJour as _, GenreEtat as _, Identite as _, Instantane as _, Logiciel as _, Page as _, Palette as _, Reglages as _, Rgb as _, Valeur as _, autres_fenetres::Ouverture as _, briques as _, briques::Brique as _, briques::Case as _, briques::Pastille as _, capture as _, capture::Options as _, cles as _, couleurs as _, dessin as _, dessin::Genre as _, dessin::carte as _, dessin::carte_large as _, horloge as _, horloge::AuClic as _, horloge::Horloge as _, horloge::MessageWindows as _, horloge::Niveau as _, horloge::Poste as _, horloge::Reveil as _, menu::Action as _, menu_choix as _, menu_choix::Ligne as _, menu_choix::MenuChoix as _, menu_choix::Resultat as _, mesures::ILLUSTRE_CASES_MAX as _, mesures::PARAMETRES_TAILLE as _, parametres::Contexte as _, parametres::Parametres as _, parametres::modele as _, parametres::modele::A_PROPOS as _, parametres::modele::GENERAL as _, parametres::modele::MISE_A_JOUR as _, pastilles as _, pastilles::Marque as _, pastilles::marque as _, place::Place as _, sonde as _, sonde::Delais as _, sonde::Inscription as _, sonde::battement as _, sonde::brancher_le_journal as _, sonde::etape as _, sonde::inscrire as _, sonde::regler as _, textes::FRANCAIS as _, theme as _, theme::ARRONDI_CARTE as _, theme::ARRONDI_CONTROLE as _, theme::Rgb as _, theme::TAILLE_EXPLICATION as _, theme::TAILLE_PETIT as _, theme::TAILLE_SECTION as _, theme::TAILLE_TEXTE as _, theme::TAILLE_TITRE as _, theme::TAILLE_TITRE_VOLET as _, toutes_faites as _, toutes_faites::Bouton as _, toutes_faites::Champ as _, toutes_faites::EtatSimple as _, toutes_faites::FenetreSimple as _, toutes_faites::PLUS_TARD as _, toutes_faites::Reponse as _, toutes_faites::Simple as _, toutes_faites::Ton as _, toutes_faites::ouvrir_simple as _, zone::FinDeSession as _};

/// Un logiciel inventé qui remplace, dans les traits, les mêmes méthodes que KVMSoft.
struct Imite(ic::Identite);

impl ic::Reglages for Imite {
    fn action(&self, _cle: &str) {}
    fn changer(&self, _cle: &str, _valeur: ic::Valeur) {}
    fn communs(&self) -> ic::Communs {
        ic::Communs::default()
    }
    fn dessiner_general(&self, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn dessiner_mise_a_jour(&self, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn dessiner_page(&self, _cle: &str, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn dessiner_pied(&self, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn identite(&self) -> &ic::Identite {
        &self.0
    }
    fn instantane(&self) -> Option<ic::Instantane> {
        None
    }
    fn pages(&self) -> Vec<ic::Page> {
        Vec::new()
    }
    fn peut_fermer(&self, _imposee: bool) -> bool {
        true
    }
    fn place_parametres(&self) -> Option<ic::place::Place> {
        None
    }
    fn rechercher_mise_a_jour(&self) {}
    fn remettre(&self, _instantane: &ic::Instantane) {}
    fn retablir_explication(&self) -> Option<String> {
        None
    }
    fn retenir_place(&self, _place: ic::place::Place) {}
}

impl ic::Logiciel for Imite {
    fn actions_menu(&self) -> Vec<ic::menu::Action> {
        Vec::new()
    }
    fn briques(&self) -> Vec<ic::briques::Brique> {
        Vec::new()
    }
    fn etat(&self) -> ic::Etat {
        etat()
    }
    fn icone_etat(&self, _taille: u32, _barre_sombre: bool) -> Option<Vec<u8>> {
        None
    }
    fn noter(&self, _ligne: String) {}
    fn quitter(&self) {}
}

fn etat() -> ic::Etat {
    ic::Etat {
        genre: ic::GenreEtat::Pret,
        titre: String::new(),
        ligne: String::new(),
        detail: None,
    }
}

/// Le dessin : les couleurs, les contrôles, les mesures du thème qu'il reprend pour ses dessins.
#[test]
fn le_dessin_reste() {
    let _ = ic::Palette::de;
    let _: fn() -> ic::theme::ChoixWindows = ic::apparence::choix_windows;
    let _: fn(ic::Rgb) -> egui::Color32 = ic::apparence::couleur;
    let _: fn() -> [ic::Rgb; 10] = ic::apparence::couleurs_pastilles;
    let _: fn(&mut egui::Ui, &ic::Palette, &[ic::Rgb], Option<usize>, &str) -> Option<usize> =
        ic::couleurs::choisir_couleur;
    let _: fn() -> [ic::Rgb; 10] = ic::couleurs::palette;
    let _: fn(&mut egui::Ui, &ic::Palette, &ic::briques::Pastille) -> egui::Response =
        ic::couleurs::pastille_de_carte;
    let _ = ic::dessin::Genre::Accent;
    let _: fn(&mut egui::Ui, &ic::Palette, Option<char>, &str, ic::dessin::Genre) -> egui::Response =
        ic::dessin::bouton;
    let _: fn(&mut egui::Ui, &ic::Palette, char, &str) -> egui::Response = ic::dessin::bouton_icone;
    let _: fn(&ic::Palette) -> egui::Frame = ic::dessin::cadre_carte;
    let _: fn(&mut egui::Ui, &ic::Palette, char, &str, &str) -> bool = ic::dessin::carte_chevron;
    let _: fn(&mut egui::Ui, &ic::Palette, char, &str, &str) = ic::dessin::carte_info;
    let _: fn(&mut egui::Ui, ic::Rgb, char, &str) = ic::dessin::etat;
    let _: fn(&egui::Ui, &ic::Palette, &egui::Response, u8) = ic::dessin::focus;
    let _: fn(&egui::Ui, egui::Pos2, char, f32, ic::Rgb) = ic::dessin::icone;
    let _: fn(&str) -> String = ic::dessin::insecables;
    let _: fn(&mut egui::Ui, &ic::Palette, &ic::Textes, &mut bool) -> egui::Response =
        ic::dessin::interrupteur_ecrit;
    let _: fn(&mut egui::Ui, &str) = ic::dessin::titre_section;
    let _: fn(ic::Rgb) -> ic::Rgb = ic::pastilles::couleur_lettre;
    let _: fn(char) -> bool = ic::polices::icone_disponible;
    let _: fn(f32) -> egui::FontId = ic::polices::semibold;
    let _: fn(Option<char>, Option<char>, fn(char) -> bool) -> Option<ic::pastilles::Marque> =
        ic::pastilles::marque;
    // Les mesures du thème que KVMSoft reprend pour ses propres dessins.
    let _: [u8; 2] = [ic::theme::ARRONDI_CARTE, ic::theme::ARRONDI_CONTROLE];
    let _: [f32; 6] = [
        ic::theme::TAILLE_TITRE,
        ic::theme::TAILLE_TITRE_VOLET,
        ic::theme::TAILLE_SECTION,
        ic::theme::TAILLE_TEXTE,
        ic::theme::TAILLE_PETIT,
        ic::theme::TAILLE_EXPLICATION,
    ];
}

/// Les fenêtres, les Paramètres et ses pages.
#[test]
fn les_fenetres_et_les_reglages_restent() {
    let _ = ic::Communs::default;
    let _ = ic::Page::new;
    let _ = ic::parametres::Parametres::new;
    let _: fn(&dyn ic::Reglages, Option<&std::path::Path>, &str) -> Option<std::path::PathBuf> =
        ic::parametres::fenetre::choisir_dossier;
    let _: fn(&dyn ic::Reglages, bool) -> egui::IconData = ic::parametres::fenetre::icone_fenetre;
    let _: fn(&[ic::Page], &str) -> Vec<usize> = ic::parametres::modele::chercher;
    let _: fn(&ic::Textes, bool, &[ic::Page]) -> Vec<ic::Page> = ic::parametres::modele::navigation;
    let _: fn(&[ic::Page], Option<&str>) -> usize = ic::parametres::modele::rang_de_page;
    let _: fn(&str, &str, &[&str]) -> bool = ic::parametres::modele::section_trouvee;
    let _: fn(ic::place::Place) -> Option<ic::place::Place> = ic::place::place_valable;
    let _: fn(
        &mut egui::Ui,
        &ic::Palette,
        &ic::Textes,
        &ic::toutes_faites::Simple,
        &mut ic::toutes_faites::EtatSimple,
    ) -> Option<ic::toutes_faites::Clic> = ic::toutes_faites::dessiner_simple;
    let _: fn(
        &ic::autres_fenetres::AutresFenetres,
        &str,
        ic::autres_fenetres::Ouverture,
        &ic::Textes,
        ic::toutes_faites::Simple,
        fn(ic::toutes_faites::Reponse),
    ) -> Option<ic::toutes_faites::FenetreSimple> = ic::toutes_faites::ouvrir_simple;
    let _: fn(&str, [f32; 2]) -> ic::autres_fenetres::Ouverture = ic::autres_fenetres::Ouverture::new;
    let logiciel = Imite(super::identite());
    let _: &dyn ic::Logiciel = &logiciel;
}

/// L'icône, la sonde et Windows, dont ses tests qui n'attendent jamais : une horloge à soi, une sonde
/// réglée.
#[test]
fn l_icone_et_la_sonde_restent() {
    let _ = ic::cles::NOTIFICATIONS_ESSAYER;
    let _ = ic::horloge::Horloge::new;
    let _: fn(&str, &ic::horloge::Reveil) -> Result<ic::horloge::Unique, bool> =
        ic::horloge::instance_unique_avec;
    let _: fn() = ic::horloge::reglage_dpi;
    let _: fn(&'static str) -> ic::sonde::Imbriquee = ic::sonde::imbriquee;
    let _: fn(&std::path::Path) -> bool = ic::systeme::disque_local;
    let _: fn(&[char]) -> Result<Vec<char>, String> = ic::verification::logos_absents;
    let _: fn(u32, usize, isize) -> Option<ic::zone::FinDeSession> = ic::zone::FinDeSession::de;
    let _: fn(&str) -> ic::horloge::Horloge = ic::horloge::Horloge::new;
    let _: fn(&'static str, Option<Box<dyn Fn() + Send + Sync>>) -> ic::sonde::Inscription =
        ic::sonde::inscrire;
    let _: fn() = ic::sonde::battement;
    let _: fn(&'static str) = ic::sonde::etape;
    let _: fn(fn(String)) = ic::sonde::brancher_le_journal;
    let _: fn(ic::sonde::Delais) = ic::sonde::regler;
    let _: fn() = ic::sonde::retenir_les_paniques;
    let _: fn() -> Option<String> = ic::sonde::lieu_de_la_derniere_panique;
    let _ = ic::sonde::Delais {
        pas: std::time::Duration::ZERO,
        blocage: std::time::Duration::ZERO,
    };
}

/// Promesse de format : KVMSoft envoie à un autre PC le rang (0 à 9) de la couleur d'un
/// appareil, pas la couleur. Le même rang doit donner la même couleur partout, quelle que
/// soit la version de la bibliothèque de chaque côté : ces dix couleurs ne changent pas
/// d'ordre ni de valeur. Une couleur en plus s'ajoute derrière (rang 10, 11…).
#[test]
fn les_rangs_des_couleurs_restent() {
    const RANGS: [u32; 10] = [
        0x7B57C9, // 0 violet
        0xB03A9C, // 1 magenta
        0x1D7F86, // 2 sarcelle foncé
        0x94604F, // 3 brun
        0x667A94, // 4 ardoise
        0x857A2A, // 5 olive
        0x3865F3, // 6 indigo
        0xC0416B, // 7 framboise
        0x8E679E, // 8 prune
        0x7C6D61, // 9 taupe
    ];
    let palette = ic::couleurs::palette();
    for (rang, (couleur, attendue)) in palette.iter().zip(RANGS).enumerate() {
        let lue = u32::from(couleur.0) << 16 | u32::from(couleur.1) << 8 | u32::from(couleur.2);
        assert_eq!(
            lue, attendue,
            "le rang {rang} a changé de couleur : promesse de format rompue"
        );
    }
    assert_eq!(
        palette,
        ic::apparence::couleurs_pastilles(),
        "une seule liste de couleurs"
    );
}
