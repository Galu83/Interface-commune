//! Les Paramètres : leur fenêtre, leurs pages et leur modèle.

/// `interface_commune::parametres`.
mod parametres {
    use interface_commune as ic;
    use std::time::{Duration, Instant};

    #[test]
    fn les_fonctions_restent_1() {
        let _: fn(&dyn ic::Reglages, bool) -> egui::IconData = ic::parametres::fenetre::icone_fenetre;
        let _: fn(&dyn ic::Reglages, bool) -> ic::autres_fenetres::Ouverture =
            ic::parametres::fenetre::ouverture;
        let _: fn(
            std::sync::Arc<dyn ic::Reglages>,
            ic::parametres::fenetre::PageVoulue,
            Option<&str>,
        ) -> ic::parametres::fenetre::ContenuParametres = ic::parametres::fenetre::ContenuParametres::new;
        let _: fn(&dyn ic::Reglages) -> Option<isize> = ic::parametres::fenetre::fenetre_parametres;
        let _: fn(&dyn ic::Reglages, Option<&std::path::Path>, &str) -> Option<std::path::PathBuf> =
            ic::parametres::fenetre::choisir_dossier;
        let _: fn(
            &ic::autres_fenetres::AutresFenetres,
            &std::sync::Arc<dyn ic::Reglages>,
            &ic::parametres::fenetre::PageVoulue,
            Option<String>,
        ) = ic::parametres::fenetre::ouvrir_dans_boucle;
        let _: fn(&std::sync::Arc<ic::fenetres::Liens>, &std::sync::Arc<dyn ic::Logiciel>, Option<String>) =
            ic::parametres::fenetre::ouvrir_dans;
        let _: fn(
            std::sync::Arc<dyn ic::Reglages>,
            Option<std::sync::Arc<ic::fenetres::Liens>>,
            Option<String>,
            egui::FontDefinitions,
        ) -> Result<(), String> = ic::parametres::fenetre::ouvrir_seuls;
        let _: fn(&str, &str, char) -> ic::Page = ic::parametres::modele::Page::new;
        let _: fn(ic::parametres::modele::Page, &[&str]) -> ic::Page =
            ic::parametres::modele::Page::avec_mots;
        let _: fn(&ic::Textes) -> [ic::Page; 3] = ic::parametres::modele::pages_communes;
        let _: fn(&ic::Textes) -> ic::Page = ic::parametres::modele::page_accueil;
        let _: fn(&ic::Textes, bool, &[ic::Page]) -> Vec<ic::Page> = ic::parametres::modele::navigation;
        let _: fn(&[ic::Page], Option<&str>) -> usize = ic::parametres::modele::rang_de_page;
        let _: fn(&str) -> String = ic::parametres::modele::simplifier;
        let _: fn(&[ic::Page], &str) -> Vec<usize> = ic::parametres::modele::chercher;
        let _: fn(&str, &str, &[&str]) -> bool = ic::parametres::modele::section_trouvee;
    }

