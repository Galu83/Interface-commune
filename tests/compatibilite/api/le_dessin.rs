//! Le dessin : le thème, les mesures, les contrôles, les cartes et les pastilles.

/// `interface_commune::apparence`.
mod apparence {
    use interface_commune as ic;
    use std::time::Duration;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(ic::Rgb) -> egui::Color32 = ic::apparence::couleur;
        let _: fn() -> [ic::Rgb; 10] = ic::apparence::couleurs_pastilles;
        let _: fn() -> ic::theme::ChoixWindows = ic::apparence::choix_windows;
        let _: fn(u32) -> bool = ic::apparence::est_un_message_du_theme;
        let _: fn() -> ic::apparence::EcouteDeWindows = ic::apparence::ecouter_windows;
        let _: fn() -> bool = ic::apparence::windows_ecoute;
        let _: fn(u32) -> bool = ic::apparence::message_de_windows;
        let _: fn(Option<bool>) -> ic::apparence::Apparence = ic::apparence::Apparence::new;
        let _: fn(ic::theme::ChoixWindows, Option<bool>) -> ic::apparence::Apparence =
            ic::apparence::Apparence::de;
        let _: fn(&mut ic::apparence::Apparence, &egui::Context) -> bool = ic::apparence::Apparence::suivre;
        let _: fn(&mut ic::apparence::Apparence, &egui::Context) -> bool = ic::apparence::Apparence::relire;
        let _: fn(&ic::apparence::Apparence, &egui::Context) = ic::apparence::Apparence::appliquer;
    }

    #[test]
    fn les_constantes_restent() {
        let _: Duration = ic::apparence::RELECTURE;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::apparence::Apparence| {
            let ic::apparence::Apparence {
                choix,
                palette,
                force,
                ..
            } = v;
            let _: (&ic::theme::ChoixWindows, &ic::Palette, &Option<bool>) = (choix, palette, force);
        };
    }
}

/// `interface_commune::couleurs`.
mod couleurs {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn() -> [ic::Rgb; 10] = ic::couleurs::palette;
        let _: fn(usize, f32) -> usize = ic::couleurs::colonnes;
        let _: fn(&mut egui::Ui, &ic::Palette, &ic::briques::Pastille) -> egui::Response =
            ic::couleurs::pastille_de_carte;
        let _: fn(&mut egui::Ui, &ic::Palette, &[ic::Rgb], Option<usize>, &str) -> Option<usize> =
            ic::couleurs::choisir_couleur;
        let _: fn(
            &mut egui::Ui,
            &mut ic::parametres::Contexte<'_>,
            char,
            &str,
            &str,
            &[ic::Rgb],
            usize,
            Option<(&str, &str)>,
        ) -> Option<usize> = ic::couleurs::carte_couleur;
    }
}

