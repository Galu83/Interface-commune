//! La racine : les types que chaque logiciel remplit, les clés et les textes.

/// `interface_commune`.
mod racine {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(&str, &str, char) -> ic::Page = ic::Page::new;
        let _: fn(ic::Page, &[&str]) -> ic::Page = ic::Page::avec_mots;
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::Identite| {
            let ic::Identite {
                nom,
                version,
                licence,
                description,
                icone,
                logo,
            } = v;
            let _: (
                &String,
                &String,
                &String,
                &String,
                &fn(u32, bool) -> Vec<u8>,
                &Option<ic::FaireLogo>,
            ) = (nom, version, licence, description, icone, logo);
        };
        let _ = |v: &ic::Etat| {
            let ic::Etat {
                genre,
                titre,
                ligne,
                detail,
            } = v;
            let _: (&ic::GenreEtat, &String, &String, &Option<String>) = (genre, titre, ligne, detail);
        };
        let _ = |v: &ic::Credit| {
            let ic::Credit { nom, licence } = v;
            let _: (&String, &String) = (nom, licence);
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::Communs| {
            let ic::Communs {
                demarrage,
                demarrage_bloque,
                langue,
                notifications,
                notifications_essai,
                journal_detaille,
                journal_effacable,
                mise_a_jour,
                derniere_recherche,
                dossier_installateurs,
                dossier_fixe,
                dossier_automatique,
                recherches,
                fichier_licences,
                nouveautes,
                credits,
            } = v;
            let _: (
                &Option<bool>,
                &Option<String>,
                &Option<(String, Vec<String>)>,
                &Option<bool>,
                &bool,
                &Option<bool>,
                &bool,
                &ic::EtatMiseAJour,
                &Option<String>,
                &String,
                &bool,
                &Option<bool>,
                &Option<bool>,
                &bool,
                &Vec<String>,
                &Vec<ic::Credit>,
            ) = (
                demarrage,
                demarrage_bloque,
                langue,
                notifications,
                notifications_essai,
                journal_detaille,
                journal_effacable,
                mise_a_jour,
                derniere_recherche,
                dossier_installateurs,
                dossier_fixe,
                dossier_automatique,
                recherches,
                fichier_licences,
                nouveautes,
                credits,
            );
        };
    }

