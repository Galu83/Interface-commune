//! L'icône près de l'horloge, Windows et la sonde.

/// `interface_commune::clics`.
mod clics {
    use interface_commune as ic;
    use std::time::{Duration, Instant};

    #[test]
    fn les_fonctions_restent() {
        let _: fn(ic::clics::Geste, Option<ic::FenetrePrincipale>) -> ic::clics::Suite = ic::clics::suite;
        let _: fn(&mut ic::clics::Clics, ic::clics::Evenement, Instant, Duration) -> ic::clics::Geste =
            ic::clics::Clics::recevoir;
        let _: fn(isize) -> Option<ic::clics::Evenement> = ic::clics::evenement;
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::clics::Evenement as E;
            let _ = |e: ic::clics::Evenement| match e {
                E::Selection | E::Clavier | E::MenuContextuel | E::DoubleClic | E::Relache => {}
            };
        }
        {
            use ic::clics::Geste as E;
            let _ = |e: ic::clics::Geste| match e {
                E::Rien | E::Volet | E::Menu | E::Ouvrir => {}
            };
        }
        {
            use ic::clics::Suite as E;
            let _ = |e: ic::clics::Suite| match e {
                E::Rien | E::Volet | E::Menu | E::Parametres | E::FenetrePrincipale => {}
            };
        }
    }
}

/// `interface_commune::echelle`.
mod echelle {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(isize) -> bool = ic::echelle::suivre_windows;
    }
}

/// `interface_commune::horloge`.
mod horloge {
    use interface_commune as ic;
    use std::time::Duration;

