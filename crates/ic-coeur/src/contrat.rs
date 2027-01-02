//! Bloc A, le contrat (`docs/ORGANIGRAMME.md`, §3.1) : les types que le logiciel fournit à
//! l'interface commune ou reçoit d'elle, et qui ne dessinent pas.
//!
//! La crate `interface-commune` les reprend aux chemins d'aujourd'hui (`interface_commune::Identite`,
//! `interface_commune::cles`, `interface_commune::Valeur`, `interface_commune::horloge::Reveil`…) :
//! les logiciels ne voient pas ce module.
//!
//! Ce qui n'est pas ici, et pourquoi :
//! - les traits `Reglages` et `Logiciel` : leurs méthodes dessinent (egui), ils restent dans
//!   `interface-commune` (bloc F) ;
//! - `menu::Action` : sa fonction `Action::ouvrir_le_journal` prend les textes (`Textes`,
//!   bloc B) et une icône commune (`icones`, bloc C). Elle vit avec le petit menu, dans
//!   [`crate::gestes::menu`] (bloc D), et non ici.

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use crate::theme::{Palette, Rgb, Ton, couleur_du_ton, glyphe_du_ton};

#[cfg(test)]
mod essais;

/// Fait le logo à une taille (pixels) : RVBA, ou `None`.
pub type FaireLogo = fn(taille: u32) -> Option<Vec<u8>>;

/// Qui est le logiciel.
#[derive(Debug, Clone)]
pub struct Identite {
    /// Son nom (« KVMSoft ») : aussi l'éditeur, jamais un nom de personne.
    pub nom: String,
    /// Sa version, « x.y.z ».
    pub version: String,
    /// Sa licence, pour la page « À propos » (« MIT », « GPL-3.0 »…).
    pub licence: String,
    /// Une phrase qui dit ce qu'il fait (page « À propos »).
    pub description: String,
    /// Son icône près de l'horloge, dessinée : `taille` × `taille` pixels en BGRA (alpha non
    /// prémultiplié), lignes de haut en bas ; `barre_sombre` : la barre des tâches est
    /// sombre. Aussi l'icône des Paramètres (barre des tâches, Alt+Tab).
    pub icone: fn(taille: u32, barre_sombre: bool) -> Vec<u8>,
    /// Son vrai logo, en haut de la navigation des Paramètres et dans « À propos » :
    /// `taille` × `taille` pixels en RVBA (alpha non prémultiplié), ou `None` si le logo ne
    /// peut pas être fait à cette taille. Sans logo, l'icône sert (sur fond sombre si le
    /// thème l'est).
    pub logo: Option<FaireLogo>,
}

// Une fonction libre : une méthode se verrait dans l'API de la bibliothèque, à travers sa façade.
/// Le logo du logiciel à cette taille (pixels), en RVBA ; à défaut, l'icône. `None` si ni l'un
/// ni l'autre n'a la bonne taille.
pub fn logo_rvba(identite: &Identite, taille: u32, sombre: bool) -> Option<Vec<u8>> {
    let n = (taille as usize) * (taille as usize) * 4;
    if let Some(logo) = identite.logo {
        return logo(taille).filter(|px| px.len() == n);
    }
    let mut px = (identite.icone)(taille, sombre);
    if px.len() != n {
        return None;
    }
    for p in px.chunks_mut(4) {
        p.swap(0, 2);
    }
    Some(px)
}

/// L'état montré en haut du volet, en gros et en couleur (règles : point 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenreEtat {
    /// Vert.
    Pret,
    /// Orange : en cours.
    EnCours,
    /// Orange : à regarder.
    Attention,
    /// Rouge.
    Probleme,
}

/// Le ton d'un état : celui d'un bandeau ou d'un statut qui dit la même chose.
fn ton_de_l_etat(genre: GenreEtat) -> Ton {
    match genre {
        GenreEtat::Pret => Ton::Bon,
        GenreEtat::EnCours => Ton::EnCours,
        GenreEtat::Attention => Ton::Attention,
        GenreEtat::Probleme => Ton::Probleme,
    }
}