    #[test]
    fn les_champs_restent_3() {
        let _ = |v: &ic::FenetrePrincipale| {
            let ic::FenetrePrincipale { clic_gauche } = v;
            let _: &bool = clic_gauche;
        };
        let _ = |v: &ic::Page| {
            let ic::Page {
                cle,
                titre,
                icone,
                mots,
            } = v;
            let _: (&String, &String, &char, &Vec<String>) = (cle, titre, icone, mots);
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::GenreEtat as E;
            let _ = |e: ic::GenreEtat| match e {
                E::Pret | E::EnCours | E::Attention | E::Probleme => {}
            };
        }
        {
            use ic::EtatMiseAJour as E;
            let _ = |e: ic::EtatMiseAJour| match e {
                E::Inconnu | E::AJour | E::Recherche | E::Coupee => {}
                E::Prete(a0) => {
                    let _: String = a0;
                }
                E::Erreur(a0) => {
                    let _: String = a0;
                }
                E::Information(a0) => {
                    let _: String = a0;
                }
            };
        }
        {
            use ic::IssueConfirmation as E;
            let _ = |e: ic::IssueConfirmation| match e {
                E::Conservee | E::Rendue => {}
            };
        }
        {
            use ic::Valeur as E;
            let _ = |e: ic::Valeur| match e {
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
    }

    #[test]
    fn les_types_restent() {
        let _: fn(ic::Instantane) -> ic::Instantane = |x| x;
        let _: fn(ic::Page) -> ic::Page = |x| x;
        let _: fn(ic::Valeur) -> ic::Valeur = |x| x;
        let _: fn(ic::IssueConfirmation) -> ic::IssueConfirmation = |x| x;
        let _: fn(ic::Langue) -> ic::Langue = |x| x;
        let _: fn(ic::Textes) -> ic::Textes = |x| x;
        let _: fn(ic::Palette) -> ic::Palette = |x| x;
        let _: fn(ic::Rgb) -> ic::Rgb = |x| x;
        let _: fn(&ic::FaireLogo) -> &fn(u32) -> Option<Vec<u8>> = |x| x;
    }
}

/// `interface_commune::cles`.
mod cles {
    use interface_commune as ic;

    #[test]
    fn les_constantes_restent() {
        let _: [&str; 14] = [
            ic::cles::DEMARRAGE,
            ic::cles::LANGUE,
            ic::cles::NOTIFICATIONS,
            ic::cles::NOTIFICATIONS_ESSAYER,
            ic::cles::JOURNAL_DETAILLE,
            ic::cles::JOURNAL_EFFACER,
            ic::cles::JOURNAL,
            ic::cles::RETABLIR,
            ic::cles::DOSSIER,
            ic::cles::INSTALLER,
            ic::cles::REDEMARRER,
            ic::cles::RECHERCHES,
            ic::cles::DOSSIER_AUTO,
            ic::cles::LICENCES,
        ];
    }
}

/// `interface_commune::textes`.
mod textes {
    use interface_commune as ic;

    #[test]
    fn les_fonctions_restent() {
        let _: fn(ic::Langue) -> &'static ic::Textes = ic::textes::Textes::de;
        let _: fn(&str, &[&str]) -> String = ic::textes::remplir;
    }

    #[test]
    fn les_constantes_restent() {
        let _: [ic::Textes; 2] = [ic::textes::FRANCAIS, ic::textes::ANGLAIS];
    }

    #[test]
    fn les_champs_restent_1() {
        let _ = |v: &ic::textes::Textes| {
            let _: [&'static str; 50] = [
                v.parametres,
                v.parametres_de,
                v.rechercher_mise_a_jour,
                v.quitter,
                v.ouvrir_le_journal,
                v.ouvrir_le_logiciel,
                v.version,
                v.accueil,
                v.general,
                v.mise_a_jour,
                v.a_propos,
                v.rechercher_un_parametre,
                v.active,
                v.desactive,
                v.modifie,
                v.annuler,
                v.fermer,
                v.confirmer,
                v.redemarrer_maintenant,
                v.retour,
                v.conserver_question,
                v.conserver_retour,
                v.conserver,
                v.revenir,
                v.demarrer_avec_windows,
                v.demarrer_explication,
                v.langue,
                v.langue_explication,
                v.notifications,
                v.notifications_explication,
                v.essayer,
                v.journal,
                v.journal_explication,
                v.journal_detaille,
                v.journal_detaille_explication,
                v.effacer_le_journal,
                v.effacer_journal_question,
                v.effacer_journal_explication,
                v.oui_effacer,
                v.remise_a_zero,
                v.retablir,
                v.retablir_explication,
                v.retablir_bouton,
                v.retablir_question,
                v.retablir_question_explication,
                v.non,
                v.oui_retablir,
                v.maj_pas_cherche,
                v.maj_a_jour,
                v.maj_recherche,
            ];
        };
    }

    #[test]
    fn les_champs_restent_2() {
        let _ = |v: &ic::textes::Textes| {
            let _: [&'static str; 44] = [
                v.maj_prete,
                v.maj_erreur,
                v.derniere_recherche,
                v.version_actuelle,
                v.installer_maintenant,
                v.nouveautes,
                v.reglages,
                v.dossier_installateurs,
                v.choisir,
                v.changer_raccourci,
                v.appuyer_touches,
                v.licence,
                v.sous_licence,
                v.credits,
                v.voir_licences,
                v.chercher_mises_a_jour,
                v.recherches_coupees,
                v.recherches_automatique,
                v.recherches_dossier,
                v.automatique,
                v.maj_coupee,
                v.prete_titre,
                v.prete_explication,
                v.plus_tard,
                v.signaler_titre,
                v.signaler_question,
                v.signaler_rien_envoye,
                v.signaler_indice,
                v.signaler_limite,
                v.signaler_continuer,
                v.signaler_annuler,
                v.signaler_preparation,
                v.signaler_echec,
                v.signaler_rapport,
                v.signaler_relire,
                v.signaler_copier,
                v.signaler_copie,
                v.signaler_copie_refusee,
                v.signaler_enregistrer,
                v.signaler_enregistre,
                v.signaler_enregistrement_refuse,
                v.signaler_fichier,
                v.signaler_genre_fichier,
                v.aucun_parametre_trouve,
            ];
        };
    }

    #[test]
    fn les_variantes_restent() {
        {
            use ic::textes::Langue as E;
            let _ = |e: ic::textes::Langue| match e {
                E::Francais | E::Anglais => {}
            };
        }
    }
}
