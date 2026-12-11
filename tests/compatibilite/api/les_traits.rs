//! Ce que chaque type public sait faire (se copier, se comparer, passer d'un fil à l'autre,
//! servir sous `catch_unwind`) : un logiciel peut s'en servir sans l'écrire.

use std::fmt::Debug;
use std::hash::Hash;
use std::panic::{RefUnwindSafe, UnwindSafe};

use interface_commune as ic;

/// Ces types ont tous ces traits (le programme ne se compile plus, sinon).
macro_rules! savent {
    ($nom:ident : $($borne:ident)+ => $($type:ty),+) => {
        #[test]
        fn $nom() {
            fn tient<T: $($borne +)+>() {}
            $(tient::<$type>();)+
        }
    };
}

savent!(groupe_1: Clone Debug Default Eq Send Sync UnwindSafe RefUnwindSafe =>
    ic::textes::Textes,
    ic::theme::ChoixWindows,
    ic::horloge::Reveil,
    ic::horloge::AuClic,
    ic::EtatMiseAJour
);

savent!(groupe_2: Clone Debug Default PartialEq Send Sync UnwindSafe RefUnwindSafe =>
    ic::briques::PlusAppareil,
    ic::toutes_faites::Champ,
    ic::toutes_faites::Choix,
    ic::toutes_faites::Lecture
);

savent!(groupe_3: Copy Debug Default Eq Send Sync UnwindSafe RefUnwindSafe =>
    ic::briques::EtatCase,
    ic::briques::Ton,
    ic::fenetres::Ouvert,
    ic::fenetres::Garde,
    ic::fenetres::Appuis,
    ic::menu_choix::MenuChoix,
    ic::seuils::ReponseSeuils,
    ic::sonde::Delais,
    ic::textes::Langue,
    ic::horloge::Niveau,
    ic::systeme::Ressources,
    ic::volet::MemoireEgui,
    ic::volet::ImagesAuRepos,
    ic::zone::FinDeSession,
    ic::FenetrePrincipale
);

savent!(groupe_4: Copy Debug Default PartialEq Send Sync UnwindSafe RefUnwindSafe =>
    ic::briques::Case,
    ic::capture::Options,
    ic::place::PlacementVolet
);

savent!(groupe_5: Copy Debug Eq Hash Send Sync UnwindSafe RefUnwindSafe =>
    ic::signaler::Ecran,
    ic::zone::Bouton,
    ic::zone::Message
);

savent!(groupe_6: Clone Debug Default Send Sync UnwindSafe RefUnwindSafe =>
    ic::fenetres::Pertes,
    ic::place::SuiviDePlace,
    ic::toutes_faites::Simple,
    ic::Communs
);

savent!(groupe_7: Clone Debug Eq Send Sync UnwindSafe RefUnwindSafe =>
    ic::alerte::Confirmation,
    ic::bandeau::Bandeau,
    ic::capture::Image,
    ic::fenetres::Demande,
    ic::fenetres::Perte,
    ic::fenetres::Evenement,
    ic::fenetres::Fin,
    ic::menu::Ligne,
    ic::menu::Choix,
    ic::menu::Action,
    ic::surface::Choisi,
    ic::verification::Absent,
    ic::signaler::Geste,
    ic::zone::Evenement,
    ic::zone::LigneMenu,
    ic::zone::Image,
    ic::zone::SuiteDuGeste,
    ic::Etat,
    ic::Credit
);

savent!(groupe_8: Clone Debug PartialEq Send Sync UnwindSafe RefUnwindSafe =>
    ic::briques::Pastille,
    ic::briques::Brique,
    ic::briques::Geste,
    ic::menu_choix::Ligne,
    ic::parametres::modele::Page,
    ic::parametres::modele::Valeur,
    ic::theme::Palette,
    ic::toutes_faites::Bouton,
    ic::toutes_faites::Clic,
    ic::toutes_faites::Reponse,
    ic::toutes_faites::ReponseLecture
);

