//! Les menus : le petit menu et le menu de choix.

/// `interface_commune::menu`.
mod menu {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&str, char, &str) -> ic::menu::Action = ic::menu::Action::new;
        let _: fn(&ic::Textes) -> ic::menu::Action = ic::menu::Action::ouvrir_le_journal;
        let _: fn(&ic::Textes, &[ic::menu::Action], &[ic::menu::Action]) -> Vec<Option<ic::menu::Ligne>> =
            ic::menu::lignes;
        let _: fn(
            &ic::Textes,
            Option<&str>,
            &[ic::menu::Action],
            &[ic::menu::Action],
        ) -> Vec<Option<ic::menu::Ligne>> = ic::menu::lignes_avec;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [usize; 2] = [ic::menu::ACTIONS_PROPRES_MAX, ic::menu::LIGNES_EN_PLUS_MAX];
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::menu::Ligne| {
            let ic::menu::Ligne { icone, texte, quoi } = v;
            let _: (&char, &String, &ic::menu::Choix) = (icone, texte, quoi);
        };
        let _ = |v: &ic::menu::Action| {
            let ic::menu::Action { cle, icone, texte } = v;
            let _: (&String, &char, &String) = (cle, icone, texte);
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::menu::Choix as E;
            let _ = |e: ic::menu::Choix| match e {
                E::Ouvrir | E::Parametres | E::RechercherMiseAJour | E::Quitter => {}
                E::Action(a0) => {
                    let _: String = a0;
                }
            };
        }
    }
}

/// `interface_commune::menu_choix`.
mod menu_choix {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(String, String) -> ic::menu_choix::Ligne = ic::menu_choix::Ligne::new;
        let _: fn(&ic::menu_choix::Ligne, &str) -> String = ic::menu_choix::nom_accessible;
        let _: fn(&[bool], Option<usize>, ic::menu_choix::Touche) -> ic::menu_choix::Effet =
            ic::menu_choix::suivre;
        let _: fn(&[ic::menu_choix::Ligne]) -> Option<usize> = ic::menu_choix::ligne_initiale;
        let _: fn(egui::Rect, egui::Vec2, egui::Rect) -> egui::Rect = ic::menu_choix::placer;
        let _: fn(&[ic::menu_choix::Ligne]) -> f32 = ic::menu_choix::hauteur_totale;
        let _: fn(&ic::menu_choix::MenuChoix) -> bool = ic::menu_choix::MenuChoix::est_ouvert;
        let _: fn(&ic::menu_choix::MenuChoix) -> Option<usize> = ic::menu_choix::MenuChoix::active;
        let _: fn(&mut ic::menu_choix::MenuChoix, &[ic::menu_choix::Ligne]) =
            ic::menu_choix::MenuChoix::ouvrir;
        let _: fn(&mut ic::menu_choix::MenuChoix) = ic::menu_choix::MenuChoix::fermer;
        let _: fn(&mut ic::menu_choix::MenuChoix, &[ic::menu_choix::Ligne]) =
            ic::menu_choix::MenuChoix::basculer;
        let _: fn(&egui::Ui, &[ic::menu_choix::Ligne]) -> f32 = ic::menu_choix::largeur_menu;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            &mut ic::menu_choix::MenuChoix,
            egui::Id,
            egui::Rect,
            &[ic::menu_choix::Ligne],
            &str,
        ) -> Option<ic::menu_choix::Resultat> = ic::menu_choix::afficher;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [f32; 3] = [
            ic::menu_choix::LIGNE_DOUBLE,
            ic::menu_choix::ECART_ANCRE,
            ic::menu_choix::MARGE_FENETRE,
        ];
    }

    #[test]
    fn les_champs_restent() {
        let _ = |v: &ic::menu_choix::Ligne| {
            let ic::menu_choix::Ligne {
                cle,
                logo,
                lettre,
                couleur,
                texte,
                sous_texte,
                coche,
                grise,
            } = v;
            let _: (
                &String,
                &Option<char>,
                &Option<char>,
                &Option<ic::Rgb>,
                &String,
                &Option<String>,
                &bool,
                &bool,
            ) = (cle, logo, lettre, couleur, texte, sous_texte, coche, grise);
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::menu_choix::Touche as E;
            let _ = |e: ic::menu_choix::Touche| match e {
                E::Haut | E::Bas | E::Debut | E::Fin | E::Entree | E::Echap => {}
            };
        }
        {
            use ic::menu_choix::Effet as E;
            let _ = |e: ic::menu_choix::Effet| match e {
                E::Rien | E::Fermer => {}
                E::Active(a0) => {
                    let _: usize = a0;
                }
                E::Choisir(a0) => {
                    let _: usize = a0;
                }
            };
        }
        {
            use ic::menu_choix::Resultat as E;
            let _ = |e: ic::menu_choix::Resultat| match e {
                E::Ferme => {}
                E::Choisi(a0) => {
                    let _: usize = a0;
                }
            };
        }
    }
}
