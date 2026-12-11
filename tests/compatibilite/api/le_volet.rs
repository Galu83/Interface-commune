//! Le volet : ses briques, son alerte, sa place et ses images.

/// `interface_commune::alerte`.
mod alerte {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&egui::Context, &str) = ic::alerte::montrer;
        let _: fn(&egui::Context) = ic::alerte::retirer;
        let _: fn(f32, f32, f32, Option<f32>) -> f32 = ic::alerte::haut_des_boutons;
    }

    #[test]
    fn les_constantes_restent() {
        let _: f64 = ic::alerte::DELAI_BOUTONS;
        let _: f32 = ic::alerte::MARGE_SOURIS;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::alerte::Confirmation| {
            let ic::alerte::Confirmation {
                titre,
                phrase,
                confirmer,
                annuler,
            } = v;
            let _: (&String, &String, &String, &String) = (titre, phrase, confirmer, annuler);
        };
    }
}

/// `interface_commune::bandeau`.
mod bandeau {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(ic::briques::Ton, &ic::Palette) -> ic::Rgb = ic::bandeau::couleur_glyphe;
        let _: fn(&mut egui::Ui, &ic::Palette, &ic::bandeau::Bandeau) = ic::bandeau::dessiner;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::bandeau::Bandeau| {
            let ic::bandeau::Bandeau { ton, titre, phrase } = v;
            let _: (&ic::briques::Ton, &String, &String) = (ton, titre, phrase);
        };
    }
}