/// `interface_commune::dessin`.
mod dessin {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&egui::Ui, &ic::Palette, &egui::Response, u8) = ic::dessin::focus;
        let _: fn(&egui::Ui, egui::Pos2, char, f32, ic::Rgb) = ic::dessin::icone;
        let _: fn(f32, Option<f32>) -> f32 = ic::dessin::largeur_ligne;
        let _: fn(&mut egui::Ui, &ic::Palette, char, ic::Rgb, &str, Option<&str>) -> egui::Response =
            ic::dessin::ligne;
        let _: fn(&mut egui::Ui, &ic::Palette, char, &str) -> egui::Response = ic::dessin::ligne_menu;
        let _: fn(&mut egui::Ui, &ic::Palette, char, &str) -> egui::Response = ic::dessin::ligne_menu_grasse;
        let _: fn(&mut egui::Ui, &ic::Palette, char, ic::Rgb, &str, Option<&str>, f32) -> egui::Response =
            ic::dessin::ligne_de;
        let _: fn(&mut egui::Ui, &ic::Palette, char, &str) -> egui::Response = ic::dessin::bouton_icone;
        let _: fn(&mut egui::Ui, &ic::Palette, &mut bool) -> egui::Response = ic::dessin::interrupteur;
        let _: fn(&mut egui::Ui, &ic::Palette, Option<char>, &str, ic::dessin::Genre) -> egui::Response =
            ic::dessin::bouton;
        let _: fn(&mut egui::Ui, &ic::Palette, &ic::Textes, &mut bool) -> egui::Response =
            ic::dessin::interrupteur_ecrit;
        let _: fn(f32) -> f32 = ic::dessin::largeur_interrupteur_ecrit;
        let _: fn(&mut egui::Ui, &ic::Palette, &ic::Textes) -> bool = ic::dessin::roue_parametres;
        let _: fn(egui::Modifiers, egui::Key) -> String = ic::dessin::raccourci_de;
        let _: fn(&mut egui::Ui, &ic::Palette, &ic::Textes, &str, &mut String) -> ic::dessin::Saisie =
            ic::dessin::champ_raccourci;
        let _: fn(&mut egui::Ui, &ic::Palette, &str, &str) = ic::dessin::titre_page;
        let _: fn(&mut egui::Ui, &str) = ic::dessin::titre_section;
        let _: fn(&ic::Palette) -> egui::Frame = ic::dessin::cadre_carte;
        let _: fn(&mut egui::Ui, &ic::Palette, char, &str, &str, fn(&mut egui::Ui)) = ic::dessin::carte;
        let _: fn(&mut egui::Ui, &ic::Palette, char, &str, &str, f32, fn(&mut egui::Ui)) =
            ic::dessin::carte_large;
        let _: fn(&mut egui::Ui, &ic::Palette, char, &str, &str) = ic::dessin::carte_info;
        let _: fn(&mut egui::Ui, &ic::Palette, char, &str, &str) -> bool = ic::dessin::carte_chevron;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            egui::Id,
            Option<char>,
            &str,
            &str,
            f32,
            bool,
        ) -> egui::Response = ic::dessin::entete_section;
        let _: fn(&mut egui::Ui, &ic::Palette, ic::Rgb, char, &str, &str) -> bool = ic::dessin::bandeau;
        let _: fn(&str) -> String = ic::dessin::insecables;
        let _: fn(&mut egui::Ui, ic::Rgb, char, &str) = ic::dessin::etat_long;
        let _: fn(&mut egui::Ui, ic::Rgb, char, &str) = ic::dessin::etat;
    }

    #[test]
    fn les_constantes_restent() {
        let _: egui::KeyboardShortcut = ic::dessin::RACCOURCI_PARAMETRES;
        let _: f32 = ic::dessin::ETAT_ICONE;
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::dessin::Genre as E;
            let _ = |e: ic::dessin::Genre| match e {
                E::Normal | E::Accent | E::Danger => {}
            };
        }
        {
            use ic::dessin::Saisie as E;
            let _ = |e: ic::dessin::Saisie| match e {
                E::Rien | E::Commencee | E::Annulee | E::Changee => {}
            };
        }
    }
}

/// `interface_commune::icones`.
mod icones {
    use interface_commune as ic;

    #[test]
    fn les_constantes_restent() {
        let _: [char; 26] = [
            ic::icones::REGLAGES,
            ic::icones::MISE_A_JOUR,
            ic::icones::A_PROPOS,
            ic::icones::QUITTER,
            ic::icones::ACCUEIL,
            ic::icones::COCHE,
            ic::icones::ATTENTION,
            ic::icones::PROBLEME,
            ic::icones::JOURNAL,
            ic::icones::DOSSIER,
            ic::icones::INSTALLER,
            ic::icones::DEMARRAGE,
            ic::icones::LANGUE,
            ic::icones::NOTIFICATIONS,
            ic::icones::RETABLIR,
            ic::icones::ANNULER,
            ic::icones::FERMER,
            ic::icones::RECHERCHER,
            ic::icones::CHEVRON,
            ic::icones::RETOUR,
            ic::icones::LICENCE,
            ic::icones::CLAVIER,
            ic::icones::ECLAIR,
            ic::icones::LUNE,
            ic::icones::OUVRIR,
            ic::icones::DEBRANCHE,
        ];
        let _: [char; 26] = ic::icones::TOUTES;
    }
}

