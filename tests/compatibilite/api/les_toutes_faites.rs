//! Les fenêtres toutes faites.

/// `interface_commune::toutes_faites`.
mod toutes_faites {
    use interface_commune as ic;
    use std::time::Instant;

    #[test]
    fn les_fonctions_restent_1() {
        let _: fn(
            &ic::toutes_faites::Poignee<ic::toutes_faites::Simple>,
            fn(&mut ic::toutes_faites::Simple),
        ) = ic::toutes_faites::Poignee::changer;
        let _: fn(&ic::toutes_faites::Poignee<ic::toutes_faites::Simple>) =
            ic::toutes_faites::Poignee::fermer;
        let _: fn(&ic::toutes_faites::Poignee<ic::toutes_faites::Simple>) -> bool =
            ic::toutes_faites::Poignee::ouverte;
        let _: fn(&ic::toutes_faites::Poignee<ic::toutes_faites::Simple>) -> Option<Instant> =
            ic::toutes_faites::Poignee::montree_depuis;
        let _: fn(&ic::toutes_faites::Poignee<ic::toutes_faites::Simple>) -> &str =
            ic::toutes_faites::Poignee::cle;
        let _: fn(&str, &str) -> ic::toutes_faites::Bouton = ic::toutes_faites::Bouton::new;
        let _: fn(ic::toutes_faites::Bouton) -> ic::toutes_faites::Bouton = ic::toutes_faites::Bouton::accent;
        let _: fn(ic::toutes_faites::Bouton) -> ic::toutes_faites::Bouton = ic::toutes_faites::Bouton::danger;
        let _: fn(ic::toutes_faites::Bouton, char) -> ic::toutes_faites::Bouton =
            ic::toutes_faites::Bouton::glyphe;
        let _: fn(ic::toutes_faites::Bouton) -> ic::toutes_faites::Bouton =
            ic::toutes_faites::Bouton::inactif;
        let _: fn(ic::toutes_faites::Bouton, &str) -> ic::toutes_faites::Bouton =
            ic::toutes_faites::Bouton::confirmer;
        let _: fn(&ic::Identite, &ic::Textes, &str, &[String]) -> ic::toutes_faites::Simple =
            ic::toutes_faites::Simple::version_prete;
        let _: fn(&ic::toutes_faites::Simple) -> f32 = ic::toutes_faites::Simple::largeur;
        let _: fn(&ic::toutes_faites::Simple) -> f32 = ic::toutes_faites::Simple::largeur_fenetre;
        let _: fn(&ic::toutes_faites::EtatSimple) -> Option<&str> = ic::toutes_faites::EtatSimple::champ;
        let _: fn(&ic::toutes_faites::EtatSimple) -> Option<&str> = ic::toutes_faites::EtatSimple::choix;
        let _: fn(&ic::toutes_faites::EtatSimple) -> Option<&str> =
            ic::toutes_faites::EtatSimple::confirmation;
        let _: fn(&mut ic::toutes_faites::EtatSimple) -> bool = ic::toutes_faites::EtatSimple::abandonner;
        let _: fn(&mut egui::Ui, &ic::Palette, f32) = ic::toutes_faites::barre_avancement;
    }