/// `interface_commune::briques`.
mod briques {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&ic::briques::Case) -> ic::briques::EtatCase = ic::briques::Case::etat_montre;
        let _: fn(ic::briques::Ton, &ic::Palette) -> ic::Rgb = ic::briques::Ton::couleur;
        let _: fn(ic::briques::Ton) -> char = ic::briques::Ton::glyphe;
        let _: fn(ic::briques::Ton, bool) -> ic::Rgb = ic::briques::Ton::fond_bandeau;
        let _: fn(&egui::Ui, &[ic::briques::Brique]) -> f32 = ic::briques::largeur;
        let _: fn(&mut egui::Ui, &ic::Palette, &[ic::briques::Brique]) -> Option<ic::briques::Geste> =
            ic::briques::dessiner;
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::briques::Case| {
            let ic::briques::Case {
                lettre,
                logo,
                couleur,
                veille,
                debranche,
                place,
                etat,
            } = v;
            let _: (
                &Option<char>,
                &Option<char>,
                &Option<ic::Rgb>,
                &bool,
                &bool,
                &Option<[i32; 4]>,
                &ic::briques::EtatCase,
            ) = (lettre, logo, couleur, veille, debranche, place, etat);
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::briques::Pastille| {
            let ic::briques::Pastille {
                cle,
                lettre,
                logo,
                couleur,
                nom,
                mention,
                glyphe,
                absent,
                badge,
            } = v;
            let _: (
                &Option<String>,
                &char,
                &Option<char>,
                &ic::Rgb,
                &String,
                &Option<String>,
                &Option<char>,
                &bool,
                &Option<ic::briques::Badge>,
            ) = (cle, lettre, logo, couleur, nom, mention, glyphe, absent, badge);
        };
        let _ = |v: &ic::briques::ImageAppareil| {
            let ic::briques::ImageAppareil { texture, cote, fond } = v;
            let _: (&egui::TextureId, &f32, &Option<ic::Rgb>) = (texture, cote, fond);
        };
    }

    #[test]
    fn les_champs_restent_3() {
        let _ = |v: &ic::briques::PlusAppareil| {
            let ic::briques::PlusAppareil {
                image,
                teinte,
                niveau,
                en_charge,
                eteint,
                bouton,
                aide_niveau,
            } = v;
            let _: (
                &Option<ic::briques::ImageAppareil>,
                &Option<ic::Rgb>,
                &Option<String>,
                &bool,
                &bool,
                &Option<(String, String)>,
                &Option<String>,
            ) = (image, teinte, niveau, en_charge, eteint, bouton, aide_niveau);
        };
    }

    #[test]
    fn les_variantes_restent_1() {
        {
            use ic::briques::Badge as E;
            let _ = |e: ic::briques::Badge| match e {
                E::Attention => {}
            };
        }
        {
            use ic::briques::EtatCase as E;
            let _ = |e: ic::briques::EtatCase| match e {
                E::Normal | E::Debranche | E::PasVue => {}
            };
        }
        {
            use ic::briques::Ton as E;
            let _ = |e: ic::briques::Ton| match e {
                E::Normal | E::Bon | E::EnCours | E::Attention | E::Probleme => {}
            };
        }
    }

    #[test]
    fn les_briques_restent() {
        {
            use ic::briques::Brique as E;
            let _ = |e: ic::briques::Brique| match e {
                E::Interrupteur {
                    cle,
                    glyphe,
                    texte,
                    actif,
                } => {
                    let _: (String, Option<char>, String, bool) = (cle, glyphe, texte, actif);
                }
                E::Choix {
                    cle,
                    glyphe,
                    texte,
                    coche,
                    raccourci,
                } => {
                    let _: (String, Option<char>, String, bool, Option<String>) =
                        (cle, glyphe, texte, coche, raccourci);
                }
                E::Segments {
                    cle,
                    options,
                    choisie,
                } => {
                    let _: (String, Vec<(String, String)>, String) = (cle, options, choisie);
                }
                E::Appareil {
                    cle,
                    glyphe,
                    nom,
                    pourcentage,
                    sous_ligne,
                    plus,
                } => {
                    let _: Option<String> = cle;
                    let _: char = glyphe;
                    let _: String = nom;
                    let _: Option<f32> = pourcentage;
                    let _: Option<String> = sous_ligne;
                    let _: ic::briques::PlusAppareil = plus;
                }
                E::Section(a0) => {
                    let _: String = a0;
                }
                E::Raccourcis(a0) => {
                    let _: Vec<(String, String)> = a0;
                }
                E::Action { cle, glyphe, texte } => {
                    let _: (String, char, String) = (cle, glyphe, texte);
                }
                E::Pastilles { titre, pastilles } => {
                    let _: (Option<String>, Vec<ic::briques::Pastille>) = (titre, pastilles);
                }
                E::ChoixIllustre {
                    cle,
                    texte,
                    sous_ligne,
                    illustration,
                    raccourci,
                    actif,
                    etiquette_active,
                    ton_sous_ligne,
                    confirmer,
                } => {
                    let _: String = cle;
                    let _: String = texte;
                    let _: Option<String> = sous_ligne;
                    let _: Vec<ic::briques::Case> = illustration;
                    let _: Option<String> = raccourci;
                    let _: bool = actif;
                    let _: Option<String> = etiquette_active;
                    let _: Option<ic::briques::Ton> = ton_sous_ligne;
                    let _: Option<ic::alerte::Confirmation> = confirmer;
                }
            };
        }
    }

    #[test]
    fn les_variantes_restent_2() {
        {
            use ic::briques::Geste as E;
            let _ = |e: ic::briques::Geste| match e {
                E::Action(a0) => {
                    let _: String = a0;
                }
                E::Changer(a0, a1) => {
                    let _: String = a0;
                    let _: ic::Valeur = a1;
                }
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(ic::briques::Confirmation) -> ic::alerte::Confirmation = |x| x;
    }
}

/// `interface_commune::capture`.
mod capture {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&ic::capture::Image) -> Result<Vec<u8>, ic::capture::Erreur> = ic::capture::Image::png;
        let _: fn(&ic::capture::Image, &std::path::Path) -> Result<(), ic::capture::Erreur> =
            ic::capture::Image::enregistrer;
        let _: fn(&ic::capture::Image, u32, u32) -> Option<[u8; 4]> = ic::capture::Image::pixel;
        let _: fn(
            egui::Vec2,
            ic::capture::Options,
            fn(&mut egui::Ui, &ic::Palette),
        ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::dessin;
        let _: fn(
            &dyn ic::Logiciel,
            ic::capture::Options,
        ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::volet;
        let _: fn(
            &dyn ic::Logiciel,
            f32,
            ic::capture::Options,
        ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::volet_borne;
        let _: fn(
            &dyn ic::Logiciel,
            &str,
            ic::capture::Options,
        ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::volet_alerte;
        let _: fn(
            &dyn ic::Logiciel,
            ic::capture::Options,
        ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::petit_menu;
        let _: fn(
            &dyn ic::Reglages,
            Option<&str>,
            ic::capture::Options,
        ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::parametres;
        let _: fn(
            &mut ic::parametres::Parametres,
            &dyn ic::Reglages,
            ic::capture::Options,
        ) -> Result<ic::capture::Image, ic::capture::Erreur> = ic::capture::parametres_de;
        let _: fn(
            &dyn ic::Logiciel,
            &std::path::Path,
            f32,
        ) -> Result<Vec<std::path::PathBuf>, ic::capture::Erreur> = ic::capture::toutes;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::capture::Options| {
            let ic::capture::Options { sombre, echelle } = v;
            let _: (&bool, &f32) = (sombre, echelle);
        };
        let _ = |v: &ic::capture::Image| {
            let ic::capture::Image {
                largeur,
                hauteur,
                rvba,
            } = v;
            let _: (&u32, &u32, &Vec<u8>) = (largeur, hauteur, rvba);
        };
    }

    #[test]
    fn les_types_restent() {
        let _: fn(&ic::capture::Erreur) -> &String = |x| x;
    }
}

/// `interface_commune::place`.
mod place {
    use interface_commune as ic;
    use std::time::{Duration, Instant};

    #[test]
    fn les_fonctions_restent() {
        let _: fn(ic::place::Rect, ic::place::Rect, ic::place::Rect) -> ic::place::Cote =
            ic::place::cote_de_la_barre;
        let _: fn(ic::place::Rect, [i32; 2], ic::place::Rect, ic::place::Rect, i32) -> ic::place::Rect =
            ic::place::placer;
        let _: fn(
            [i32; 2],
            ic::place::Rect,
            [i32; 2],
            ic::place::Rect,
            ic::place::Rect,
            i32,
        ) -> ic::place::Rect = ic::place::placer_au_point;
        let _: fn(ic::place::Rect, [i32; 2], ic::place::Rect, i32) -> ic::place::Rect =
            ic::place::placer_contre_l_icone;
        let _: fn(&ic::place::PlacementVolet, f32) -> i32 = ic::place::PlacementVolet::ecart_px;
        let _: fn(
            &ic::place::PlacementVolet,
            ic::place::Rect,
            [i32; 2],
            ic::place::Rect,
            ic::place::Rect,
            f32,
        ) -> ic::place::Rect = ic::place::PlacementVolet::placer;
        let _: fn(&ic::place::PlacementVolet, ic::place::Rect, f32) -> Option<f32> =
            ic::place::PlacementVolet::hauteur_max_points;
        let _: fn(&mut ic::place::SuiviDePlace, Option<ic::place::Place>, Instant) -> ic::place::Retenue =
            ic::place::SuiviDePlace::voir;
        let _: fn(ic::place::Place) -> Option<ic::place::Place> = ic::place::place_valable;
        let _: fn(ic::place::Place, ic::place::Rect, [i32; 2]) -> ic::place::Place =
            ic::place::garder_visible;
        let _: fn(ic::place::Rect) -> [i32; 2] = ic::place::centre_de;
        let _: fn(ic::place::Rect, &[ic::place::Rect]) -> Option<usize> = ic::place::ecran_de;
        let _: fn(ic::place::Place, bool, bool, ic::place::Rect) -> ic::place::Place =
            ic::place::place_au_changement_d_echelle;
        let _: fn([i32; 2], ic::place::Rect) -> [i32; 2] = ic::place::centrer;
        let _: fn([i32; 2], ic::place::Rect, [i32; 2]) -> [i32; 2] = ic::place::loin_de;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [i32; 2] = [ic::place::ECART_VOLET, ic::place::MARGE_LOIN];
        let _: Duration = ic::place::RETENIR_APRES;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::place::PlacementVolet| {
            let ic::place::PlacementVolet {
                contre_l_icone,
                ecart,
                hauteur_max,
            } = v;
            let _: (&bool, &Option<f32>, &Option<f32>) = (contre_l_icone, ecart, hauteur_max);
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::place::Cote as E;
            let _ = |e: ic::place::Cote| match e {
                E::Bas | E::Haut | E::Gauche | E::Droite => {}
            };
        }
        {
            use ic::place::Retenue as E;
            let _ = |e: ic::place::Retenue| match e {
                E::Rien | E::Retenir => {}
                E::Attendre(a0) => {
                    let _: Duration = a0;
                }
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(&ic::place::Rect) -> &[i32; 4] = |x| x;
        let _: fn(&ic::place::Place) -> &[i32; 4] = |x| x;
    }
}

/// `interface_commune::surface`.
mod surface {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(ic::GenreEtat, &ic::Palette) -> (char, ic::Rgb) = ic::surface::couleur_etat;
        let _: fn(&egui::Ui, ic::theme::Surface, &dyn ic::Logiciel) -> f32 = ic::surface::largeur;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            ic::theme::Surface,
            &dyn ic::Logiciel,
        ) -> (Option<ic::surface::Choisi>, egui::Vec2) = ic::surface::dessiner;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            ic::theme::Surface,
            &dyn ic::Logiciel,
            Option<f32>,
        ) -> (Option<ic::surface::Choisi>, egui::Vec2) = ic::surface::dessiner_borne;
        let _: fn(&mut egui::Ui, &ic::Palette, &dyn ic::Logiciel) -> Option<ic::surface::Choisi> =
            ic::surface::dessiner_volet;
        let _: fn(&mut egui::Ui, &ic::Palette, &dyn ic::Logiciel) -> Option<ic::surface::Choisi> =
            ic::surface::dessiner_menu;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [f32; 3] = [
            ic::surface::LARGEUR_MAX,
            ic::surface::LARGEUR_MENU,
            ic::surface::LARGEUR,
        ];
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::surface::Choisi as E;
            let _ = |e: ic::surface::Choisi| match e {
                E::Parametres => {}
                E::Menu(a0) => {
                    let _: ic::menu::Choix = a0;
                }
                E::Rapide(a0) => {
                    let _: String = a0;
                }
            };
        }
    }
}

/// `interface_commune::volet`.
mod volet {
    use interface_commune as ic;
    use std::time::Duration;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(egui::ViewportBuilder) -> eframe::NativeOptions = ic::volet::options;
        let _: fn(
            Option<ic::surface::Choisi>,
            &std::sync::Arc<dyn ic::Logiciel>,
        ) -> Option<ic::fenetres::Demande> = ic::volet::faire;
        let _: fn(Option<Box<dyn FnMut(ic::volet::ImageVue) + Send>>) = ic::volet::observer;
        let _: fn() -> u64 = ic::volet::images_dessinees;
        let _: fn() -> u64 = ic::volet::reveils_de_la_logique;
        let _: fn() -> ic::volet::MemoireEgui = ic::volet::memoire_egui;
        let _: fn() -> ic::volet::ImagesAuRepos = ic::volet::images_au_repos;
        let _: fn(fn()) -> ic::volet::Veilleur = ic::volet::Veilleur::new;
        let _: fn(&ic::volet::Veilleur, isize) = ic::volet::Veilleur::activer;
        let _: fn(&ic::volet::Veilleur) = ic::volet::Veilleur::desactiver;
        let _: fn(&mut [egui::Event]) = ic::volet::fleches_en_tab;
        let _: fn(
            std::sync::Arc<dyn ic::Logiciel>,
            std::sync::Arc<ic::fenetres::Liens>,
            egui::FontDefinitions,
            &ic::fenetres::Reception,
            Option<ic::fenetres::Demande>,
        ) -> Result<Option<ic::fenetres::Demande>, (String, Option<ic::fenetres::Demande>)> =
            ic::volet::veiller;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [Duration; 2] = [ic::volet::IMAGE_DE_FONDU, ic::volet::PAS_DE_VEILLE];
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::volet::ImageVue| {
            let ic::volet::ImageVue {
                surface,
                depuis_clic,
                mise_en_place,
                opacite,
                finie,
            } = v;
            let _: (&ic::theme::Surface, &Duration, &bool, &u8, &bool) =
                (surface, depuis_clic, mise_en_place, opacite, finie);
        };
        let _ = |v: &ic::volet::MemoireEgui| {
            let ic::volet::MemoireEgui {
                image,
                textures,
                octets_textures,
                octets_chargeurs,
            } = v;
            let _: (&u64, &u64, &u64, &u64) = (image, textures, octets_textures, octets_chargeurs);
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::volet::ImagesAuRepos| {
            let ic::volet::ImagesAuRepos {
                marque_perdue,
                malgre_la_marque,
                autre_etape,
            } = v;
            let _: (&u64, &u64, &u64) = (marque_perdue, malgre_la_marque, autre_etape);
        };
    }
}