    #[test]
    fn les_fonctions_restent_2() {
        let _: fn(&mut ic::parametres::modele::Annulation, &str, &str, ic::Valeur, &ic::Valeur, Instant) =
            ic::parametres::modele::Annulation::changer;
        let _: fn(&mut ic::parametres::modele::Annulation, &str, ic::Instantane, Instant) =
            ic::parametres::modele::Annulation::changer_brouillon;
        let _: fn(&mut ic::parametres::modele::Annulation, Instant) -> Option<ic::Instantane> =
            ic::parametres::modele::Annulation::annuler_brouillon;
        let _: fn(
            &mut ic::parametres::modele::Annulation,
            &str,
            Vec<ic::parametres::modele::Changement>,
            Instant,
        ) = ic::parametres::modele::Annulation::changer_groupe;
        let _: fn(
            &ic::parametres::modele::Annulation,
            Instant,
        ) -> Option<&ic::parametres::modele::Annulable> = ic::parametres::modele::Annulation::a_annuler;
        let _: fn(&ic::parametres::modele::Annulation, Instant) -> Option<Duration> =
            ic::parametres::modele::Annulation::reste;
        let _: fn(&mut ic::parametres::modele::Annulation, Instant) -> Vec<(String, ic::Valeur)> =
            ic::parametres::modele::Annulation::annuler;
        let _: fn(&mut ic::parametres::modele::Annulation) = ic::parametres::modele::Annulation::oublier;
        let _: fn(&ic::parametres::modele::Retour) -> bool = ic::parametres::modele::Retour::est_vide;
        let _: fn(&mut ic::parametres::modele::Confirmation, &str, &str, ic::Valeur, &ic::Valeur, Instant) =
            ic::parametres::modele::Confirmation::changer;
        let _: fn(
            &mut ic::parametres::modele::Confirmation,
            &str,
            Vec<ic::parametres::modele::Changement>,
            Instant,
        ) = ic::parametres::modele::Confirmation::changer_groupe;
        let _: fn(&mut ic::parametres::modele::Confirmation, &str, ic::Instantane, Instant) =
            ic::parametres::modele::Confirmation::changer_brouillon;
        let _: fn(
            &ic::parametres::modele::Confirmation,
            Instant,
        ) -> Option<&ic::parametres::modele::AConfirmer> = ic::parametres::modele::Confirmation::en_attente;
        let _: fn(&ic::parametres::modele::Confirmation, Instant) -> Option<Duration> =
            ic::parametres::modele::Confirmation::reste;
        let _: fn(&ic::parametres::modele::Confirmation, Instant) -> Option<u64> =
            ic::parametres::modele::Confirmation::secondes;
        let _: fn(&ic::parametres::modele::Confirmation, Instant) -> Option<Duration> =
            ic::parametres::modele::Confirmation::prochain_changement;
        let _: fn(&mut ic::parametres::modele::Confirmation, Instant) -> bool =
            ic::parametres::modele::Confirmation::conserver;
        let _: fn(&mut ic::parametres::modele::Confirmation) -> ic::parametres::modele::Retour =
            ic::parametres::modele::Confirmation::revenir;
    }