    #[test]
    fn les_fonctions_restent() {
        let _: fn() = ic::horloge::reglage_dpi;
        let _: fn(&str) -> Result<ic::horloge::Unique, bool> = ic::horloge::instance_unique;
        let _: fn(&str, &ic::horloge::Reveil) -> Result<ic::horloge::Unique, bool> =
            ic::horloge::instance_unique_avec;
        let _: fn(&ic::horloge::Poste, &str, bool, Option<&str>) = ic::horloge::Poste::notifier;
        let _: fn(&ic::horloge::Poste, &str, ic::horloge::Niveau, ic::horloge::AuClic) =
            ic::horloge::Poste::notifier_avec;
        let _: fn(&ic::horloge::Poste, fn(isize)) = ic::horloge::Poste::sur_le_fil_principal;
        let _: fn(&ic::horloge::Poste, &str, bool, &str) = ic::horloge::Poste::notifier_action;
        let _: fn(&ic::horloge::Poste, &str) = ic::horloge::Poste::infobulle;
        let _: fn(&ic::horloge::Poste) = ic::horloge::Poste::redessiner_icone;
        let _: fn(&ic::horloge::Poste) = ic::horloge::Poste::redessiner;
        let _: fn(&ic::horloge::Poste, Option<&str>) = ic::horloge::Poste::ouvrir_volet;
        let _: fn(&ic::horloge::Poste, Option<&str>) = ic::horloge::Poste::ouvrir_parametres;
        let _: fn(&ic::horloge::Poste) = ic::horloge::Poste::quitter;
        let _: fn(&ic::horloge::Poste) -> &std::sync::Arc<ic::fenetres::Liens> = ic::horloge::Poste::liens;
        let _: fn(&ic::horloge::Poste) -> ic::autres_fenetres::AutresFenetres = ic::horloge::Poste::fenetres;
        let _: fn(&str) -> ic::horloge::Horloge = ic::horloge::Horloge::new;
        let _: fn(ic::horloge::Horloge) -> ic::horloge::Horloge = ic::horloge::Horloge::sans_fantome;
        let _: fn(ic::horloge::Horloge, fn(Vec<String>)) -> ic::horloge::Horloge =
            ic::horloge::Horloge::recevoir_arguments;
        let _: fn(
            ic::horloge::Horloge,
            fn(&ic::horloge::MessageWindows) -> Option<isize>,
        ) -> ic::horloge::Horloge = ic::horloge::Horloge::recevoir_messages;
        let _: fn(&ic::horloge::Horloge) -> ic::horloge::Poste = ic::horloge::Horloge::poste;
        let _: fn(
            ic::horloge::Horloge,
            std::sync::Arc<dyn ic::Logiciel>,
            Option<Option<String>>,
        ) -> Result<(), String> = ic::horloge::Horloge::lancer;
        let _: fn(
            std::sync::Arc<dyn ic::Logiciel>,
            std::sync::Arc<ic::fenetres::Liens>,
            ic::fenetres::Reception,
            ic::horloge::Secours,
        ) -> Result<std::thread::JoinHandle<()>, String> = ic::horloge::lancer_le_fil_des_fenetres;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [Duration; 2] = [ic::horloge::DELAI_ICONE, ic::horloge::ATTENTE_FERMETURE];
        let _: [usize; 2] = [ic::horloge::ARGUMENTS_MAX, ic::horloge::ARGUMENTS_OCTETS_MAX];
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::horloge::MessageWindows| {
            let ic::horloge::MessageWindows {
                fenetre,
                message,
                wparam,
                lparam,
            } = v;
            let _: (&isize, &u32, &usize, &isize) = (fenetre, message, wparam, lparam);
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::horloge::Reveil as E;
            let _ = |e: ic::horloge::Reveil| match e {
                E::Parametres | E::Rien => {}
                E::Arguments(a0) => {
                    let _: Vec<String> = a0;
                }
            };
        }
        {
            use ic::horloge::Niveau as E;
            let _ = |e: ic::horloge::Niveau| match e {
                E::Information | E::Avertissement | E::Erreur => {}
            };
        }
        {
            use ic::horloge::AuClic as E;
            let _ = |e: ic::horloge::AuClic| match e {
                E::Parametres(a0) => {
                    let _: Option<String> = a0;
                }
                E::Action(a0) => {
                    let _: String = a0;
                }
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(&ic::horloge::Recepteur) -> &Box<dyn FnMut(&ic::horloge::MessageWindows) -> Option<isize>> =
            |x| x;
        let _: fn(&ic::horloge::RecepteurArguments) -> &Box<dyn FnMut(Vec<String>)> = |x| x;
        let _: fn(&ic::horloge::Secours) -> &Box<dyn FnMut(&ic::fenetres::Demande) + Send> = |x| x;
    }
}

/// `interface_commune::sonde`.
mod sonde {
    use interface_commune as ic;
    use std::time::Duration;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(ic::sonde::Delais) = ic::sonde::regler;
        let _: fn(fn(String)) = ic::sonde::brancher_le_journal;
        let _: fn(&'static str) = ic::sonde::clic;
        let _: fn(&'static str, Option<Box<dyn Fn() + Send + Sync>>) -> ic::sonde::Inscription =
            ic::sonde::inscrire;
        let _: fn() = ic::sonde::battement;
        let _: fn() = ic::sonde::au_repos;
        let _: fn(&str) -> Option<bool> = ic::sonde::fil_au_repos;
        let _: fn(&'static str) = ic::sonde::etape;
        let _: fn(&'static str) -> ic::sonde::Imbriquee = ic::sonde::imbriquee;
        let _: fn() = ic::sonde::retenir_les_paniques;
        let _: fn() -> Option<String> = ic::sonde::lieu_de_la_derniere_panique;
        let _: fn() -> Option<&'static str> = ic::sonde::etape_du_fil;
        let _: fn(Duration) -> ic::sonde::Surveillance = ic::sonde::Surveillance::new;
        let _: fn(Duration, Duration) -> ic::sonde::Surveillance = ic::sonde::Surveillance::avec_pas;
        let _: fn(Duration, Duration) -> bool = ic::sonde::est_une_veille;
        let _: fn(&str) -> ic::sonde::Creation = ic::sonde::creation;
    }

    #[test]
    fn les_constantes_restent() {
        let _: Duration = ic::sonde::SEUIL_DE_CREATION;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::sonde::Delais| {
            let ic::sonde::Delais { pas, blocage } = v;
            let _: (&Duration, &Duration) = (pas, blocage);
        };
    }
}

/// `interface_commune::systeme`.
mod systeme {
    use interface_commune as ic;
    use std::time::Duration;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&eframe::Frame) -> Option<isize> = ic::systeme::hwnd_de;
        let _: fn() -> ic::theme::ChoixWindows = ic::systeme::choix_windows;
        let _: fn(isize, bool) = ic::systeme::habiller;
        let _: fn(i32, i32) -> Option<(ic::place::Rect, ic::place::Rect)> = ic::systeme::ecran_autour;
        let _: fn(isize) -> Option<[i32; 2]> = ic::systeme::taille_fenetre;
        let _: fn(isize, i32, i32, bool) = ic::systeme::deplacer;
        let _: fn(isize, bool) -> bool = ic::systeme::voiler;
        let _: fn(isize) = ic::systeme::premier_plan;
        let _: fn(isize, bool) -> bool = ic::systeme::sans_focus;
        let _: fn(isize) -> bool = ic::systeme::sans_cadre;
        let _: fn(isize) = ic::systeme::montrer_sans_activer;
        let _: fn(isize) = ic::systeme::cacher;
        let _: fn(isize) -> bool = ic::systeme::marquer_reduite;
        let _: fn(isize) = ic::systeme::demarquer_reduite;
        let _: fn(isize) -> bool = ic::systeme::vue_reduite;
        let _: fn(isize) -> (bool, isize) = ic::systeme::visible_et_style;
        let _: fn(isize) -> Option<ic::place::Rect> = ic::systeme::rect_fenetre;
        let _: fn(isize, u8) -> bool = ic::systeme::transparente;
        let _: fn(isize) = ic::systeme::reveiller;
        let _: fn() -> bool = ic::systeme::effets_d_animation;
        let _: fn() -> Duration = ic::systeme::temps_double_clic;
        let _: fn() -> ic::systeme::Reveil = ic::systeme::Reveil::new;
        let _: fn(&ic::systeme::Reveil) = ic::systeme::Reveil::sonner;
        let _: fn(&ic::systeme::Reveil, u32) = ic::systeme::Reveil::attendre;
        let _: fn(ic::place::Rect) -> Option<ic::place::Rect> = ic::systeme::zone_de_travail_pres_de;
        let _: fn(isize, ic::place::Place) = ic::systeme::poser;
        let _: fn(&str, &[isize]) -> Option<isize> = ic::systeme::fenetre_du_fil;
        let _: fn(isize) -> bool = ic::systeme::fenetre_existe;
        let _: fn() -> Option<[i32; 2]> = ic::systeme::position_souris;
        let _: fn() -> bool = ic::systeme::bouton_enfonce;
        let _: fn([i32; 2]) -> Option<[i32; 2]> = ic::systeme::centree;
        let _: fn(Option<isize>, Option<&std::path::Path>, &str) -> Option<std::path::PathBuf> =
            ic::systeme::choisir_dossier;
        let _: fn(Option<&std::path::Path>) -> Option<std::path::PathBuf> = ic::systeme::dossier_de_depart;
        let _: fn(&std::path::Path) -> bool = ic::systeme::disque_local;
        let _: fn() = ic::systeme::sans_fantome;
        let _: fn() -> ic::systeme::Ressources = ic::systeme::ressources;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::systeme::Ressources| {
            let ic::systeme::Ressources {
                memoire_privee,
                objets_user,
                objets_gdi,
                poignees,
            } = v;
            let _: (&u64, &u32, &u32, &u32) = (memoire_privee, objets_user, objets_gdi, poignees);
        };
    }
}

/// `interface_commune::verification`.
mod verification {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&[u8], char) -> bool = ic::verification::contient;
        let _: fn(&[char]) -> Result<Vec<ic::verification::Absent>, String> =
            ic::verification::icones_absentes;
        let _: fn(&[(&str, &str)]) -> Result<Vec<ic::verification::Absent>, String> =
            ic::verification::caracteres_absents;
        let _: fn(&[char]) -> Result<Vec<char>, String> = ic::verification::logos_absents;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::verification::Absent| {
            let ic::verification::Absent {
                caractere,
                police,
                source,
            } = v;
            let _: (&char, &&'static str, &String) = (caractere, police, source);
        };
    }
}

/// `interface_commune::zone`.
mod zone {
    use interface_commune as ic;
    use std::time::{Duration, Instant};

    #[test]
    fn les_fonctions_restent_1() {
        let _: fn(u32) -> Option<ic::zone::Message> = ic::zone::Message::de;
        let _: fn(ic::zone::Message) -> Option<ic::clics::Evenement> = ic::zone::Message::geste;
        let _: fn(u32, usize, isize) -> Option<ic::zone::FinDeSession> = ic::zone::FinDeSession::de;
        let _: fn(&str, &str, &str) -> u128 = ic::zone::guid_stable;
        let _: fn(&str, usize) -> String = ic::zone::raccourcir;
        let _: fn(&str, &str) -> ic::zone::LigneMenu = ic::zone::LigneMenu::choix;
        let _: fn(&str) -> ic::zone::LigneMenu = ic::zone::LigneMenu::etat;
        let _: fn(&str) -> String = ic::zone::texte_menu;
        let _: fn(u32, Vec<u8>) -> ic::zone::Image = ic::zone::Image::depuis_rvba;
        let _: fn(&str, &str) -> Result<ic::zone::Zone, String> = ic::zone::Zone::creer;
        let _: fn(&ic::zone::Zone) -> isize = ic::zone::Zone::fenetre;
        let _: fn(&ic::zone::Zone, &str) -> u128 = ic::zone::Zone::guid;
        let _: fn(&mut ic::zone::Zone, &str, &ic::zone::Image, &str) -> bool = ic::zone::Zone::poser;
        let _: fn(&mut ic::zone::Zone, &str) = ic::zone::Zone::retirer;
        let _: fn(&ic::zone::Zone, &str, &str, &str, ic::horloge::Niveau) -> bool = ic::zone::Zone::notifier;
        let _: fn(&ic::zone::Zone, &str) -> Option<ic::place::Rect> = ic::zone::Zone::rect;
        let _: fn(&mut ic::zone::Zone) -> Vec<ic::zone::Evenement> = ic::zone::Zone::evenements;
        let _: fn(&mut ic::zone::Zone, fn(&ic::zone::FinDeSession)) = ic::zone::Zone::sur_fin_de_session;
        let _: fn(&mut ic::zone::Zone) -> Option<ic::zone::FinDeSession> = ic::zone::Zone::fin_de_session;
        let _: fn(&ic::zone::Zone, [i32; 2], &[ic::zone::LigneMenu]) -> Option<String> =
            ic::zone::Zone::menu_windows;
        let _: fn(std::sync::Arc<ic::fenetres::Liens>, ic::fenetres::Demandes) -> ic::zone::Aiguilleur =
            ic::zone::Aiguilleur::new;
        let _: fn(ic::zone::Aiguilleur, std::sync::Arc<dyn ic::Logiciel>) -> ic::zone::Aiguilleur =
            ic::zone::Aiguilleur::avec_logiciel;
        let _: fn(
            &mut ic::zone::Aiguilleur,
            &ic::zone::Evenement,
            Instant,
            Duration,
        ) -> ic::zone::SuiteDuGeste = ic::zone::Aiguilleur::recevoir;
        let _: fn(
            &ic::zone::Zone,
            std::sync::Arc<dyn ic::Logiciel>,
            Option<Option<String>>,
            ic::horloge::Secours,
        ) -> Result<ic::zone::FenetresCommunes, String> = ic::zone::FenetresCommunes::lancer;
        let _: fn(&mut ic::zone::FenetresCommunes, &ic::zone::Evenement) -> ic::zone::SuiteDuGeste =
            ic::zone::FenetresCommunes::geste;
    }

    #[test]
    fn les_fonctions_restent_2() {
        let _: fn(&ic::zone::FenetresCommunes) -> &std::sync::Arc<ic::fenetres::Liens> =
            ic::zone::FenetresCommunes::liens;
        let _: fn(&ic::zone::FenetresCommunes) -> &ic::fenetres::Demandes =
            ic::zone::FenetresCommunes::demandes;
        let _: fn(&ic::zone::FenetresCommunes, Option<String>) =
            ic::zone::FenetresCommunes::ouvrir_parametres;
        let _: fn(&ic::zone::FenetresCommunes) = ic::zone::FenetresCommunes::ouvrir_le_logiciel;
        let _: fn(&ic::zone::FenetresCommunes) = ic::zone::FenetresCommunes::redessiner;
        let _: fn(ic::zone::FenetresCommunes) -> bool = ic::zone::FenetresCommunes::fermer;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [usize; 2] = [ic::zone::ICONES_MAX, ic::zone::INFOBULLE_MAX];
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::zone::Evenement| {
            let ic::zone::Evenement {
                icone,
                message,
                ancre,
                rect,
            } = v;
            let _: (&String, &ic::zone::Message, &[i32; 2], &ic::place::Rect) = (icone, message, ancre, rect);
        };
        let _ = |v: &ic::zone::FinDeSession| {
            let ic::zone::FinDeSession {
                deconnexion,
                critique,
                application,
            } = v;
            let _: (&bool, &bool, &bool) = (deconnexion, critique, application);
        };
        let _ = |v: &ic::zone::Image| {
            let ic::zone::Image { taille, bgra } = v;
            let _: (&u32, &Vec<u8>) = (taille, bgra);
        };
    }

    #[test]
    fn les_variantes_restent_1() {
        {
            use ic::zone::Bouton as E;
            let _ = |e: ic::zone::Bouton| match e {
                E::Gauche | E::Droit | E::Milieu => {}
            };
        }
        {
            use ic::zone::Message as E;
            let _ = |e: ic::zone::Message| match e {
                E::Selection | E::Clavier | E::MenuContextuel | E::Notification => {}
                E::Appui(a0) => {
                    let _: ic::zone::Bouton = a0;
                }
                E::Relache(a0) => {
                    let _: ic::zone::Bouton = a0;
                }
                E::DoubleClic(a0) => {
                    let _: ic::zone::Bouton = a0;
                }
            };
        }
    }

    #[test]
    fn les_variantes_restent_2() {
        {
            use ic::zone::LigneMenu as E;
            let _ = |e: ic::zone::LigneMenu| match e {
                E::Trait => {}
                E::Choix {
                    cle,
                    texte,
                    coche,
                    actif,
                } => {
                    let _: (String, String, bool, bool) = (cle, texte, coche, actif);
                }
                E::Sous { texte, actif, lignes } => {
                    let _: (String, bool, Vec<ic::zone::LigneMenu>) = (texte, actif, lignes);
                }
            };
        }
    }

    #[test]
    fn les_variantes_restent_3() {
        {
            use ic::zone::SuiteDuGeste as E;
            let _ = |e: ic::zone::SuiteDuGeste| match e {
                E::Rien => {}
                E::Secours { icone, point } => {
                    let _: (String, [i32; 2]) = (icone, point);
                }
                E::Notification(a0) => {
                    let _: String = a0;
                }
            };
        }
    }
}
