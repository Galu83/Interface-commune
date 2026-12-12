//! Ce que PowerPeek prend de la bibliothèque.

use interface_commune as ic;
#[rustfmt::skip]
use interface_commune::{Communs as _, Credit as _, Etat as _, EtatMiseAJour as _, GenreEtat as _, Identite as _, Logiciel as _, Page as _, Palette as _, Reglages as _, Rgb as _, Textes as _, Valeur as _, apparence::Apparence as _, autres_fenetres::AutresFenetres as _, autres_fenetres::Ouverture as _, briques as _, briques::Brique as _, briques::ImageAppareil as _, briques::PlusAppareil as _, capture as _, capture::Options as _, cles as _, dessin as _, echelle as _, echelle::suivre_windows as _, fenetres::Demande as _, fenetres::Fin as _, fenetres::Liens as _, fenetres::Ouvert as _, fenetres::Supervise as _, fenetres::superviser_les_fenetres as _, horloge::Niveau as _, menu::Action as _, parametres as _, parametres::Contexte as _, parametres::Parametres as _, parametres::fenetre::PageVoulue as _, parametres::fenetre::choisir_dossier as _, parametres::fenetre::ouverture as _, parametres::fenetre::ouvrir_dans_boucle as _, parametres::modele as _, place::Place as _, place::PlacementVolet as _, polices::polices as _, seuils as _, sonde as _, sonde::Delais as _, sonde::Inscription as _, sonde::battement as _, sonde::brancher_le_journal as _, sonde::etape as _, sonde::inscrire as _, sonde::regler as _, seuils::Options as _, seuils::ReponseSeuils as _, seuils::Zone as _, textes as _, theme::ChoixWindows as _, theme::Surface as _, zone as _, zone::Bouton as _, zone::Evenement as _, zone::FenetresCommunes as _, zone::Image as _, zone::LigneMenu as _, zone::Message as _, zone::SuiteDuGeste as _, zone::Zone as _};

/// Un logiciel inventé qui remplace, dans les traits, les mêmes méthodes que PowerPeek.
struct Imite(ic::Identite);

