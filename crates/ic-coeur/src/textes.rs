//! Tous les mots que la bibliothèque écrit elle-même (petit menu, volet, Paramètres), en
//! français et en anglais (bloc B, `docs/ORGANIGRAMME.md` §3.1). Aucun texte en dur : un
//! logiciel choisit une langue (`Reglages::textes`, dans `interface-commune`), ou donne les siens
//! en partant d'une des deux (`Textes { quitter: "…", ..textes::FRANCAIS }`).
//!
//! Les modèles qui contiennent `{}` reçoivent leurs valeurs dans l'ordre ([`remplir`]).
//!
//! Ici aussi, parce que c'est du texte et rien d'autre :
//! - les raccourcis en toutes lettres ([`lisible`]) ;
//! - l'espace insécable (`INSECABLE`) : avant chaque unité (C-98, [`avec_unite`]), et autour
//!   des guillemets et devant « : ; ! ? » ([`insecables`]).
//!
//! `interface-commune` reprend ces éléments à leurs chemins d'aujourd'hui (`textes`,
//! `touches::lisible`, `dessin::insecables`).

mod catalogue;
#[cfg(test)]
mod essais;
mod raccourcis;

pub use catalogue::{ANGLAIS, FRANCAIS};
pub use raccourcis::lisible;

/// Les langues livrées avec la bibliothèque.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Langue {
    /// Le français ([`FRANCAIS`]), par défaut.
    #[default]
    Francais,
    /// L'anglais ([`ANGLAIS`]).
    Anglais,
}

