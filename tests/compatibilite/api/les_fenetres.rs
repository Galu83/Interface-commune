//! Les fenêtres : leur boucle, les autres fenêtres, « Signaler ».

/// `interface_commune::autres_fenetres`.
mod autres_fenetres {
    use interface_commune as ic;
    use std::time::Duration;

    #[test]
    fn les_fonctions_restent_1() {
        let _: fn(&str, [f32; 2]) -> ic::autres_fenetres::Ouverture = ic::autres_fenetres::Ouverture::new;
        let _: fn(ic::autres_fenetres::Ouverture, [f32; 2]) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::taille_min;
        let _: fn(ic::autres_fenetres::Ouverture) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::fixe;
        let _: fn(ic::autres_fenetres::Ouverture, egui::IconData) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::icone;
        let _: fn(
            ic::autres_fenetres::Ouverture,
            Option<ic::place::Place>,
        ) -> ic::autres_fenetres::Ouverture = ic::autres_fenetres::Ouverture::place;
        let _: fn(ic::autres_fenetres::Ouverture) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::toujours_devant;
        let _: fn(ic::autres_fenetres::Ouverture) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::hors_barre_des_taches;
        let _: fn(ic::autres_fenetres::Ouverture) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::sans_cadre;
        let _: fn(ic::autres_fenetres::Ouverture) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::sans_focus;
        let _: fn(ic::autres_fenetres::Ouverture, Option<[i32; 2]>) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::loin_de;
        let _: fn(ic::autres_fenetres::Ouverture) -> ic::autres_fenetres::Ouverture =
            ic::autres_fenetres::Ouverture::pose_par_le_contenu;
        let _: fn(&ic::autres_fenetres::Ouverture) -> egui::ViewportBuilder =
            ic::autres_fenetres::Ouverture::constructeur;
        let _: fn(&ic::autres_fenetres::Ouverture, &ic::autres_fenetres::Ouverture) -> bool =
            ic::autres_fenetres::Ouverture::meme_forme;
        let _: fn(&'static ic::Palette, Option<isize>, u32, bool) -> ic::autres_fenetres::Cadre<'static> =
            ic::autres_fenetres::Cadre::new;
        let _: fn(&ic::autres_fenetres::Cadre<'static>) -> bool =
            ic::autres_fenetres::Cadre::fermeture_demandee;
        let _: for<'a> fn(&'a ic::autres_fenetres::Cadre<'static>) -> Option<&'a str> =
            ic::autres_fenetres::Cadre::titre_demande;
        let _: fn(&mut ic::autres_fenetres::Cadre<'static>) = ic::autres_fenetres::Cadre::fermer;
        let _: fn(&mut ic::autres_fenetres::Cadre<'static>, &str) = ic::autres_fenetres::Cadre::titre;
        let _: fn(bool, Option<Duration>) -> Option<Duration> =
            ic::autres_fenetres::attente_apres_destruction;
    }

    #[test]
    fn les_fonctions_restent_2() {
        let _: fn() = ic::autres_fenetres::affichage_change;
        let _: fn() -> Option<Duration> = ic::autres_fenetres::depuis_le_changement;
        let _: fn(Option<Duration>, Option<Duration>, Option<Duration>) -> Option<Duration> =
            ic::autres_fenetres::attente_avant_creation;
        let _: fn(bool) = ic::autres_fenetres::garder_cachees;
        let _: fn(&ic::autres_fenetres::AutresFenetres, Option<egui::Context>) =
            ic::autres_fenetres::AutresFenetres::lier;
        let _: fn(&ic::autres_fenetres::AutresFenetres) = ic::autres_fenetres::AutresFenetres::reveiller;
        let _: fn(
            &ic::autres_fenetres::AutresFenetres,
            &str,
            ic::autres_fenetres::Ouverture,
            Box<dyn ic::autres_fenetres::Contenu>,
        ) -> bool = ic::autres_fenetres::AutresFenetres::ouvrir_boite;
        let _: fn(&ic::autres_fenetres::AutresFenetres, &str) = ic::autres_fenetres::AutresFenetres::fermer;
        let _: fn(&ic::autres_fenetres::AutresFenetres) = ic::autres_fenetres::AutresFenetres::tout_fermer;
        let _: fn(&ic::autres_fenetres::AutresFenetres, &str) -> bool =
            ic::autres_fenetres::AutresFenetres::ouverte;
        let _: fn(&ic::autres_fenetres::AutresFenetres) -> Vec<String> =
            ic::autres_fenetres::AutresFenetres::cles;
        let _: fn(&ic::autres_fenetres::AutresFenetres, &str) = ic::autres_fenetres::AutresFenetres::devant;
        let _: fn(&ic::autres_fenetres::AutresFenetres) = ic::autres_fenetres::AutresFenetres::redessiner;
        let _: fn(&ic::autres_fenetres::AutresFenetres) -> bool =
            ic::autres_fenetres::AutresFenetres::a_faire;
        let _: fn(&ic::autres_fenetres::AutresFenetres) -> Option<Duration> =
            ic::autres_fenetres::AutresFenetres::prochaine_image;
        let _: fn(&ic::autres_fenetres::AutresFenetres, Duration) =
            ic::autres_fenetres::AutresFenetres::reveiller_dans;
        let _: fn(&ic::autres_fenetres::AutresFenetres, &egui::Context, &ic::Palette) =
            ic::autres_fenetres::AutresFenetres::montrer;
        let _: fn(&ic::autres_fenetres::AutresFenetres) -> usize =
            ic::autres_fenetres::AutresFenetres::gardees;
        let _: fn(&str) -> egui::ViewportId = ic::autres_fenetres::id_de;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [u32; 2] = [
            ic::autres_fenetres::CREATIONS_MAX,
            ic::autres_fenetres::IMAGES_CACHEES,
        ];
        let _: usize = ic::autres_fenetres::GARAGE_MAX;
        let _: [Duration; 3] = [
            ic::autres_fenetres::REPRISE,
            ic::autres_fenetres::DESTRUCTION_MAX,
            ic::autres_fenetres::APRES_DESTRUCTION,
        ];
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::autres_fenetres::Ouverture| {
            let ic::autres_fenetres::Ouverture {
                titre,
                taille,
                taille_min,
                redimensionnable,
                icone,
                place,
                toujours_devant,
                barre_des_taches,
                cadre,
                focus,
                centree,
                loin_de,
            } = v;
            let _: (
                &String,
                &[f32; 2],
                &Option<[f32; 2]>,
                &bool,
                &Option<std::sync::Arc<egui::IconData>>,
                &Option<ic::place::Place>,
                &bool,
                &bool,
                &bool,
                &bool,
                &bool,
                &Option<[i32; 2]>,
            ) = (
                titre,
                taille,
                taille_min,
                redimensionnable,
                icone,
                place,
                toujours_devant,
                barre_des_taches,
                cadre,
                focus,
                centree,
                loin_de,
            );
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::autres_fenetres::Cadre<'_>| {
            let ic::autres_fenetres::Cadre {
                palette,
                hwnd,
                image,
                montree,
                ..
            } = v;
            let _: (&&ic::Palette, &Option<isize>, &u32, &bool) = (palette, hwnd, image, montree);
        };
    }
}

/// `interface_commune::fenetres`.
mod fenetres {
    use interface_commune as ic;
    use std::time::{Duration, Instant};

    #[test]
    fn les_fonctions_restent_1() {
        let _: fn(ic::fenetres::Ouvert, ic::theme::Surface, bool) -> ic::fenetres::Clic =
            ic::fenetres::decider_le_clic;
        let _: fn(
            &ic::fenetres::Liens,
            &ic::fenetres::Demandes,
            ic::theme::Surface,
            ic::place::Rect,
            Option<[i32; 2]>,
            Instant,
        ) -> ic::fenetres::Aiguillage = ic::fenetres::envoyer_le_clic;
        let _: fn(
            &ic::fenetres::Liens,
            &ic::fenetres::Demandes,
            ic::place::Rect,
            Option<String>,
            Instant,
        ) -> ic::fenetres::Aiguillage = ic::fenetres::ouvrir_le_volet;
        let _: fn(&ic::fenetres::Liens) -> ic::fenetres::Ouvert = ic::fenetres::Liens::ouvert;
        let _: fn(&ic::fenetres::Liens, ic::fenetres::Ouvert) = ic::fenetres::Liens::mettre;
        let _: fn(&ic::fenetres::Liens, Option<String>) = ic::fenetres::Liens::poser_alerte;
        let _: fn(&ic::fenetres::Liens) -> Option<String> = ic::fenetres::Liens::prendre_alerte;
        let _: fn(&ic::fenetres::Liens, Option<ic::fenetres::Demande>) = ic::fenetres::Liens::poser_en_cours;
        let _: fn(&ic::fenetres::Liens) -> Option<ic::fenetres::Demande> =
            ic::fenetres::Liens::prendre_en_cours;
        let _: fn(&ic::fenetres::Liens, ic::theme::Surface) -> bool = ic::fenetres::Liens::juste_fermee;
        let _: fn(&ic::fenetres::Liens) = ic::fenetres::Liens::redessiner;
        let _: fn(&ic::fenetres::Liens) = ic::fenetres::Liens::fermer_la_fenetre;
        let _: fn(&ic::fenetres::Liens) = ic::fenetres::Liens::mettre_devant;
        let _: fn(&ic::fenetres::Liens, &ic::fenetres::Demandes, Option<String>) =
            ic::fenetres::Liens::montrer_page;
        let _: fn(&ic::fenetres::Liens) = ic::fenetres::Liens::tout_fermer;
        let _: fn(&mut ic::fenetres::NonLues, Instant) = ic::fenetres::NonLues::envoyee;
        let _: fn(&mut ic::fenetres::NonLues) = ic::fenetres::NonLues::lue;
        let _: fn(&ic::fenetres::NonLues, Instant) -> Option<Duration> = ic::fenetres::NonLues::attente;
        let _: fn(&mut ic::fenetres::NonLues, Instant) -> Option<(Duration, usize)> =
            ic::fenetres::NonLues::oubliee;
        let _: fn(Duration, usize, Option<(bool, &str)>) -> String = ic::fenetres::phrase_demande_oubliee;
        let _: fn(
            &ic::fenetres::Demandes,
            ic::fenetres::Demande,
        ) -> Result<(), std::sync::mpsc::SendError<ic::fenetres::Demande>> = ic::fenetres::Demandes::send;
        let _: fn(&ic::fenetres::Reception) -> Result<Option<ic::fenetres::Demande>, ()> =
            ic::fenetres::Reception::prendre;
    }

    #[test]
    fn les_fonctions_restent_2() {
        let _: fn(&ic::fenetres::Reception) -> Option<Duration> = ic::fenetres::Reception::attente;
        let _: fn(&ic::fenetres::Reception, isize) = ic::fenetres::Reception::racine;
        let _: fn(&ic::fenetres::Reception, Option<egui::Context>) = ic::fenetres::Reception::lecteur;
        let _: fn(&ic::fenetres::Reception) -> Option<ic::fenetres::Demande> =
            ic::fenetres::Reception::recevoir;
        let _: fn(&std::sync::Arc<ic::fenetres::Liens>) -> ic::sonde::Inscription =
            ic::fenetres::inscrire_le_fil_des_fenetres;
        let _: fn() -> (ic::fenetres::Demandes, ic::fenetres::Reception) = ic::fenetres::canal;
        let _: fn(&mut ic::fenetres::Pertes, Instant) -> usize = ic::fenetres::Pertes::compter;
        let _: fn(usize) -> bool = ic::fenetres::Pertes::en_rafale;
        let _: fn(&ic::fenetres::Evenement) -> String = ic::fenetres::Evenement::phrase;
        let _: fn(&(dyn std::any::Any + Send)) -> String = ic::fenetres::cause_de_panique;
        let _: fn(std::sync::Arc<ic::fenetres::Liens>, fn(String)) -> ic::fenetres::GardeDuFil =
            ic::fenetres::GardeDuFil::new;
        let _: fn(&ic::fenetres::Garde) -> bool = ic::fenetres::Garde::levee;
        let _: fn([i32; 2], ic::place::Rect) -> bool = ic::fenetres::est_dehors;
        let _: fn([i32; 2], ic::place::Rect, Duration) -> bool = ic::fenetres::fermer_sur_appui;
        let _: fn(&mut ic::fenetres::Appuis, bool) -> bool = ic::fenetres::Appuis::nouvel_appui;
        let _: fn(&ic::fenetres::Demande, Option<ic::theme::Surface>) -> ic::fenetres::Suite =
            ic::fenetres::suite;
        let _: fn(bool, bool) -> ic::fenetres::DejaMontree = ic::fenetres::deja_montree;
        let _: fn(ic::theme::Surface) -> &'static str = ic::fenetres::nom_de;
        let _: fn(ic::theme::Surface, ic::fenetres::DejaMontree, Duration) -> String =
            ic::fenetres::phrase_deja_montree;
        let _: fn(ic::theme::Surface, u8, Duration) -> String = ic::fenetres::phrase_ouverture_annulee;
        let _: fn(Duration) -> String = ic::fenetres::phrase_lue_en_retard;
        let _: fn(Duration) -> String = ic::fenetres::phrase_pas_lues_a_la_sortie;
        let _: fn(&ic::fenetres::Mesure) -> Duration = ic::fenetres::Mesure::total;
        let _: fn(&ic::fenetres::Mesure, bool) -> bool = ic::fenetres::Mesure::a_noter;
        let _: fn(&ic::fenetres::Mesure, ic::theme::Surface, bool) -> String = ic::fenetres::Mesure::phrase;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [Duration; 6] = [
            ic::fenetres::DEMANDE_OUBLIEE,
            ic::fenetres::RAFALE,
            ic::fenetres::ANTI_REBOND,
            ic::fenetres::LENTE,
            ic::fenetres::GARDE,
            ic::fenetres::GARDE_MAX,
        ];
        let _: usize = ic::fenetres::RECREATIONS_EN_RAFALE;
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::fenetres::Liens| {
            let ic::fenetres::Liens {
                fenetre,
                egui_impossible,
                contexte,
                ferme_a,
                surface_prete,
                quitter,
                fermer,
                page_voulue,
                autres,
                alerte_voulue,
                ..
            } = v;
            let _: (
                &std::sync::atomic::AtomicIsize,
                &std::sync::atomic::AtomicBool,
                &std::sync::Mutex<Option<egui::Context>>,
                &std::sync::Mutex<Option<(Instant, ic::theme::Surface)>>,
                &std::sync::atomic::AtomicIsize,
                &std::sync::atomic::AtomicBool,
                &std::sync::atomic::AtomicBool,
                &std::sync::Arc<std::sync::Mutex<Option<String>>>,
                &ic::autres_fenetres::AutresFenetres,
                &std::sync::Mutex<Option<String>>,
            ) = (
                fenetre,
                egui_impossible,
                contexte,
                ferme_a,
                surface_prete,
                quitter,
                fermer,
                page_voulue,
                autres,
                alerte_voulue,
            );
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::fenetres::Evenement| {
            let ic::fenetres::Evenement {
                perte,
                nombre,
                reprise,
            } = v;
            let _: (&ic::fenetres::Perte, &usize, &ic::fenetres::Reprise) = (perte, nombre, reprise);
        };
        let _ = |v: &ic::fenetres::Mesure| {
            let ic::fenetres::Mesure {
                attente,
                mise_en_place,
                images,
            } = v;
            let _: (&Duration, &Duration, &u8) = (attente, mise_en_place, images);
        };
    }

    #[test]
    fn les_variantes_restent_1() {
        {
            use ic::fenetres::Demande as E;
            let _ = |e: ic::fenetres::Demande| match e {
                E::Quitter => {}
                E::Volet { icone, clic } => {
                    let _: (ic::place::Rect, Instant) = (icone, clic);
                }
                E::Menu { icone, ancre, clic } => {
                    let _: (ic::place::Rect, [i32; 2], Instant) = (icone, ancre, clic);
                }
                E::Parametres(a0) => {
                    let _: Option<String> = a0;
                }
            };
        }
        {
            use ic::fenetres::Ouvert as E;
            let _ = |e: ic::fenetres::Ouvert| match e {
                E::Rien | E::Parametres => {}
                E::Surface(a0) => {
                    let _: ic::theme::Surface = a0;
                }
            };
        }
        {
            use ic::fenetres::Clic as E;
            let _ = |e: ic::fenetres::Clic| match e {
                E::Ouvrir | E::Fermer | E::Ignorer => {}
            };
        }
    }

    #[test]
    fn les_variantes_restent_2() {
        {
            use ic::fenetres::Aiguillage as E;
            let _ = |e: ic::fenetres::Aiguillage| match e {
                E::Rien | E::Envoye | E::Secours => {}
            };
        }
        {
            use ic::fenetres::Perte as E;
            let _ = |e: ic::fenetres::Perte| match e {
                E::Fermee => {}
                E::Panique(a0) => {
                    let _: String = a0;
                }
                E::Echec(a0) => {
                    let _: String = a0;
                }
            };
        }
        {
            use ic::fenetres::Reprise as E;
            let _ = |e: ic::fenetres::Reprise| match e {
                E::Maintenant | E::AuClicSuivant => {}
            };
        }
        {
            use ic::fenetres::Fin as E;
            let _ = |e: ic::fenetres::Fin| match e {
                E::Quitter => {}
                E::Impossible(a0) => {
                    let _: String = a0;
                }
            };
        }
        {
            use ic::fenetres::Suite as E;
            let _ = |e: ic::fenetres::Suite| match e {
                E::Ignorer | E::Parametres | E::Sortir => {}
                E::Montrer(a0) => {
                    let _: ic::theme::Surface = a0;
                }
            };
        }
        {
            use ic::fenetres::DejaMontree as E;
            let _ = |e: ic::fenetres::DejaMontree| match e {
                E::Rien | E::Relancer | E::Rouvrir => {}
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(&ic::fenetres::Reveil) -> &ic::systeme::Reveil = |x| x;
    }
}

/// `interface_commune::presse_papiers`.
mod presse_papiers {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&mut eframe::NativeOptions) = ic::presse_papiers::laisser_les_raccourcis;
        let _: fn(&egui::Context) = ic::presse_papiers::brancher;
    }
}

/// `interface_commune::signaler`.
mod signaler {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&ic::signaler::EtatSignaler) -> ic::signaler::Ecran = ic::signaler::EtatSignaler::ecran;
        let _: fn(&mut ic::signaler::EtatSignaler, &str) = ic::signaler::EtatSignaler::rapport_pret;
        let _: fn(&mut ic::signaler::EtatSignaler, &str) = ic::signaler::EtatSignaler::preparation_ratee;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            &ic::Textes,
            &mut ic::signaler::EtatSignaler,
        ) -> Option<ic::signaler::Geste> = ic::signaler::dessiner;
    }

    #[test]
    fn les_constantes_restent() {
        let _: usize = ic::signaler::DESCRIPTION_MAX;
        let _: &str = ic::signaler::CLE;
        let _: [[f32; 2]; 2] = [ic::signaler::TAILLE, ic::signaler::TAILLE_MIN];
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::signaler::EtatSignaler| {
            let ic::signaler::EtatSignaler {
                description,
                rapport,
                boutons_dessines,
                champ_dessine,
                ..
            } = v;
            let _: (
                &String,
                &String,
                &Vec<(ic::signaler::BoutonSignaler, egui::Rect)>,
                &egui::Rect,
            ) = (description, rapport, boutons_dessines, champ_dessine);
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::signaler::BoutonSignaler as E;
            let _ = |e: ic::signaler::BoutonSignaler| match e {
                E::Continuer | E::Annuler | E::Copier | E::Enregistrer | E::Fermer => {}
            };
        }
        {
            use ic::signaler::Ecran as E;
            let _ = |e: ic::signaler::Ecran| match e {
                E::Description | E::Rapport => {}
            };
        }
        {
            use ic::signaler::Geste as E;
            let _ = |e: ic::signaler::Geste| match e {
                E::Continuer | E::Enregistrer | E::Fermer => {}
                E::Copier(a0) => {
                    let _: String = a0;
                }
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(&ic::signaler::Preparer) -> &(dyn Fn(String) -> Result<String, String> + Send + Sync) =
            |x| x;
    }
}