// Une fonction libre, comme `logo_rvba`.
/// L'icône et la couleur d'un état, prises dans la palette du moment (bloc G) : celles de son
/// ton, dans la seule table des glyphes et des couleurs (`theme::glyphe_du_ton`,
/// `theme::couleur_du_ton`) : coche verte, flèches orange (en cours), attention orange,
/// problème rouge.
pub fn icone_et_couleur(genre: GenreEtat, p: &Palette) -> (char, Rgb) {
    let ton = ton_de_l_etat(genre);
    (glyphe_du_ton(ton), couleur_du_ton(ton, p))
}

/// Ce que le logiciel dit de lui en haut du volet (`Logiciel::etat`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Etat {
    /// Choisit l'icône et la couleur de la ligne d'état.
    pub genre: GenreEtat,
    /// Le gros titre du volet : le nom du logiciel (la version s'écrit petite, à sa droite).
    /// Un état (« Prêt », la disposition active, « Changement en cours… ») ne va pas ici mais
    /// dans la ligne d'état.
    pub titre: String,
    /// La ligne d'état, en couleur, sous le titre : « Prêt · `<disposition>` », « Changement en
    /// cours… ».
    pub ligne: String,
    /// Une explication plus longue, en texte secondaire, s'il y en a une.
    pub detail: Option<String>,
}

/// L'état de la mise à jour (page « Mise à jour »).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum EtatMiseAJour {
    /// Aucune recherche n'a encore été faite.
    #[default]
    Inconnu,
    /// La dernière recherche n'a trouvé aucune version plus récente.
    AJour,
    /// Une recherche est en cours.
    Recherche,
    /// Une version plus récente est prête : son numéro.
    Prete(String),
    /// La recherche a échoué : pourquoi, en mots simples (montré en rouge).
    Erreur(String),
    /// Les recherches sont coupées par l'utilisateur (montré comme une information).
    Coupee,
    /// Rien de grave, à dire simplement : dossier introuvable, dossier refusé… (montré comme
    /// une information, pas comme une erreur).
    Information(String),
}

/// Une pièce empruntée, pour les crédits de la page « À propos ».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credit {
    /// Le nom de la pièce.
    pub nom: String,
    /// Sa licence, écrite en gris à côté du nom.
    pub licence: String,
}

/// Ce que montrent les trois pages communes. Un réglage à `None` n'est pas montré (par
/// exemple « Notifications » pour un logiciel qui n'en envoie pas).
#[derive(Debug, Clone, Default)]
pub struct Communs {
    /// « Démarrer avec Windows » (clé `general.demarrage`).
    pub demarrage: Option<bool>,
    /// « Démarrer avec Windows » ne peut pas changer : pourquoi (l'interrupteur est grisé et
    /// la raison remplace l'explication).
    pub demarrage_bloque: Option<String>,
    /// « Langue » : la langue choisie et celles proposées (clé `general.langue`).
    pub langue: Option<(String, Vec<String>)>,
    /// « Notifications » (clé `general.notifications`).
    pub notifications: Option<bool>,
    /// Un bouton « Essayer » à côté de l'interrupteur « Notifications » (action
    /// `general.notifications_essayer`) : le logiciel envoie alors une bulle d'essai. Sans
    /// effet quand `notifications` est `None`.
    pub notifications_essai: bool,
    /// « Journal détaillé (dépannage) » (clé `general.journal_detaille`) ; `None` : pas montré.
    /// Le logiciel le coupe seul après 24 h (point 7 des règles de sécurité).
    pub journal_detaille: Option<bool>,
    /// « Effacer le journal » (action `journal.effacer`, après confirmation) est montré.
    pub journal_effacable: bool,
    /// Où en est la recherche d'une version plus récente (page « Mise à jour »).
    pub mise_a_jour: EtatMiseAJour,
    /// Quand le logiciel a cherché une mise à jour pour la dernière fois, écrit par lui dans
    /// la langue de l'utilisateur (« 20 nov. 2026, 14:05 ») ; `None` : pas encore cherché, rien
    /// n'est montré. Sous le titre de la page « Mise à jour », en gris, avec la version.
    pub derniere_recherche: Option<String>,
    /// Le dossier des installateurs, tel qu'il s'affiche (raccourci, sans le profil).
    pub dossier_installateurs: String,
    /// Le dossier des installateurs ne se choisit pas (le bouton « Choisir… » est caché).
    pub dossier_fixe: bool,
    /// Le dossier peut être trouvé tout seul : `Some(true)` s'il l'est déjà, `Some(false)`
    /// pour montrer le bouton « Automatique » (action `mise_a_jour.dossier_auto`).
    pub dossier_automatique: Option<bool>,
    /// « Chercher les mises à jour » : l'interrupteur qui coupe les recherches (clé
    /// `mise_a_jour.recherches`) ; `None` : pas montré.
    pub recherches: Option<bool>,
    /// Le fichier complet des licences existe : bouton « Voir les licences » dans À propos
    /// (action `licences`).
    pub fichier_licences: bool,
    /// Les nouveautés de la version prête, une par ligne.
    pub nouveautes: Vec<String>,
    /// Les pièces empruntées, en bas de la page « À propos » ; vide : rien n'est montré.
    pub credits: Vec<Credit>,
}