/// Les textes communs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Textes {
    // Petit menu et volet
    /// « Paramètres » : la ligne du petit menu, et le nom de la roue dentée du volet.
    pub parametres: &'static str,
    /// La barre de titre des Paramètres : « Paramètres de {} » (le nom du logiciel).
    pub parametres_de: &'static str,
    /// « Rechercher une mise à jour » : la ligne du petit menu, et le bouton de la page « Mise à
    /// jour ».
    pub rechercher_mise_a_jour: &'static str,
    /// « Quitter » : la dernière ligne du petit menu.
    pub quitter: &'static str,
    /// « Ouvrir le journal » : la ligne du petit menu, et le bouton de la page « Général ».
    pub ouvrir_le_journal: &'static str,
    /// La première ligne du petit menu, en gras, quand le logiciel a une fenêtre principale :
    /// « Ouvrir {} » (le nom du logiciel).
    pub ouvrir_le_logiciel: &'static str,
    /// « Version {} » (le numéro).
    pub version: &'static str,

    // Navigation
    /// « Accueil » : le nom de la page, facultative, en haut de la navigation.
    pub accueil: &'static str,
    /// « Général » : le nom de la page.
    pub general: &'static str,
    /// « Mise à jour » : le nom de la page.
    pub mise_a_jour: &'static str,
    /// « À propos » : le nom de la page.
    pub a_propos: &'static str,
    /// « Rechercher un paramètre » : l'indice du champ de recherche vide.
    pub rechercher_un_parametre: &'static str,
    /// À la place des pages, quand aucune ne contient ce qui est tapé.
    pub aucun_parametre_trouve: &'static str,

    // Contrôles
    /// « Activé » : écrit à côté d'un interrupteur.
    pub active: &'static str,
    /// « Désactivé » : écrit à côté d'un interrupteur.
    pub desactive: &'static str,
    /// La bulle après un changement : « « {} » modifié. » (le titre du réglage).
    pub modifie: &'static str,
    /// « Annuler » : le bouton de la bulle après un changement.
    pub annuler: &'static str,
    /// « Fermer » : le nom de la croix d'une bulle, et le bouton du rapport à relire.
    pub fermer: &'static str,
    /// Le bouton d'une action qui demande confirmation, au second temps.
    pub confirmer: &'static str,
    /// « Redémarrer maintenant » : le bouton du bandeau, quand un réglage le demande.
    pub redemarrer_maintenant: &'static str,
    /// « Retour » : le nom de la flèche qui quitte une sous-page.
    pub retour: &'static str,
    /// « Conserver ces modifications ? » : la question, après un changement à confirmer.
    pub conserver_question: &'static str,
    /// La ligne de son compte à rebours : « Retour au réglage d'avant dans {} s » (les secondes qui
    /// restent).
    pub conserver_retour: &'static str,
    /// Son bouton qui garde le changement.
    pub conserver: &'static str,
    /// Son bouton qui remet le réglage d'avant.
    pub revenir: &'static str,

    // Page Général
    /// « Démarrer avec Windows » : le titre de la carte.
    pub demarrer_avec_windows: &'static str,
    /// Ce que fait « Démarrer avec Windows ».
    pub demarrer_explication: &'static str,
    /// « Langue » : le titre de la carte.
    pub langue: &'static str,
    /// Ce que change « Langue ».
    pub langue_explication: &'static str,
    /// « Notifications » : le titre de la carte.
    pub notifications: &'static str,
    /// Ce que fait « Notifications ».
    pub notifications_explication: &'static str,
    /// Le bouton « Essayer » de la carte « Notifications ».
    pub essayer: &'static str,
    /// « Journal » : le titre de la carte.
    pub journal: &'static str,
    /// À quoi sert le journal.
    pub journal_explication: &'static str,
    /// « Journal détaillé (dépannage) » : le titre de l'interrupteur.
    pub journal_detaille: &'static str,
    /// Ce que fait « Journal détaillé ».
    pub journal_detaille_explication: &'static str,
    /// « Effacer le journal » : le bouton.
    pub effacer_le_journal: &'static str,
    /// La question de confirmation avant d'effacer le journal.
    pub effacer_journal_question: &'static str,
    /// Ce qui sera perdu, sous cette question.
    pub effacer_journal_explication: &'static str,
    /// La réponse qui efface le journal.
    pub oui_effacer: &'static str,
    /// « Remise à zéro » : le titre de la section.
    pub remise_a_zero: &'static str,
    /// « Rétablir les réglages par défaut » : le titre de la carte.
    pub retablir: &'static str,
    /// La phrase sous ce titre : une confirmation sera demandée.
    pub retablir_explication: &'static str,
    /// Le bouton de cette carte, qui pose la question.
    pub retablir_bouton: &'static str,
    /// La question de confirmation avant de rétablir les réglages.
    pub retablir_question: &'static str,
    /// Ce qui sera perdu, sous cette question, si le logiciel ne le dit pas lui-même
    /// (`Reglages::retablir_explication`).
    pub retablir_question_explication: &'static str,
    /// La réponse qui renonce, aux deux questions de confirmation.
    pub non: &'static str,
    /// La réponse qui rétablit les réglages.
    pub oui_retablir: &'static str,

    // Page Mise à jour
    /// Le titre de la page « Mise à jour » tant qu'aucune recherche n'a été faite.
    pub maj_pas_cherche: &'static str,
    /// Le même titre, quand il n'y a pas de version plus récente.
    pub maj_a_jour: &'static str,
    /// Le même titre, pendant une recherche.
    pub maj_recherche: &'static str,
    /// « Version {} disponible » (le numéro).
    pub maj_prete: &'static str,
    /// Le titre quand la recherche a échoué (la raison est en dessous, en gris).
    pub maj_erreur: &'static str,
    /// « Dernière recherche : {} » (la date, déjà écrite par le logiciel).
    pub derniere_recherche: &'static str,
    /// « Version actuelle : {} ».
    pub version_actuelle: &'static str,
    /// « Installer maintenant » : le bouton, quand une version est prête.
    pub installer_maintenant: &'static str,
    /// « Nouveautés » : le titre au-dessus de celles de la version prête.
    pub nouveautes: &'static str,
    /// « Réglages » : le titre de la section.
    pub reglages: &'static str,
    /// « Dossier des installateurs » : le titre de la carte.
    pub dossier_installateurs: &'static str,
    /// « Choisir… » : le bouton de cette carte.
    pub choisir: &'static str,
    /// Le bouton d'un champ de raccourci clavier.
    pub changer_raccourci: &'static str,
    /// Pendant la saisie d'un raccourci.
    pub appuyer_touches: &'static str,

    // Page À propos
    /// « Licence » : le titre de la carte.
    pub licence: &'static str,
    /// « {} est sous licence {}. » (le nom, la licence).
    pub sous_licence: &'static str,
    /// « Crédits » : le titre de la section des pièces empruntées.
    pub credits: &'static str,
    /// « Voir les licences » (le fichier complet des licences).
    pub voir_licences: &'static str,
    /// « Chercher les mises à jour » : le titre de l'interrupteur (page « Mise à jour »).
    pub chercher_mises_a_jour: &'static str,
    /// L'explication de cet interrupteur, quand il est coupé.
    pub recherches_coupees: &'static str,
    /// N'est plus affiché (redite de la carte du dossier) ; gardé pour la compatibilité.
    pub recherches_automatique: &'static str,
    /// N'est plus affiché (redite de la carte du dossier) ; gardé pour la compatibilité.
    pub recherches_dossier: &'static str,
    /// « Automatique » : le bouton de la carte du dossier des installateurs, qui le trouve seul.
    pub automatique: &'static str,
    /// Le titre de la page « Mise à jour » quand les recherches sont coupées.
    pub maj_coupee: &'static str,
    /// La fenêtre « `<Logiciel>` x.y.z est prête » : son titre (le nom, la version).
    pub prete_titre: &'static str,
    /// La phrase sous ce titre.
    pub prete_explication: &'static str,
    /// « Plus tard » : le bouton qui ferme cette fenêtre.
    pub plus_tard: &'static str,

    // Fenêtre « Signaler un problème »
    /// Sa barre de titre.
    pub signaler_titre: &'static str,
    /// Premier écran : sa question, en titre.
    pub signaler_question: &'static str,
    /// La phrase sous cette question : rien n'est envoyé.
    pub signaler_rien_envoye: &'static str,
    /// L'aide écrite dans le champ vide.
    pub signaler_indice: &'static str,
    /// La ligne qui dit que le champ est plein.
    pub signaler_limite: &'static str,
    /// Le bouton qui prépare le rapport.
    pub signaler_continuer: &'static str,
    /// Le bouton qui ferme la fenêtre, sur le premier écran.
    pub signaler_annuler: &'static str,
    /// Ce qui est écrit pendant que le logiciel prépare le rapport.
    pub signaler_preparation: &'static str,
    /// Ce qui est écrit quand le logiciel n'a pas pu préparer le rapport ; sa raison suit.
    pub signaler_echec: &'static str,
    /// Second écran : son titre.
    pub signaler_rapport: &'static str,
    /// La phrase sous ce titre : relire avant de partager.
    pub signaler_relire: &'static str,
    /// Le bouton qui copie tout le rapport.
    pub signaler_copier: &'static str,
    /// Ce qui est écrit quand la copie est faite.
    pub signaler_copie: &'static str,
    /// Ce qui est écrit quand Windows a refusé la copie.
    pub signaler_copie_refusee: &'static str,
    /// Le bouton qui enregistre le rapport dans un fichier.
    pub signaler_enregistrer: &'static str,
    /// Ce qui est écrit quand le rapport est enregistré.
    pub signaler_enregistre: &'static str,
    /// Ce qui est écrit quand le rapport n'a pas pu être enregistré.
    pub signaler_enregistrement_refuse: &'static str,
    /// Le nom proposé pour le fichier, sans « .txt » : « Signalement {} » (le nom du logiciel).
    pub signaler_fichier: &'static str,
    /// Ce que la boîte « Enregistrer sous » appelle un fichier texte.
    pub signaler_genre_fichier: &'static str,
}