    #[test]
    fn les_fonctions_restent_2() {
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
        let _: fn(&str) -> ic::toutes_faites::Lecture = ic::toutes_faites::Lecture::de;
        let _: fn(&ic::toutes_faites::Lecture, usize) -> Option<usize> =
            ic::toutes_faites::Lecture::mot_au_caractere;
        let _: fn(&str) -> Vec<[u32; 2]> = ic::toutes_faites::mots;
        let _: fn(
            &mut egui::Ui,
            &ic::Palette,
            &ic::toutes_faites::Lecture,
            &mut ic::toutes_faites::EtatLecture,
        ) -> Option<usize> = ic::toutes_faites::dessiner_lecture;
        let _: fn(
            &ic::autres_fenetres::AutresFenetres,
            &str,
            ic::autres_fenetres::Ouverture,
            ic::toutes_faites::Lecture,
            Option<ic::toutes_faites::BarreLecture>,
            fn(ic::toutes_faites::ReponseLecture),
        ) -> Option<ic::toutes_faites::FenetreLecture> = ic::toutes_faites::ouvrir_lecture;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [f32; 2] = [ic::toutes_faites::HAUTEUR_MAX, ic::toutes_faites::LARGEUR_SIMPLE];
        let _: &str = ic::toutes_faites::PLUS_TARD;
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::toutes_faites::Bouton| {
            let ic::toutes_faites::Bouton {
                cle,
                texte,
                glyphe,
                genre,
                actif,
                confirmer,
            } = v;
            let _: (
                &String,
                &String,
                &Option<char>,
                &ic::dessin::Genre,
                &bool,
                &String,
            ) = (cle, texte, glyphe, genre, actif, confirmer);
        };
        let _ = |v: &ic::toutes_faites::Champ| {
            let ic::toutes_faites::Champ { cle, libelle, valeur } = v;
            let _: (&String, &String, &String) = (cle, libelle, valeur);
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::toutes_faites::Choix| {
            let ic::toutes_faites::Choix {
                cle,
                libelle,
                valeur,
                options,
            } = v;
            let _: (&String, &String, &String, &Vec<(String, String)>) = (cle, libelle, valeur, options);
        };
    }

    #[test]
    fn les_champs_restent_3() {
        let _ = |v: &ic::toutes_faites::Simple| {
            let ic::toutes_faites::Simple {
                titre,
                sous_titre,
                logo,
                nouveautes,
                statut,
                ton,
                barre,
                detail,
                champ,
                choix,
                boutons,
                largeur,
            } = v;
            let _: (
                &String,
                &String,
                &Option<ic::FaireLogo>,
                &String,
                &String,
                &ic::briques::Ton,
                &Option<f32>,
                &String,
                &Option<ic::toutes_faites::Champ>,
                &Option<ic::toutes_faites::Choix>,
                &Vec<ic::toutes_faites::Bouton>,
                &f32,
            ) = (
                titre, sous_titre, logo, nouveautes, statut, ton, barre, detail, champ, choix, boutons,
                largeur,
            );
        };
        let _ = |v: &ic::toutes_faites::Clic| {
            let ic::toutes_faites::Clic { cle, champ, choix } = v;
            let _: (&String, &Option<String>, &Option<String>) = (cle, champ, choix);
        };
    }

    #[test]
    fn les_champs_restent_4() {
        let _ = |v: &ic::toutes_faites::EtatSimple| {
            let ic::toutes_faites::EtatSimple {
                hauteur,
                boutons_dessines,
                ..
            } = v;
            let _: (&f32, &Vec<(String, egui::Rect)>) = (hauteur, boutons_dessines);
        };
        let _ = |v: &ic::toutes_faites::Lecture| {
            let ic::toutes_faites::Lecture {
                texte,
                mots,
                mot,
                taille,
                surlignage,
                opacite,
            } = v;
            let _: (&String, &Vec<[u32; 2]>, &Option<usize>, &f32, &ic::Rgb, &f32) =
                (texte, mots, mot, taille, surlignage, opacite);
        };
    }

    #[test]
    fn les_champs_restent_5() {
        let _ = |v: &ic::toutes_faites::EtatLecture| {
            let ic::toutes_faites::EtatLecture { mot_vu, zone_vue, .. } = v;
            let _: (&Option<egui::Rect>, &Option<egui::Rect>) = (mot_vu, zone_vue);
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::toutes_faites::Reponse as E;
            let _ = |e: ic::toutes_faites::Reponse| match e {
                E::Fermee => {}
                E::Clic(a0) => {
                    let _: ic::toutes_faites::Clic = a0;
                }
            };
        }
        {
            use ic::toutes_faites::ReponseLecture as E;
            let _ = |e: ic::toutes_faites::ReponseLecture| match e {
                E::Fermee => {}
                E::Mot(a0) => {
                    let _: usize = a0;
                }
            };
        }
    }

    #[test]
    fn les_types_restent() {
        let _: fn(ic::toutes_faites::Ton) -> ic::briques::Ton = |x| x;
        let _: fn(
            &ic::toutes_faites::FenetreSimple,
        ) -> &ic::toutes_faites::Poignee<ic::toutes_faites::Simple> = |x| x;
        let _: fn(
            &ic::toutes_faites::FenetreLecture,
        ) -> &ic::toutes_faites::Poignee<ic::toutes_faites::Lecture> = |x| x;
        let _: fn(&ic::toutes_faites::BarreLecture) -> &Box<dyn FnMut(&mut egui::Ui, &ic::Palette) + Send> =
            |x| x;
    }
}
