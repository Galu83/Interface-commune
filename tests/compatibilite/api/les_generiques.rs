//! Les traits qu'un logiciel met en œuvre, et les fonctions génériques : ce qui ne se vérifie pas
//! d'un simple pointeur de fonction.

use std::time::{Duration, Instant};

use interface_commune as ic;

use ic::autres_fenetres::{AutresFenetres, Cadre, Contenu, Ouverture};
use ic::fenetres::{Demande, Evenement, Fin, Garde, Ouvreur, Reception, Supervise};
use ic::parametres::Contexte;
use ic::parametres::modele::{Instantane, page_demandee};

/// Un logiciel qui n'écrit que ce que les traits exigent : le reste garde sa façon par défaut.
struct Minimal(ic::Identite);

impl ic::Reglages for Minimal {
    fn identite(&self) -> &ic::Identite {
        &self.0
    }
    fn action(&self, _cle: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> ic::Communs {
        ic::Communs::default()
    }
    fn changer(&self, _cle: &str, _valeur: ic::Valeur) {}
}

impl ic::Logiciel for Minimal {
    fn etat(&self) -> ic::Etat {
        ic::Etat {
            genre: ic::GenreEtat::Pret,
            titre: String::new(),
            ligne: String::new(),
            detail: None,
        }
    }
    fn quitter(&self) {}
    fn noter(&self, _ligne: String) {}
}

/// Une fenêtre, et une boucle de fenêtres, qui n'écrivent que ce que les traits exigent.
struct Vide;

impl Contenu for Vide {
    fn dessiner(&mut self, _ui: &mut egui::Ui, _cadre: &mut Cadre<'_>) {}
}

impl Supervise for Vide {
    fn boucle(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn perdues(&mut self, _e: &Evenement) {}
    fn attendre_un_clic(&mut self) -> bool {
        false
    }
}

impl Ouvreur for Vide {
    fn surface(
        &mut self,
        _demandes: &Reception,
        _premiere: Option<Demande>,
    ) -> Result<Option<Demande>, (String, Option<Demande>)> {
        Ok(None)
    }
    fn parametres(&mut self, _page: Option<String>) -> Result<(), String> {
        Ok(())
    }
    fn secours(&mut self, _d: &Demande) {}
    fn noter(&mut self, _ligne: String) {}
}

#[test]
fn reglages_reste() {
    fn toutes<T: ic::Reglages>() {
        let _: fn(&T) -> &ic::Identite = T::identite;
        let _: fn(&T) -> &ic::Textes = T::textes;
        let _: fn(&T, &str) = T::action;
        let _: fn(&T) = T::rechercher_mise_a_jour;
        let _: fn(&T) -> bool = T::accueil;
        let _: fn(&T) -> Vec<ic::Page> = T::pages;
        let _: fn(&T, &str, &mut egui::Ui, &mut Contexte<'_>) = T::dessiner_page;
        let _: [fn(&T, &mut egui::Ui, &mut Contexte<'_>); 4] = [
            T::dessiner_general,
            T::dessiner_mise_a_jour,
            T::dessiner_a_propos,
            T::dessiner_pied,
        ];
        let _: fn(&T) -> Option<String> = T::retablir_explication;
        let _: fn(&T, &str) -> bool = T::alerte;
        let _: fn(&T) -> ic::Communs = T::communs;
        let _: fn(&T, &str, ic::Valeur) = T::changer;
        let _: fn(&T) -> Option<ic::Instantane> = T::instantane;
        let _: fn(&T, &ic::Instantane) = T::remettre;
        let _: fn(&T, bool) -> bool = T::peut_fermer;
        let _: fn(&T) -> Option<ic::place::Place> = T::place_parametres;
        let _: fn(&T, ic::place::Place) = T::retenir_place;
        fn partage<T: Send + Sync + 'static>() {}
        partage::<T>();
    }
    toutes::<Minimal>();
    let _: fn(&Minimal) -> &dyn ic::Reglages = |m| m;
}

#[test]
fn logiciel_reste() {
    fn toutes<T: ic::Logiciel>() {
        let _: fn(&T) -> ic::Etat = T::etat;
        let _: [fn(&T) -> Vec<ic::briques::Brique>; 2] = [T::briques, T::briques_du_pied];
        let _: fn(&T, &egui::Context) -> Vec<ic::briques::Brique> = T::briques_avec_contexte;
        let _: fn(&T) -> Option<ic::bandeau::Bandeau> = T::bandeau;
        let _: fn(&T) -> ic::place::PlacementVolet = T::placement_volet;
        let _: [fn(&T) -> Vec<ic::menu::Action>; 2] = [T::actions_menu, T::lignes_en_plus];
        let _: fn(&T, u32, bool) -> Option<Vec<u8>> = T::icone_etat;
        let _: fn(&T) -> Option<ic::FenetrePrincipale> = T::fenetre_principale;
        let _: [fn(&T); 2] = [T::ouvrir_fenetre_principale, T::quitter];
        let _: fn(&T, String) = T::noter;
        fn comprend<T: ic::Reglages>() {}
        comprend::<T>();
    }
    toutes::<Minimal>();
    let _: fn(&Minimal) -> &dyn ic::Logiciel = |m| m;
}

#[test]
fn contenu_reste() {
    fn toutes<T: Contenu>() {
        let _: fn(&mut T, &mut egui::Ui, &mut Cadre<'_>) = T::dessiner;
        let _: fn(&mut T, bool) -> bool = T::peut_fermer;
        let _: fn(&T) -> bool = T::prete;
        let _: fn(&mut T, Option<ic::place::Place>) = T::fermee;
        let _: fn(&AutresFenetres, &str, Ouverture, T) -> bool = AutresFenetres::ouvrir;
        fn passe<T: Send + 'static>() {}
        passe::<T>();
    }
    toutes::<Vide>();
    let _: fn(Vide) -> Box<dyn Contenu> = |v| Box::new(v);
}

#[test]
fn la_boucle_des_fenetres_reste() {
    fn supervisee<T: Supervise>() {
        let _: fn(&mut T) -> Result<(), String> = T::boucle;
        let _: fn(&mut T, &Evenement) = T::perdues;
        let _: fn(&mut T) -> bool = T::attendre_un_clic;
        let _: fn(&T) -> bool = T::quitter;
        let _: fn(&mut T, fn() -> Instant) -> Fin = ic::fenetres::superviser_les_fenetres;
    }
    fn ouverte<T: Ouvreur>() {
        let _: fn(&mut T, &Reception, Option<Demande>) -> Result<Option<Demande>, (String, Option<Demande>)> =
            T::surface;
        let _: fn(&mut T, Option<String>) -> Result<(), String> = T::parametres;
        let _: fn(&mut T, &Demande) = T::secours;
        let _: fn(&mut T, String) = T::noter;
        let _: fn(&ic::fenetres::Liens, &mut T, &Reception) = ic::fenetres::boucle_des_fenetres;
    }
    supervisee::<Vide>();
    ouverte::<Vide>();
    let _: fn(&mut Vide) -> (&mut dyn Supervise,) = |v| (v,);
    let _: fn(&mut Vide) -> (&mut dyn Ouvreur,) = |v| (v,);
}

#[test]
fn les_generiques_restent() {
    let _: fn(&mut Garde, Option<u8>, Duration, bool) -> Option<u8> = Garde::filtrer::<u8>;
    let _: fn(&[String]) -> Option<Option<String>> = page_demandee::<String>;
    let _: fn(&[&'static str]) -> Option<Option<String>> = page_demandee::<&'static str>;
    let _: fn(u32) -> Instantane = Instantane::new::<u32>;
    let _: fn(&Instantane) -> Option<&u32> = Instantane::get::<u32>;
    let _: fn(usize, usize, f32, fn(f32, f32) -> bool) -> u8 = ic::theme::couverture;
    let _: fn(
        &ic::toutes_faites::Poignee<ic::toutes_faites::Simple>,
        fn(&ic::toutes_faites::Simple) -> u32,
    ) -> u32 = ic::toutes_faites::Poignee::lire;
    let _: fn(&AutresFenetres, &dyn ic::Reglages, fn(String) -> Result<String, String>) -> bool =
        ic::signaler::ouvrir;
    let _: fn(&ic::zone::Zone) -> Option<String> = |z| {
        let premiere: Option<&str> = z.icones().next();
        premiere.map(String::from)
    };
}