    #[test]
    fn les_fonctions_restent_3() {
        let _: fn(
            &mut ic::parametres::modele::Confirmation,
            Instant,
        ) -> Option<ic::parametres::modele::Retour> = ic::parametres::modele::Confirmation::echu;
        let _: for<'a> fn(&'a ic::parametres::Contexte<'static>) -> &'a str =
            ic::parametres::Contexte::recherche;
        let _: fn(
            &mut ic::parametres::Contexte<'static>,
            &mut egui::Ui,
            &str,
            &str,
            &[&str],
            fn(&mut egui::Ui, &mut ic::parametres::Contexte<'_>),
        ) = ic::parametres::Contexte::section_repliable;
        let _: fn(
            &mut ic::parametres::Contexte<'static>,
            &mut egui::Ui,
            char,
            &str,
            &str,
            &[&str],
            fn(&mut egui::Ui, &mut ic::parametres::Contexte<'_>),
        ) = ic::parametres::Contexte::section_repliable_avec_icone;
        let _: fn(&mut ic::parametres::Contexte<'static>, &str) = ic::parametres::Contexte::brouillon_modifie;
        let _: fn(&mut ic::parametres::Contexte<'static>, &str, &str, ic::Valeur, ic::Valeur) =
            ic::parametres::Contexte::changer;
        let _: fn(&mut ic::parametres::Contexte<'static>, &str, Vec<ic::parametres::modele::Changement>) =
            ic::parametres::Contexte::changer_groupe;
        let _: fn(&mut ic::parametres::Contexte<'static>, &str, &str, ic::Valeur, ic::Valeur) =
            ic::parametres::Contexte::changer_a_confirmer;
        let _: fn(&mut ic::parametres::Contexte<'static>, &str, Vec<ic::parametres::modele::Changement>) =
            ic::parametres::Contexte::changer_groupe_a_confirmer;
        let _: fn(&mut ic::parametres::Contexte<'static>, &str) =
            ic::parametres::Contexte::brouillon_a_confirmer;
        let _: fn(&mut ic::parametres::Contexte<'static>, &str) =
            ic::parametres::Contexte::redemarrage_necessaire;
        let _: fn(&mut ic::parametres::Contexte<'static>, Option<&str>) =
            ic::parametres::Contexte::ouvrir_sous_page;
    }

    #[test]
    fn les_fonctions_restent_4() {
        let _: fn(&mut ic::parametres::Contexte<'static>, &str) = ic::parametres::Contexte::aller_a;
        let _: fn(&dyn ic::Reglages, Option<&str>) -> ic::parametres::Parametres =
            ic::parametres::Parametres::new;
        let _: fn(&mut ic::parametres::Parametres, &str) = ic::parametres::Parametres::aller_a;
        let _: fn(&mut ic::parametres::Parametres, &str, &str) =
            ic::parametres::Parametres::aller_a_par_recherche;
        let _: fn(&ic::parametres::Parametres) -> &str = ic::parametres::Parametres::cle;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages, &str, &str, ic::Valeur, ic::Valeur) =
            ic::parametres::Parametres::changer;
        let _: fn(
            &mut ic::parametres::Parametres,
            &dyn ic::Reglages,
            &str,
            Vec<ic::parametres::modele::Changement>,
        ) = ic::parametres::Parametres::changer_groupe;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages, &str, &str, ic::Valeur, ic::Valeur) =
            ic::parametres::Parametres::changer_a_confirmer;
        let _: fn(
            &mut ic::parametres::Parametres,
            &dyn ic::Reglages,
            &str,
            Vec<ic::parametres::modele::Changement>,
        ) = ic::parametres::Parametres::changer_groupe_a_confirmer;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages, &str, ic::Instantane) =
            ic::parametres::Parametres::brouillon_a_confirmer;
        let _: fn(&mut ic::parametres::Parametres) = ic::parametres::Parametres::conserver;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages) = ic::parametres::Parametres::revenir;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages) -> bool =
            ic::parametres::Parametres::tic;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages, Instant) -> bool =
            ic::parametres::Parametres::tic_a;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages) = ic::parametres::Parametres::fermer;
        let _: fn(&dyn ic::Reglages) -> String = ic::parametres::Parametres::titre_fenetre;
        let _: fn(&mut ic::parametres::Parametres, &dyn ic::Reglages) = ic::parametres::Parametres::suivre;
        let _: fn(&ic::parametres::Parametres, &egui::Ui, &dyn ic::Reglages) -> f32 =
            ic::parametres::Parametres::largeur_navigation;
        let _: fn(&mut ic::parametres::Parametres, &mut egui::Ui, &ic::Palette, &dyn ic::Reglages) =
            ic::parametres::Parametres::dessiner;
        let _: fn(&ic::EtatMiseAJour, &ic::Textes) -> (char, ic::parametres::TonMiseAJour, String) =
            ic::parametres::presentation_mise_a_jour;
        let _: fn(&ic::EtatMiseAJour, &str, Option<&str>, &ic::Textes) -> String =
            ic::parametres::ligne_grise_mise_a_jour;
    }

    #[test]
    fn les_fonctions_restent_5() {
        let _: fn(&ic::EtatMiseAJour, &ic::Palette, &ic::Textes) -> (char, ic::Rgb, String) =
            ic::parametres::texte_mise_a_jour;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [&str; 5] = [
            ic::parametres::modele::ACCUEIL,
            ic::parametres::modele::GENERAL,
            ic::parametres::modele::MISE_A_JOUR,
            ic::parametres::modele::A_PROPOS,
            ic::parametres::CLE_FENETRE,
        ];
        let _: usize = ic::parametres::modele::PAGES_POUR_RECHERCHE;
        let _: [Duration; 2] = [
            ic::parametres::modele::DUREE_ANNULER,
            ic::parametres::modele::DUREE_CONSERVER,
        ];
        let _: [f32; 7] = [
            ic::parametres::ESPACE_COMMUNES,
            ic::parametres::LARGEUR_NAVIGATION_MAX,
            ic::parametres::LARGEUR_NAVIGATION_MIN,
            ic::parametres::LIGNE_NAVIGATION,
            ic::parametres::RAYON_ALERTE,
            ic::parametres::TAILLE_LOGO,
            ic::parametres::TAILLE_NOM,
        ];
        let _: [[f32; 2]; 2] = [ic::parametres::TAILLE, ic::parametres::TAILLE_MIN];
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::parametres::modele::Page| {
            let ic::parametres::modele::Page {
                cle,
                titre,
                icone,
                mots,
            } = v;
            let _: (&String, &String, &char, &Vec<String>) = (cle, titre, icone, mots);
        };
        let _ = |v: &ic::parametres::modele::Annulable| {
            let ic::parametres::modele::Annulable {
                cle,
                titre,
                avant,
                autres,
                instantane,
                ..
            } = v;
            let _: (
                &String,
                &String,
                &ic::Valeur,
                &Vec<(String, ic::Valeur)>,
                &Option<ic::Instantane>,
            ) = (cle, titre, avant, autres, instantane);
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::parametres::modele::AConfirmer| {
            let ic::parametres::modele::AConfirmer {
                titre,
                valeurs,
                brouillon,
                ..
            } = v;
            let _: (&String, &Vec<(String, ic::Valeur)>, &Option<ic::Instantane>) =
                (titre, valeurs, brouillon);
        };
        let _ = |v: &ic::parametres::modele::Retour| {
            let ic::parametres::modele::Retour { valeurs, brouillon } = v;
            let _: (&Vec<(String, ic::Valeur)>, &Option<ic::Instantane>) = (valeurs, brouillon);
        };
        let _ = |v: &ic::parametres::Contexte<'_>| {
            let ic::parametres::Contexte {
                palette,
                textes,
                sous_page,
                ..
            } = v;
            let _: (&&ic::Palette, &&ic::Textes, &Option<String>) = (palette, textes, sous_page);
        };
    }

    #[test]
    fn les_champs_restent_3() {
        let _ = |v: &ic::parametres::Parametres| {
            let ic::parametres::Parametres {
                pages,
                page,
                sous_page,
                recherche,
                annulation,
                confirmation,
                redemarrage,
                confirmer_retablir,
                confirmer_effacer,
                ..
            } = v;
            let _: (
                &Vec<ic::Page>,
                &usize,
                &Option<String>,
                &String,
                &ic::parametres::modele::Annulation,
                &ic::parametres::modele::Confirmation,
                &Option<String>,
                &bool,
                &bool,
            ) = (
                pages,
                page,
                sous_page,
                recherche,
                annulation,
                confirmation,
                redemarrage,
                confirmer_retablir,
                confirmer_effacer,
            );
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::parametres::modele::Valeur as E;
            let _ = |e: ic::parametres::modele::Valeur| match e {
                E::Booleen(a0) => {
                    let _: bool = a0;
                }
                E::Nombre(a0) => {
                    let _: f64 = a0;
                }
                E::Texte(a0) => {
                    let _: String = a0;
                }
            };
        }
        {
            use ic::parametres::TonMiseAJour as E;
            let _ = |e: ic::parametres::TonMiseAJour| match e {
                E::Neutre | E::Bon | E::Occupe | E::Accent | E::Probleme => {}
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(&ic::parametres::fenetre::PageVoulue) -> &std::sync::Arc<std::sync::Mutex<Option<String>>> =
            |x| x;
        let _: fn(&ic::parametres::modele::Changement) -> &(String, ic::Valeur, ic::Valeur) = |x| x;
    }
}