/// `interface_commune::mesures`.
mod mesures {
    use interface_commune as ic;

    #[test]
    fn les_constantes_restent() {
        let _: [f32; 42] = [
            ic::mesures::MENU_LIGNE,
            ic::mesures::MENU_ECART,
            ic::mesures::MENU_MARGE,
            ic::mesures::MENU_LARGEUR,
            ic::mesures::LIGNE_ICONE_X,
            ic::mesures::LIGNE_ICONE,
            ic::mesures::LIGNE_TEXTE_X,
            ic::mesures::LIGNE_MARGE_DROITE,
            ic::mesures::LIGNE_ECART,
            ic::mesures::SEPARATEUR,
            ic::mesures::VOLET_LARGEUR,
            ic::mesures::LARGEUR_MAX,
            ic::mesures::VOLET_MARGE,
            ic::mesures::VOLET_MARGE_ETAT,
            ic::mesures::VOLET_LIGNE,
            ic::mesures::VOLET_SEGMENTS,
            ic::mesures::VOLET_ECART,
            ic::mesures::VOLET_SECTION,
            ic::mesures::VOLET_RACCOURCI,
            ic::mesures::VOLET_BARRE,
            ic::mesures::VOLET_SOUS_LIGNE,
            ic::mesures::VOLET_TUILE,
            ic::mesures::VOLET_BOUTON,
            ic::mesures::PASTILLE_LARGEUR,
            ic::mesures::PASTILLE_HAUTEUR,
            ic::mesures::ILLUSTRE_LIGNE,
            ic::mesures::ILLUSTRE_CASE_L,
            ic::mesures::ILLUSTRE_CASE_H,
            ic::mesures::ILLUSTRE_CASE_ECART,
            ic::mesures::ILLUSTRE_LARGEUR,
            ic::mesures::VOLET_ROUE,
            ic::mesures::VOLET_ENTETE_DROITE,
            ic::mesures::VOLET_ENTETE_ECART,
            ic::mesures::NAVIGATION_LARGEUR_MIN,
            ic::mesures::NAVIGATION_LARGEUR_MAX,
            ic::mesures::NAVIGATION_LIGNE,
            ic::mesures::NAVIGATION_TEXTE_X,
            ic::mesures::NAVIGATION_DROITE,
            ic::mesures::RAYON_ALERTE,
            ic::mesures::TAILLE_LOGO,
            ic::mesures::TAILLE_NOM,
            ic::mesures::ESPACE_COMMUNES,
        ];
        let _: u8 = ic::mesures::LIGNE_ARRONDI;
        let _: usize = ic::mesures::ILLUSTRE_CASES_MAX;
        let _: [[f32; 2]; 3] = [
            ic::mesures::ILLUSTRE_BARRE,
            ic::mesures::PARAMETRES_TAILLE,
            ic::mesures::PARAMETRES_TAILLE_MIN,
        ];
        let _: [i8; 4] = ic::mesures::NAVIGATION_MARGES;
    }
}

/// `interface_commune::nuancier`.
mod nuancier {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&mut egui::Ui, &ic::Palette, ic::Rgb, &str, bool) -> egui::Response =
            ic::nuancier::pastille;
        let _: fn(&egui::Ui, &ic::Palette, &egui::Response, ic::Rgb, &str, bool) =
            ic::nuancier::dessiner_pastille;
        let _: fn(&mut egui::Ui, &ic::Palette, &[Vec<ic::Rgb>], Option<ic::Rgb>, &str) -> Option<ic::Rgb> =
            ic::nuancier::grille;
        let _: fn(&mut egui::Ui, &ic::Palette, ic::Rgb, &str, &[Vec<ic::Rgb>]) -> Option<ic::Rgb> =
            ic::nuancier::bouton_nuancier;
    }

    #[test]
    fn les_constantes_restent() {
        let _: f32 = ic::nuancier::ZONE;
    }
}