/// Les clés des réglages et des actions communs, rendues au logiciel.
pub mod cles {
    /// « Démarrer avec Windows » (interrupteur, page Général).
    pub const DEMARRAGE: &str = "general.demarrage";
    /// « Langue » (liste, page Général) ; la valeur rendue est le nom choisi.
    pub const LANGUE: &str = "general.langue";
    /// « Notifications » (interrupteur, page Général).
    pub const NOTIFICATIONS: &str = "general.notifications";
    /// « Essayer » : le logiciel envoie une bulle d'essai (carte « Notifications »).
    pub const NOTIFICATIONS_ESSAYER: &str = "general.notifications_essayer";
    /// « Journal détaillé (dépannage) » (interrupteur, page Général).
    pub const JOURNAL_DETAILLE: &str = "general.journal_detaille";
    /// « Effacer le journal », après confirmation.
    pub const JOURNAL_EFFACER: &str = "journal.effacer";
    /// « Ouvrir le journal » (page Général et petit menu).
    pub const JOURNAL: &str = "journal";
    /// « Rétablir les réglages par défaut », après confirmation.
    pub const RETABLIR: &str = "retablir";
    /// « Choisir… » le dossier des installateurs.
    pub const DOSSIER: &str = "mise_a_jour.dossier";
    /// « Installer maintenant ».
    pub const INSTALLER: &str = "mise_a_jour.installer";
    /// « Redémarrer maintenant » (bandeau de redémarrage).
    pub const REDEMARRER: &str = "redemarrer";
    /// « Chercher les mises à jour » (interrupteur, page Mise à jour).
    pub const RECHERCHES: &str = "mise_a_jour.recherches";
    /// « Automatique » : le dossier des installateurs trouvé tout seul.
    pub const DOSSIER_AUTO: &str = "mise_a_jour.dossier_auto";
    /// « Voir les licences » : ouvrir le fichier complet des licences.
    pub const LICENCES: &str = "licences";
}

/// La fenêtre principale d'un logiciel (`Logiciel::fenetre_principale`) et ses réglages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FenetrePrincipale {
    /// Le clic gauche sur l'icône (et Entrée ou Espace) ouvre la fenêtre principale au lieu
    /// du volet. Le volet reste alors sans geste : à ne choisir que pour un logiciel dont la
    /// fenêtre principale est tout l'usage.
    pub clic_gauche: bool,
}

/// Une page de la navigation des Paramètres.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// La clé de la page (`--parametres <clé>`) : minuscules, sans espace.
    pub cle: String,
    /// Son nom, dans la navigation et en haut de la page.
    pub titre: String,
    /// Son icône dans la navigation : un caractère de Segoe Fluent Icons.
    pub icone: char,
    /// Des mots de plus pour « Rechercher un paramètre » (les titres de ses cartes…).
    pub mots: Vec<String>,
}

