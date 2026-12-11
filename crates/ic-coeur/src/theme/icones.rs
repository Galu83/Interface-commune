//! Les icônes communes : des caractères de Segoe Fluent Icons (Windows 11), qui existent
//! aussi dans Segoe MDL2 Assets (Windows 10, le repli). Un test vérifie chacune dans les deux
//! polices. Les icônes de « Paramètres », « Mise à jour » et « À propos » sont les mêmes dans
//! tous les logiciels (règles : interface Windows 11, points 7 et 10).
//!
//! Un logiciel ajoute les siennes dans son propre fichier d'icônes, et les fait vérifier par
//! `interface_commune::verification`. Le contrôle des polices reste dans la bibliothèque
//! (`tests/polices.rs`) : il lit les polices du disque.

/// « Paramètres » (petit menu, roue dentée en haut à droite du volet) et la page « Général » : la roue dentée.
pub const REGLAGES: char = '\u{E713}';
/// « Rechercher une mise à jour » et la page « Mise à jour » : les deux flèches en cercle
/// de Windows Update. Aussi l'état « en cours ».
pub const MISE_A_JOUR: char = '\u{E895}';
/// La page « À propos », une information.
pub const A_PROPOS: char = '\u{E946}';
/// « Quitter ».
pub(crate) const QUITTER: char = '\u{E7E8}';
/// La page « Accueil ».
pub const ACCUEIL: char = '\u{E80F}';
/// État « prêt », et le choix actif d'une liste.
pub const COCHE: char = '\u{E73E}';
/// État « à regarder » (orange).
pub(crate) const ATTENTION: char = '\u{E7BA}';
/// État « problème » (rouge).
pub(crate) const PROBLEME: char = '\u{E783}';
/// « Ouvrir le journal ».
pub const JOURNAL: char = '\u{E8A5}';
/// Le dossier des installateurs.
pub const DOSSIER: char = '\u{E8B7}';
/// « Installer maintenant ».
pub const INSTALLER: char = '\u{E896}';
/// « Démarrer avec Windows ».
pub const DEMARRAGE: char = '\u{E768}';
/// « Langue ».
pub const LANGUE: char = '\u{E774}';
/// « Notifications ».
pub const NOTIFICATIONS: char = '\u{EA8F}';
/// « Rétablir les réglages par défaut », « Redémarrer maintenant ».
pub const RETABLIR: char = '\u{E72C}';
/// « Annuler » (la bulle après un changement).
pub const ANNULER: char = '\u{E7A7}';
/// Fermer une bulle ou un bandeau.
pub const FERMER: char = '\u{E711}';
/// « Rechercher un paramètre ».
pub(crate) const RECHERCHER: char = '\u{E721}';
/// Le chevron « › » d'une carte qui ouvre une sous-page.
pub const CHEVRON: char = '\u{E76C}';
/// Le retour d'une sous-page à sa page.
pub const RETOUR: char = '\u{E72B}';
/// La licence et les crédits.
pub const LICENCE: char = '\u{E8D7}';

/// Un raccourci clavier.
pub const CLAVIER: char = '\u{E765}';
/// Un appareil en charge : l'éclair devant son niveau (volet).
pub const ECLAIR: char = '\u{E945}';

/// Un écran en veille : la lune d'un choix illustré du volet.
pub const LUNE: char = '\u{E708}';

/// « Ouvrir `<logiciel>` », en tête du petit menu (fenêtre principale).
pub(crate) const OUVRIR: char = '\u{E8A7}';

/// La prise d'un écran que le PC ne voit pas (case « pas vue » d'un choix illustré), barrée
/// par la bibliothèque : « débranché ».
pub const DEBRANCHE: char = '\u{ECF0}';

/// Toutes les icônes communes, pour le contrôle des polices.
pub const TOUTES: [char; 26] = [
    REGLAGES,
    OUVRIR,
    MISE_A_JOUR,
    A_PROPOS,
    QUITTER,
    ACCUEIL,
    COCHE,
    ATTENTION,
    PROBLEME,
    JOURNAL,
    DOSSIER,
    INSTALLER,
    DEMARRAGE,
    LANGUE,
    NOTIFICATIONS,
    RETABLIR,
    ANNULER,
    FERMER,
    RECHERCHER,
    CHEVRON,
    RETOUR,
    LICENCE,
    CLAVIER,
    ECLAIR,
    LUNE,
    DEBRANCHE,
];