/// `interface_commune::pastilles`.
mod pastilles {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&[[i32; 4]], egui::Rect) -> Vec<egui::Rect> = ic::pastilles::plan_des_cases;
        let _: fn(Option<char>, Option<char>, fn(char) -> bool) -> Option<ic::pastilles::Marque> =
            ic::pastilles::marque;
        let _: fn(ic::Rgb) -> ic::Rgb = ic::pastilles::couleur_lettre;
        let _: fn(&egui::Ui, Option<&str>, &[ic::briques::Pastille]) -> f32 =
            ic::pastilles::largeur_pastilles;
        let _: fn(&mut egui::Ui, &ic::Palette, &str) = ic::pastilles::titre_section;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            Option<&str>,
            &[ic::briques::Pastille],
        ) -> Option<ic::briques::Geste> = ic::pastilles::dessiner_pastilles;
        let _: fn() -> [ic::Rgb; 10] = ic::pastilles::couleurs_pastilles;
        let _: fn(&egui::Ui, &str, Option<&str>, Option<&str>, Option<&str>) -> f32 =
            ic::pastilles::largeur_choix;
        let _: fn() -> f32 = ic::pastilles::texte_x;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            &str,
            &str,
            Option<&str>,
            &[ic::briques::Case],
            Option<&str>,
            bool,
            Option<&str>,
        ) -> Option<ic::briques::Geste> = ic::pastilles::dessiner_choix;
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::pastilles::Marque as E;
            let _ = |e: ic::pastilles::Marque| match e {
                E::Logo(a0) => {
                    let _: char = a0;
                }
                E::Lettre(a0) => {
                    let _: char = a0;
                }
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(ic::pastilles::Case) -> ic::briques::Case = |x| x;
        let _: fn(ic::pastilles::EtatCase) -> ic::briques::EtatCase = |x| x;
        let _: fn(ic::pastilles::Pastille) -> ic::briques::Pastille = |x| x;
        let _: fn(ic::pastilles::Badge) -> ic::briques::Badge = |x| x;
    }
}

/// `interface_commune::polices`.
mod polices {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(f32) -> egui::FontId = ic::polices::texte;
        let _: fn(f32) -> egui::FontId = ic::polices::semibold;
        let _: fn(f32) -> egui::FontId = ic::polices::titre;
        let _: fn(f32) -> egui::FontId = ic::polices::icones;
        let _: fn() -> Option<std::path::PathBuf> = ic::polices::dossier;
        let _: fn(&str) -> Option<Vec<u8>> = ic::polices::lire;
        let _: fn() -> Result<egui::FontDefinitions, String> = ic::polices::polices;
        let _: fn(char) -> bool = ic::polices::icone_disponible;
        let _: fn() -> egui::FontDefinitions = ic::polices::polices_ou_vides;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [&str; 5] = [
            ic::polices::SEGOE_VARIABLE,
            ic::polices::SEGOE,
            ic::polices::SEGOE_SEMIBOLD,
            ic::polices::ICONES_FLUENT,
            ic::polices::ICONES_MDL2,
        ];
    }
}

/// `interface_commune::seuils`.
mod seuils {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&mut [u8], usize, i32, u8, u8) -> bool = ic::seuils::deplacer;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            &str,
            &[ic::seuils::Zone<'_>],
            &mut [u8],
            &ic::seuils::Options<'_>,
        ) -> ic::seuils::ReponseSeuils = ic::seuils::barre_seuils;
        let _: fn(ic::Rgb) -> ic::Rgb = ic::seuils::texte_sur;
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::seuils::Zone<'_>| {
            let ic::seuils::Zone { nom, couleur } = v;
            let _: (&&str, &ic::Rgb) = (nom, couleur);
        };
        let _ = |v: &ic::seuils::Options<'_>| {
            let ic::seuils::Options {
                max,
                ecart_min,
                unite,
            } = v;
            let _: (&u8, &u8, &&str) = (max, ecart_min, unite);
        };
        let _ = |v: &ic::seuils::ReponseSeuils| {
            let ic::seuils::ReponseSeuils {
                change,
                glisse,
                termine,
            } = v;
            let _: (&bool, &bool, &bool) = (change, glisse, termine);
        };
    }
}

