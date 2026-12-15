//! Ce que Vocalis prend de la bibliothèque.

use interface_commune as ic;
#[rustfmt::skip]
use interface_commune::{Communs as _, Etat as _, EtatMiseAJour as _, GenreEtat as _, Identite as _, Logiciel as _, Page as _, Palette as _, Reglages as _, Rgb as _, Valeur as _, apparence as _, apparence::Apparence as _, autres_fenetres as _, autres_fenetres::AutresFenetres as _, autres_fenetres::Cadre as _, autres_fenetres::Contenu as _, autres_fenetres::IMAGES_CACHEES as _, autres_fenetres::Ouverture as _, briques::Brique as _, capture as _, capture::Options as _, cles as _, dessin as _, horloge as _, horloge::AuClic as _, horloge::Horloge as _, horloge::MessageWindows as _, horloge::Niveau as _, horloge::Poste as _, menu as _, parametres::Contexte as _, parametres::Parametres as _, parametres::modele::DUREE_ANNULER as _, parametres::modele::Instantane as _, parametres::modele::page_demandee as _, place::Place as _, polices as _, surface as _, systeme as _, textes::FRANCAIS as _, theme::Surface as _, verification as _, zone::FinDeSession as _};

/// Un logiciel inventé qui remplace, dans les traits, les mêmes méthodes que Vocalis.
struct Imite(ic::Identite);

impl ic::Reglages for Imite {
    fn accueil(&self) -> bool {
        false
    }
    fn action(&self, _cle: &str) {}
    fn changer(&self, _cle: &str, _valeur: ic::Valeur) {}
    fn communs(&self) -> ic::Communs {
        ic::Communs::default()
    }
    fn dessiner_general(&self, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn dessiner_page(&self, _cle: &str, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn identite(&self) -> &ic::Identite {
        &self.0
    }
    fn instantane(&self) -> Option<ic::Instantane> {
        None
    }
    fn pages(&self) -> Vec<ic::Page> {
        Vec::new()
    }
    fn place_parametres(&self) -> Option<ic::place::Place> {
        None
    }
    fn rechercher_mise_a_jour(&self) {}
    fn remettre(&self, _instantane: &ic::Instantane) {}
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
    fn lignes_en_plus(&self) -> Vec<ic::menu::Action> {
        Vec::new()
    }
    fn noter(&self, _ligne: String) {}
    fn quitter(&self) {}
}

/// Une fenêtre à soi, comme celles de Vocalis.
struct Fenetre;

impl ic::autres_fenetres::Contenu for Fenetre {
    fn dessiner(&mut self, _ui: &mut egui::Ui, _cadre: &mut ic::autres_fenetres::Cadre<'_>) {}
    fn fermee(&mut self, _place: Option<ic::place::Place>) {}
    fn prete(&self) -> bool {
        true
    }
}

fn etat() -> ic::Etat {
    ic::Etat {
        genre: ic::GenreEtat::Pret,
        titre: String::new(),
        ligne: String::new(),
        detail: None,
    }
}

#[test]
fn les_noms_et_les_signatures_restent() {
    let _ = ic::apparence::Apparence::de;
    let _: fn(ic::Rgb) -> egui::Color32 = ic::apparence::couleur;
    let _: fn(&str) -> Result<ic::horloge::Unique, bool> = ic::horloge::instance_unique;
    let _ = ic::parametres::modele::Instantane::new::<u32>;
    let _: fn() -> egui::FontDefinitions = ic::polices::polices_ou_vides;
    let _: fn() -> ic::theme::ChoixWindows = ic::systeme::choix_windows;
    let _: fn(i32, i32) -> Option<([i32; 4], [i32; 4])> = ic::systeme::ecran_autour;
    let _: fn() -> Option<[i32; 2]> = ic::systeme::position_souris;
    let logiciel = Imite(super::identite());
    let _: &dyn ic::Logiciel = &logiciel;
    let _: Box<dyn ic::autres_fenetres::Contenu> = Box::new(Fenetre);
}