impl ic::Reglages for Imite {
    fn action(&self, _cle: &str) {}
    fn changer(&self, _cle: &str, _valeur: ic::Valeur) {}
    fn communs(&self) -> ic::Communs {
        ic::Communs::default()
    }
    fn dessiner_a_propos(&self, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn dessiner_mise_a_jour(&self, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn dessiner_page(&self, _cle: &str, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn dessiner_pied(&self, _ui: &mut egui::Ui, _page: &mut ic::parametres::Contexte) {}
    fn identite(&self) -> &ic::Identite {
        &self.0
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
    fn retablir_explication(&self) -> Option<String> {
        None
    }
    fn retenir_place(&self, _place: ic::place::Place) {}
    fn textes(&self) -> &ic::Textes {
        &ic::textes::FRANCAIS
    }
}

impl ic::Logiciel for Imite {
    fn actions_menu(&self) -> Vec<ic::menu::Action> {
        Vec::new()
    }
    fn briques_avec_contexte(&self, _ctx: &egui::Context) -> Vec<ic::briques::Brique> {
        Vec::new()
    }
    fn briques_du_pied(&self) -> Vec<ic::briques::Brique> {
        Vec::new()
    }
    fn etat(&self) -> ic::Etat {
        etat()
    }
    fn noter(&self, _ligne: String) {}
    fn placement_volet(&self) -> ic::place::PlacementVolet {
        ic::place::PlacementVolet::default()
    }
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

/// Le dessin, le volet et le clic qui l'ouvre.
#[test]
fn le_dessin_et_le_volet_restent() {
    let _ = <Imite as ic::Logiciel>::placement_volet;
    let _ = ic::Palette::de;
    let _ = ic::apparence::Apparence::new;
    let _: fn(ic::Rgb) -> egui::Color32 = ic::apparence::couleur;
    let _: fn(
        &ic::fenetres::Liens,
        &ic::fenetres::Demandes,
        ic::theme::Surface,
        [i32; 4],
        Option<[i32; 2]>,
        std::time::Instant,
    ) -> ic::fenetres::Aiguillage = ic::fenetres::envoyer_le_clic;
    let _: fn(
        &ic::Textes,
        &[ic::menu::Action],
        &[ic::menu::Action],
    ) -> Vec<Option<ic::menu::LignePetitMenu>> = ic::menu::lignes;
    let _: fn(&mut egui::Ui, &ic::Palette, ic::Rgb, &str, &[Vec<ic::Rgb>]) -> Option<ic::Rgb> =
        ic::nuancier::bouton_nuancier;
    let _: fn() -> Result<egui::FontDefinitions, String> = ic::polices::polices;
    let _: fn() -> egui::FontDefinitions = ic::polices::polices_ou_vides;
    let _: fn(f32) -> egui::FontId = ic::polices::semibold;
    let _: fn(
        &mut egui::Ui,
        &ic::Palette,
        &str,
        &[ic::seuils::Zone<'_>],
        &mut [u8],
        &ic::seuils::Options<'_>,
    ) -> ic::seuils::ReponseSeuils = ic::seuils::barre_seuils;
    let _: fn(
        &mut egui::Ui,
        &ic::Palette,
        ic::theme::Surface,
        &dyn ic::Logiciel,
        Option<f32>,
    ) -> (Option<ic::surface::Choisi>, egui::Vec2) = ic::surface::dessiner_borne;
    let _ = ic::theme::Surface::Menu;
    let _ = ic::theme::Surface::Volet;
    let logiciel = Imite(super::identite());
    let _: &dyn ic::Logiciel = &logiciel;
}

/// La boucle du logiciel : les fenêtres de la bibliothèque, ses Paramètres, son échelle.
#[test]
fn les_fenetres_et_les_reglages_restent() {
    let _ = <Imite as ic::Reglages>::action;
    let _ = <Imite as ic::Reglages>::peut_fermer;
    let _ = ic::Page::new;
    let _: ic::fenetres::Ouvert = Default::default();
    let _ = ic::fenetres::Ouvert::Parametres;
    let _: fn(&dyn ic::Reglages, bool) -> ic::autres_fenetres::Ouverture = ic::parametres::fenetre::ouverture;
    let _: fn(&dyn ic::Reglages, Option<&std::path::Path>, &str) -> Option<std::path::PathBuf> =
        ic::parametres::fenetre::choisir_dossier;
    let _: fn(&dyn ic::Reglages) -> String = ic::parametres::Parametres::titre_fenetre;
    let _: fn(&ic::autres_fenetres::AutresFenetres, Option<egui::Context>) =
        ic::autres_fenetres::AutresFenetres::lier;
    let _: fn(&ic::autres_fenetres::AutresFenetres, &egui::Context, &ic::Palette) =
        ic::autres_fenetres::AutresFenetres::montrer;
    let _: fn(
        &ic::autres_fenetres::AutresFenetres,
        &std::sync::Arc<dyn ic::Reglages>,
        &ic::parametres::fenetre::PageVoulue,
        Option<String>,
    ) = ic::parametres::fenetre::ouvrir_dans_boucle;
    let _: ic::parametres::fenetre::PageVoulue = std::sync::Arc::new(std::sync::Mutex::new(None));
    let _: fn(&mut ic::parametres::Parametres, &mut egui::Ui, &ic::Palette, &dyn ic::Reglages) =
        ic::parametres::Parametres::dessiner;
    let _: fn(isize) -> bool = ic::echelle::suivre_windows;
}

/// La supervision de sa boucle (le trait, ses quatre méthodes et la fonction), l'icône, et la sonde
/// des fils branchée sur son journal.
#[test]
fn la_supervision_et_la_sonde_restent() {
    let _: fn(&str, &str, &str) -> u128 = ic::zone::guid_stable;
    let _ = [
        ic::zone::Bouton::Gauche,
        ic::zone::Bouton::Droit,
        ic::zone::Bouton::Milieu,
    ];
    let _: fn(&mut FaussesFenetres) -> Result<(), String> =
        <FaussesFenetres as ic::fenetres::Supervise>::boucle;
    let _: fn(&mut FaussesFenetres, &ic::fenetres::Evenement) =
        <FaussesFenetres as ic::fenetres::Supervise>::perdues;
    let _: fn(&mut FaussesFenetres) -> bool = <FaussesFenetres as ic::fenetres::Supervise>::attendre_un_clic;
    let _: fn(&FaussesFenetres) -> bool = <FaussesFenetres as ic::fenetres::Supervise>::quitter;
    let _: fn(&mut FaussesFenetres, fn() -> std::time::Instant) -> ic::fenetres::Fin =
        ic::fenetres::superviser_les_fenetres;
    let _ = [
        ic::fenetres::Fin::Quitter,
        ic::fenetres::Fin::Impossible(String::new()),
    ];
    let _: fn(&ic::fenetres::Evenement) -> String = ic::fenetres::Evenement::phrase;
    // La sonde des fils, branchée sur le journal de PowerPeek.
    let _: fn(&'static str, Option<Box<dyn Fn() + Send + Sync>>) -> ic::sonde::Inscription =
        ic::sonde::inscrire;
    let _: fn() = ic::sonde::battement;
    let _: fn(&'static str) = ic::sonde::etape;
    let _: fn(fn(String)) = ic::sonde::brancher_le_journal;
    let _: fn(ic::sonde::Delais) = ic::sonde::regler;
}

/// PowerPeek prend egui en direct (ses pages propres, ses dessins) : la version d'egui fait
/// partie de l'API de la bibliothèque. Un changement de version d'egui (ou d'eframe) se
/// traite comme un changement d'API : écrit dans `MIGRATION.md`, avec la migration de chaque
/// logiciel, et ce garde mis à jour en même temps.
#[test]
fn la_version_d_egui_reste() {
    const ATTENDUE: &str = "0.37.";
    let verrou = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.lock"));
    let lignes: Vec<&str> = verrou.lines().collect();
    for nom in ["egui", "eframe"] {
        let entete = format!("name = \"{nom}\"");
        let versions: Vec<&str> = lignes
            .windows(2)
            .filter(|l| l[0] == entete)
            .filter_map(|l| l[1].strip_prefix("version = \""))
            .map(|v| v.trim_end_matches('"'))
            .collect();
        assert!(!versions.is_empty(), "{nom} introuvable dans Cargo.lock");
        for v in versions {
            assert!(
                v.starts_with(ATTENDUE),
                "{nom} {v} au lieu de {ATTENDUE}x : changement d'egui = changement d'API, à migrer"
            );
        }
    }
}

// -----------------------------------------------------------------------------------
// La boucle du logiciel (façon 2 du bloc J), vue du dehors et sans fenêtre : PowerPeek
// tient sa propre boucle eframe, la fait superviser par la bibliothèque et y ouvre les
// Paramètres. Ici, la boucle est jouée d'avance et l'horloge est inventée.

/// Une boucle de fenêtres jouée d'avance : chaque tour rend le résultat suivant de
/// `tours` ; quand il n'y en a plus, le logiciel se ferme. `clics` : les réponses
/// d'`attendre_un_clic` (faux quand il n'y en a plus).
struct FaussesFenetres {
    tours: std::collections::VecDeque<Result<(), String>>,
    clics: std::collections::VecDeque<bool>,
    recues: Vec<ic::fenetres::Evenement>,
    fin: bool,
}

impl FaussesFenetres {
    fn new(tours: Vec<Result<(), String>>, clics: Vec<bool>) -> Self {
        Self {
            tours: tours.into(),
            clics: clics.into(),
            recues: Vec::new(),
            fin: false,
        }
    }

    fn reprises(&self) -> Vec<(usize, ic::fenetres::Reprise)> {
        self.recues.iter().map(|e| (e.nombre, e.reprise)).collect()
    }
}

impl ic::fenetres::Supervise for FaussesFenetres {
    fn boucle(&mut self) -> Result<(), String> {
        match self.tours.pop_front() {
            Some(r) => r,
            None => {
                self.fin = true;
                Ok(())
            }
        }
    }
    fn perdues(&mut self, e: &ic::fenetres::Evenement) {
        assert!(!e.phrase().is_empty());
        self.recues.push(e.clone());
    }
    fn attendre_un_clic(&mut self) -> bool {
        self.clics.pop_front().unwrap_or(false)
    }
    fn quitter(&self) -> bool {
        self.fin
    }
}

/// C-50 et C-52 vus du dehors : jusqu'à `RECREATIONS_EN_RAFALE` pertes dans `RAFALE`
/// (`ic_coeur::gestes::secours`), les fenêtres sont
/// recréées tout de suite ; la suivante attend le clic suivant ; pas de clic, le logiciel se
/// ferme. Une boucle jamais créée arrête tout ; un échec passager ne compte pas. Les attentes
/// dérivent de ces deux constantes : changer la règle du cœur ne touche pas cet essai.
#[test]
fn la_supervision_vue_du_dehors() {
    use ic::fenetres::{Fin, Perte, Reprise::*, superviser_les_fenetres};
    use ic_coeur::gestes::secours::{RAFALE, RECREATIONS_EN_RAFALE};
    let t0 = std::time::Instant::now();
    // Le nombre de pertes, dans une même rafale, qui fait une rafale.
    let en_rafale = RECREATIONS_EN_RAFALE + 1;

    // Une rafale : l'horloge ne bouge pas.
    let mut f = FaussesFenetres::new(vec![Ok(()); en_rafale], vec![]);
    assert_eq!(superviser_les_fenetres(&mut f, || t0), Fin::Quitter);
    let attendues: Vec<_> = (1..=en_rafale)
        .map(|i| {
            (
                i,
                if i <= RECREATIONS_EN_RAFALE {
                    Maintenant
                } else {
                    AuClicSuivant
                },
            )
        })
        .collect();
    assert_eq!(f.reprises(), attendues);
    assert!(f.recues.iter().all(|e| e.perte == Perte::Fermee));

    // Les mêmes pertes, une par rafale et une seconde : jamais de rafale.
    let heure = std::cell::Cell::new(t0);
    let horloge = || {
        let t = heure.get();
        heure.set(t + RAFALE + std::time::Duration::from_secs(1));
        t
    };
    let mut f = FaussesFenetres::new(vec![Ok(()); en_rafale + 1], vec![]);
    assert_eq!(superviser_les_fenetres(&mut f, horloge), Fin::Quitter);
    assert_eq!(f.reprises(), vec![(1, Maintenant); en_rafale + 1]);

    // Rien n'a jamais marché : le menu de Windows pour de bon, sans perte annoncée.
    let mut f = FaussesFenetres::new(vec![Err("pas d'OpenGL".into())], vec![]);
    assert_eq!(
        superviser_les_fenetres(&mut f, || t0),
        Fin::Impossible("pas d'OpenGL".into())
    );
    assert!(f.recues.is_empty());

    // Un échec passager après un premier tour : nouvel essai au clic suivant, sans
    // compter une perte de plus ; puis le logiciel se ferme pendant un tour.
    let mut f = FaussesFenetres::new(vec![Ok(()), Err("écrans en veille".into())], vec![true]);
    assert_eq!(superviser_les_fenetres(&mut f, || t0), Fin::Quitter);
    assert_eq!(f.reprises(), [(1, Maintenant), (1, AuClicSuivant)]);
    assert_eq!(f.recues[1].perte, Perte::Echec("écrans en veille".into()));
}

/// C-47 vu du dehors : les Paramètres s'ouvrent parmi les fenêtres de la boucle du
/// logiciel, une seule fois ; redemandés, ils changent de page. Aucune boucle egui ne
/// tourne : rien n'est dessiné, aucune fenêtre n'apparaît.
#[test]
fn les_parametres_s_ouvrent_dans_la_boucle_sans_fenetre() {
    use ic::parametres::fenetre::{PageVoulue, ouvrir_dans_boucle};
    let autres = ic::autres_fenetres::AutresFenetres::default();
    let reglages: std::sync::Arc<dyn ic::Reglages> = std::sync::Arc::new(Imite(super::identite()));
    let voulue = PageVoulue::default();

    ouvrir_dans_boucle(&autres, &reglages, &voulue, Some("general".into()));
    assert_eq!(autres.cles(), [ic::parametres::CLE_FENETRE]);
    assert!(autres.ouverte(ic::parametres::CLE_FENETRE));
    assert_eq!(*voulue.lock().unwrap(), None);

    ouvrir_dans_boucle(&autres, &reglages, &voulue, Some("apparence".into()));
    assert_eq!(autres.cles().len(), 1);
    assert_eq!(voulue.lock().unwrap().as_deref(), Some("apparence"));
}