/// `interface_commune::theme`.
mod theme {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(u32) -> ic::Rgb = ic::theme::Rgb::hex;
        let _: fn(ic::theme::Rgb) -> f32 = ic::theme::Rgb::luminance;
        let _: fn(ic::theme::Rgb, ic::Rgb, f32) -> ic::Rgb = ic::theme::Rgb::vers;
        let _: fn(ic::Rgb, ic::Rgb) -> f32 = ic::theme::contraste;
        let _: fn(&ic::theme::ChoixWindows) -> ic::Palette = ic::theme::Palette::de;
        let _: fn(f32) -> f32 = ic::theme::ralenti_a_l_arrivee;
        let _: fn(u32, bool) -> ic::theme::Image = ic::theme::ouverture;
        let _: fn(u32, bool) -> ic::theme::Image = ic::theme::fermeture;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [f32; 7] = [
            ic::theme::TAILLE_TITRE,
            ic::theme::TAILLE_TITRE_VOLET,
            ic::theme::TAILLE_SECTION,
            ic::theme::TAILLE_TEXTE,
            ic::theme::TAILLE_PETIT,
            ic::theme::TAILLE_EXPLICATION,
            ic::theme::HAUTEUR_LIGNE,
        ];
        let _: [u8; 3] = [
            ic::theme::ARRONDI_CARTE,
            ic::theme::ARRONDI_CONTROLE,
            ic::theme::OUVERTURE_OPACITE_DE_DEPART,
        ];
        let _: [u32; 2] = [ic::theme::OUVERTURE_FONDU_MS, ic::theme::FERMETURE_FONDU_MS];
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::theme::ChoixWindows| {
            let ic::theme::ChoixWindows {
                sombre,
                barre_sombre,
                accent,
                nuances,
            } = v;
            let _: (&bool, &bool, &Option<ic::Rgb>, &Option<[ic::Rgb; 7]>) =
                (sombre, barre_sombre, accent, nuances);
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::theme::Palette| {
            let ic::theme::Palette {
                sombre,
                fond,
                fond_menu,
                carte,
                bord_carte,
                survol,
                appui,
                controle,
                bord_controle,
                separateur,
                texte,
                texte_secondaire,
                texte_desactive,
                accent,
                sur_accent,
                vert,
                orange,
                rouge,
            } = v;
            let _: (
                &bool,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
                &ic::Rgb,
            ) = (
                sombre,
                fond,
                fond_menu,
                carte,
                bord_carte,
                survol,
                appui,
                controle,
                bord_controle,
                separateur,
                texte,
                texte_secondaire,
                texte_desactive,
                accent,
                sur_accent,
                vert,
                orange,
                rouge,
            );
        };
    }

    #[test]
    fn les_champs_restent_3() {
        let _ = |v: &ic::theme::Image| {
            let ic::theme::Image { opacite, finie } = v;
            let _: (&u8, &bool) = (opacite, finie);
        };
    }

    #[test]
    fn les_variantes_restent() {
        let _ = |v: ic::theme::Rgb| {
            let ic::theme::Rgb(a0, a1, a2) = v;
            let _: (u8, u8, u8) = (a0, a1, a2);
        };
        {
            use ic::theme::Surface as E;
            let _ = |e: ic::theme::Surface| match e {
                E::Volet | E::Menu => {}
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(ic::theme::Ton) -> ic::briques::Ton = |x| x;
    }
}

/// `interface_commune::touches`.
mod touches {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&str) -> String = ic::touches::lisible;
    }
}