impl Textes {
    /// Les textes d'une langue livrée.
    pub fn de(langue: Langue) -> &'static Textes {
        match langue {
            Langue::Francais => &FRANCAIS,
            Langue::Anglais => &ANGLAIS,
        }
    }
}

impl Default for Textes {
    fn default() -> Self {
        FRANCAIS
    }
}

/// Remplit les `{}` d'un modèle, dans l'ordre ; un `{}` de trop reste vide.
pub fn remplir(modele: &str, valeurs: &[&str]) -> String {
    let mut sortie = String::with_capacity(modele.len() + 16);
    let mut v = valeurs.iter();
    let mut reste = modele;
    while let Some((avant, apres)) = reste.split_once("{}") {
        sortie.push_str(avant);
        if let Some(x) = v.next() {
            sortie.push_str(x);
        }
        reste = apres;
    }
    sortie.push_str(reste);
    sortie
}

/// L'espace insécable (U+00A0). Entre un nombre et son unité (C-98 : « 15\u{a0}s »,
/// « 42\u{a0}% »), et là où la typographie française l'attend ([`insecables`]) : la ligne ne se
/// coupe jamais à cet endroit.
pub(crate) const INSECABLE: char = '\u{a0}';

/// Un nombre et son unité, séparés par l'espace insécable (C-98) : « 42\u{a0}% », « 15\u{a0}s ».
/// Sans unité, le nombre seul.
pub fn avec_unite(nombre: impl std::fmt::Display, unite: &str) -> String {
    if unite.is_empty() {
        nombre.to_string()
    } else {
        format!("{nombre}{INSECABLE}{unite}")
    }
}

/// Pour un texte qui passe à la ligne : les espaces collées aux guillemets et devant « : ; ! ? »
/// deviennent insécables, comme en typographie française (jamais un « » » seul en début de
/// ligne).
pub fn insecables(texte: &str) -> String {
    let mut s = String::with_capacity(texte.len());
    let mut car = texte.chars().peekable();
    let mut avant: Option<char> = None;
    while let Some(c) = car.next() {
        let colle = c == ' '
            && (avant == Some('«')
                || car
                    .peek()
                    .is_some_and(|n| matches!(n, '»' | ':' | ';' | '!' | '?')));
        s.push(if colle { INSECABLE } else { c });
        avant = Some(c);
    }
    s
}