impl Page {
    /// Une page sans mots de plus pour la recherche ([`Page::avec_mots`] en ajoute).
    pub fn new(cle: &str, titre: &str, icone: char) -> Page {
        Page {
            cle: cle.into(),
            titre: titre.into(),
            icone,
            mots: Vec::new(),
        }
    }

    /// Ajoute des mots pour la recherche.
    pub fn avec_mots(mut self, mots: &[&str]) -> Page {
        self.mots.extend(mots.iter().map(|m| (*m).to_string()));
        self
    }
}

/// La valeur d'un réglage, telle que la bulle « Annuler » la rend au logiciel.
#[derive(Debug, Clone, PartialEq)]
pub enum Valeur {
    /// Un interrupteur : activé ou non.
    Booleen(bool),
    /// Un nombre, dans l'unité du logiciel.
    Nombre(f64),
    /// Un texte, ou le choix fait dans une liste.
    Texte(String),
}

/// La fin de « Conserver ces modifications ? », telle que le logiciel la reçoit
/// (`Reglages::confirmation_finie`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueConfirmation {
    /// L'utilisateur a cliqué « Conserver » : les changements restent.
    Conservee,
    /// L'état d'avant est revenu : « Revenir », délai écoulé, fermeture des Paramètres, ou
    /// réglage remis à sa valeur d'avant.
    Rendue,
}

/// L'état d'un **brouillon entier** de réglages, pris avant un changement et rendu au logiciel
/// par « Annuler » (`Reglages::instantane`, `Reglages::remettre`). Le logiciel y met ce qu'il
/// veut (souvent une copie de ses réglages) et le relit par [`Instantane::get`].
///
/// Deux instantanés sont égaux s'ils sont **le même** (deux copies d'un même instantané), pas
/// s'ils contiennent des valeurs égales : la bibliothèque ne sait rien de ce qu'il y a dedans.
#[derive(Clone)]
pub struct Instantane(Arc<dyn Any + Send + Sync>);

impl Instantane {
    /// Garde `valeur` ; le logiciel la relit par [`Instantane::get`], avec le même type.
    pub fn new<T: Any + Send + Sync>(valeur: T) -> Instantane {
        Instantane(Arc::new(valeur))
    }

    /// Ce que le logiciel y a mis, s'il est de ce type.
    pub fn get<T: Any>(&self) -> Option<&T> {
        self.0.downcast_ref()
    }
}

impl fmt::Debug for Instantane {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Instantane(..)")
    }
}

impl PartialEq for Instantane {
    fn eq(&self, autre: &Instantane) -> bool {
        Arc::ptr_eq(&self.0, &autre.0)
    }
}

/// Ce que fait un second lancement, quand le logiciel tourne déjà : il ne fait rien d'autre
/// que le dire à l'instance en cours (et s'arrête). Le verrou et la transmission sont au
/// bloc N (`horloge::instance_unique_avec`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Reveil {
    /// Ouvre l'instance en cours (le comportement de `horloge::instance_unique`) : sa fenêtre
    /// principale s'il en a une (`Logiciel::fenetre_principale`), sinon ses Paramètres.
    #[default]
    Parametres,
    /// Rien du tout : un démarrage automatique en double, par exemple. La seconde copie
    /// s'arrête sans rien demander à la première.
    Rien,
    /// Transmet ces arguments (`--choisir=2`…) à l'instance en cours, qui les reçoit par
    /// `Horloge::recevoir_arguments`. Au plus `horloge::ARGUMENTS_MAX` arguments, de
    /// `horloge::ARGUMENTS_OCTETS_MAX` octets en tout.
    Arguments(Vec<String>),
}

/// Le niveau d'une notification : son icône dans la bulle de Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Niveau {
    /// Une nouvelle : l'icône « i » de Windows.
    #[default]
    Information,
    /// À regarder : le triangle de Windows.
    Avertissement,
    /// Quelque chose a échoué : la croix de Windows.
    Erreur,
}