savent!(groupe_9: Copy Debug Default Send Sync UnwindSafe RefUnwindSafe =>
    ic::seuils::Options<'static>
);

savent!(groupe_10: Copy Debug Eq Send Sync UnwindSafe RefUnwindSafe =>
    ic::briques::Badge,
    ic::clics::Evenement,
    ic::clics::Geste,
    ic::clics::Suite,
    ic::dessin::Genre,
    ic::dessin::Saisie,
    ic::fenetres::Clic,
    ic::fenetres::Aiguillage,
    ic::fenetres::Reprise,
    ic::fenetres::Suite,
    ic::fenetres::DejaMontree,
    ic::fenetres::Mesure,
    ic::menu_choix::Touche,
    ic::menu_choix::Effet,
    ic::menu_choix::Resultat,
    ic::parametres::TonMiseAJour,
    ic::pastilles::Marque,
    ic::place::Cote,
    ic::place::Retenue,
    ic::theme::Rgb,
    ic::theme::Surface,
    ic::horloge::MessageWindows,
    ic::signaler::BoutonSignaler,
    ic::GenreEtat
);

savent!(groupe_11: Copy Debug PartialEq Send Sync UnwindSafe RefUnwindSafe =>
    ic::briques::ImageAppareil,
    ic::theme::Image
);

savent!(groupe_12: Clone Debug Default PartialEq Send Sync =>
    ic::parametres::modele::Retour
);

savent!(groupe_13: Clone Debug Send Sync UnwindSafe RefUnwindSafe =>
    ic::autres_fenetres::Ouverture,
    ic::Identite
);

savent!(groupe_14: Clone Default Send Sync UnwindSafe RefUnwindSafe =>
    ic::autres_fenetres::AutresFenetres
);

savent!(groupe_15: Copy Debug Send Sync UnwindSafe RefUnwindSafe =>
    ic::seuils::Zone<'static>,
    ic::volet::ImageVue
);

savent!(groupe_16: Debug Default Send Sync UnwindSafe RefUnwindSafe =>
    ic::clics::Clics,
    ic::fenetres::NonLues,
    ic::signaler::EtatSignaler
);

savent!(groupe_17: Clone Debug PartialEq Send Sync =>
    ic::parametres::modele::Instantane,
    ic::parametres::modele::Annulable,
    ic::parametres::modele::AConfirmer
);

savent!(groupe_18: Clone Send Sync UnwindSafe RefUnwindSafe =>
    ic::fenetres::Demandes,
    ic::toutes_faites::Poignee<ic::toutes_faites::Simple>,
    ic::horloge::Poste
);

savent!(groupe_19: Default Send Sync UnwindSafe RefUnwindSafe =>
    ic::fenetres::Liens,
    ic::toutes_faites::EtatLecture,
    ic::systeme::Reveil
);

savent!(groupe_20: Debug Default Send Sync =>
    ic::parametres::modele::Annulation,
    ic::parametres::modele::Confirmation
);

savent!(groupe_21: Send Sync UnwindSafe RefUnwindSafe =>
    ic::apparence::EcouteDeWindows,
    ic::apparence::Apparence,
    ic::autres_fenetres::Cadre<'static>,
    ic::parametres::Contexte<'static>,
    ic::sonde::Fil,
    ic::sonde::Inscription,
    ic::sonde::Imbriquee,
    ic::sonde::Surveillance,
    ic::sonde::Creation
);

savent!(groupe_22: Default Send Sync =>
    ic::toutes_faites::EtatSimple
);

savent!(groupe_23: Send UnwindSafe RefUnwindSafe =>
    ic::fenetres::Reception
);

savent!(groupe_24: Send Sync =>
    ic::parametres::fenetre::ContenuParametres,
    ic::parametres::Parametres,
    ic::volet::Veilleur,
    ic::zone::Aiguilleur,
    ic::zone::FenetresCommunes
);

savent!(groupe_25: UnwindSafe RefUnwindSafe =>
    ic::horloge::Unique
);

savent!(groupe_26: Send =>
    ic::fenetres::GardeDuFil
);
