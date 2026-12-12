//! Les gestes sur l'icône près de l'horloge, en calcul pur (règles : interface Windows 11,
//! point 10) : clic gauche, le volet ; clic droit, touche menu ou Maj+F10, le petit menu ;
//! double-clic, ouvrir le logiciel (sa fenêtre principale s'il en a une, sinon les
//! Paramètres) ; Entrée ou Espace, le volet ; le clic du milieu ne fait rien ; chaque action
//! part au relâchement du bouton. Avec `FenetrePrincipale::clic_gauche`, le clic gauche (et
//! Entrée ou Espace) ouvre la fenêtre principale au lieu du volet ([`suite`]).
//!
//! L'instant arrive en paramètre ([`Horodatage`]) : `Instant` dans la bibliothèque
//! (`interface_commune::clics::Clics`), une fausse horloge dans les essais.

use std::time::Duration;

use super::temps::Horodatage;
use crate::contrat::FenetrePrincipale;

/// Ce que Windows dit d'un geste sur l'icône (`NOTIFYICON_VERSION_4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvenementIcone {
    /// Clic gauche relâché (`NIN_SELECT`).
    Selection,
    /// Entrée ou Espace sur l'icône (`NIN_KEYSELECT`).
    Clavier,
    /// Clic droit relâché, touche menu ou Maj+F10 (`WM_CONTEXTMENU`).
    MenuContextuel,
    /// Deuxième appui d'un double-clic (`WM_LBUTTONDBLCLK`).
    DoubleClic,
    /// Bouton gauche relâché (`WM_LBUTTONUP`).
    Relache,
}

// Une fonction libre : une méthode se verrait dans l'API de la bibliothèque, à travers sa façade.
/// Le nom du geste pour la sonde des fils et le journal.
pub fn nom(evenement: EvenementIcone) -> &'static str {
    match evenement {
        EvenementIcone::Selection => "gauche",
        EvenementIcone::Clavier => "clavier",
        EvenementIcone::MenuContextuel => "droit",
        EvenementIcone::DoubleClic => "double",
        EvenementIcone::Relache => "relâché",
    }
}

/// Le geste reconnu, avant de savoir ce que le logiciel a ([`suite`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GesteIcone {
    /// Rien à faire : le début d'un double-clic, ou un signal en double.
    Rien,
    /// Clic gauche, Entrée ou Espace.
    Volet,
    /// Clic droit, touche menu ou Maj+F10.
    Menu,
    /// Double-clic : ouvrir le logiciel.
    Ouvrir,
}

/// Ce que le logiciel fait du geste, selon qu'il a une fenêtre principale ou non.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Suite {
    /// Ne rien faire.
    Rien,
    /// Le volet.
    Volet,
    /// Le petit menu.
    Menu,
    /// Les Paramètres : un double-clic, sans fenêtre principale.
    Parametres,
    /// La fenêtre principale du logiciel.
    FenetrePrincipale,
}

/// Ce que fait le geste `g` : le double-clic ouvre la fenêtre principale s'il y en a une,
/// sinon les Paramètres ; le clic gauche ouvre le volet, ou la fenêtre principale avec
/// `clic_gauche`.
pub fn suite(g: GesteIcone, principale: Option<FenetrePrincipale>) -> Suite {
    match g {
        GesteIcone::Rien => Suite::Rien,
        GesteIcone::Menu => Suite::Menu,
        GesteIcone::Ouvrir if principale.is_some() => Suite::FenetrePrincipale,
        GesteIcone::Ouvrir => Suite::Parametres,
        GesteIcone::Volet if principale.is_some_and(|p| p.clic_gauche) => Suite::FenetrePrincipale,
        GesteIcone::Volet => Suite::Volet,
    }
}

/// Le comportement de l'icône, en calcul pur (testé) : clic gauche, le volet ; clic droit,
/// le petit menu ; double-clic, ouvrir le logiciel, au relâchement du deuxième clic ; Entrée ou
/// Espace, le volet. Le clic du milieu n'arrive jamais ici : il ne fait rien. `T` : l'instant
/// ([`Horodatage`]).
#[derive(Debug)]
pub struct Clics<T> {
    /// Un double-clic attend son relâchement.
    double_en_attente: bool,
    /// Le dernier double-clic fait : le `NIN_SELECT` qui le suit ne rouvre pas le volet.
    double_fait: Option<T>,
    /// La dernière touche Entrée ou Espace : Windows peut envoyer deux fois `NIN_KEYSELECT`
    /// pour un seul appui sur Entrée ; le second ne doit pas refermer le volet.
    clavier: Option<T>,
}

// À la main : `derive(Default)` demanderait `T: Default`, qu'`Instant` n'a pas.
impl<T> Default for Clics<T> {
    fn default() -> Self {
        Clics {
            double_en_attente: false,
            double_fait: None,
            clavier: None,
        }
    }
}

/// Deux `NIN_KEYSELECT` plus proches que ce temps sont un seul appui.
const MEME_TOUCHE: Duration = Duration::from_millis(300);

impl<T: Horodatage> Clics<T> {
    /// Le geste que fait l'événement `e`, reçu à `maintenant`. `double` : le temps du double-clic de
    /// Windows ; un clic gauche reçu moins de ce temps après un double-clic ne compte pas.
    pub fn recevoir(&mut self, e: EvenementIcone, maintenant: T, double: Duration) -> GesteIcone {
        let recent = |t: Option<T>, d: Duration| t.is_some_and(|t| maintenant.depuis_ou_zero(t) < d);
        match e {
            EvenementIcone::DoubleClic => {
                self.double_en_attente = true;
                GesteIcone::Rien
            }
            EvenementIcone::Relache | EvenementIcone::Selection if self.double_en_attente => {
                self.double_en_attente = false;
                self.double_fait = Some(maintenant);
                GesteIcone::Ouvrir
            }
            EvenementIcone::Relache => GesteIcone::Rien,
            EvenementIcone::Selection if recent(self.double_fait, double) => GesteIcone::Rien,
            EvenementIcone::Selection => GesteIcone::Volet,
            EvenementIcone::Clavier if recent(self.clavier, MEME_TOUCHE) => GesteIcone::Rien,
            EvenementIcone::Clavier => {
                self.clavier = Some(maintenant);
                GesteIcone::Volet
            }
            EvenementIcone::MenuContextuel => GesteIcone::Menu,
        }
    }
}

/// Le temps du double-clic le plus court et le plus long que la bibliothèque prend de Windows
/// (millisecondes) : un réglage hors de ces bornes (registre abîmé) ne rend jamais le
/// double-clic impossible, ni chaque clic double.
pub(crate) const DOUBLE_CLIC_MIN_MS: u32 = 100;
pub(crate) const DOUBLE_CLIC_MAX_MS: u32 = 5_000;

/// Le temps du double-clic, d'après celui que Windows donne (bloc L, C-112), ramené entre
/// `DOUBLE_CLIC_MIN_MS` et `DOUBLE_CLIC_MAX_MS`.
pub fn temps_double_clic(windows_ms: u32) -> Duration {
    Duration::from_millis(u64::from(
        windows_ms.clamp(DOUBLE_CLIC_MIN_MS, DOUBLE_CLIC_MAX_MS),
    ))
}

#[cfg(test)]
mod essais {
    use super::*;

    /// La fausse horloge des essais : le temps depuis une origine inventée.
    type Faux = Clics<Duration>;

    /// Règles (interface Windows 11, point 10) : clic gauche, le volet ; clic droit ou touche
    /// menu, le petit menu ; Entrée ou Espace, le volet.
    #[test]
    fn clic_gauche_droit_et_clavier() {
        let mut c = Faux::default();
        let t = Duration::from_secs(1_000);
        let d = Duration::from_millis(500);
        assert_eq!(c.recevoir(EvenementIcone::Relache, t, d), GesteIcone::Rien);
        assert_eq!(c.recevoir(EvenementIcone::Selection, t, d), GesteIcone::Volet);
        assert_eq!(c.recevoir(EvenementIcone::MenuContextuel, t, d), GesteIcone::Menu);
        let t2 = t + Duration::from_secs(2);
        assert_eq!(c.recevoir(EvenementIcone::Selection, t2, d), GesteIcone::Volet);
        // Entrée : Windows peut envoyer deux NIN_KEYSELECT ; un seul volet.
        let t3 = t + Duration::from_secs(4);
        assert_eq!(c.recevoir(EvenementIcone::Clavier, t3, d), GesteIcone::Volet);
        assert_eq!(
            c.recevoir(EvenementIcone::Clavier, t3 + Duration::from_millis(20), d),
            GesteIcone::Rien
        );
        assert_eq!(
            c.recevoir(EvenementIcone::Clavier, t3 + Duration::from_secs(1), d),
            GesteIcone::Volet
        );
    }

    /// Double-clic : ouvrir le logiciel, au relâchement du deuxième clic ; le `NIN_SELECT` qui
    /// suit ne rouvre pas le volet. Que Windows envoie ou non `WM_LBUTTONUP` d'abord.
    #[test]
    fn double_clic_les_parametres() {
        let d = Duration::from_millis(500);
        for avec_relache in [true, false] {
            let mut c = Faux::default();
            let t = Duration::from_secs(1_000);
            let ms = |n| t + Duration::from_millis(n);
            assert_eq!(c.recevoir(EvenementIcone::Selection, t, d), GesteIcone::Volet);
            assert_eq!(
                c.recevoir(EvenementIcone::DoubleClic, ms(150), d),
                GesteIcone::Rien
            );
            if avec_relache {
                assert_eq!(
                    c.recevoir(EvenementIcone::Relache, ms(200), d),
                    GesteIcone::Ouvrir
                );
                assert_eq!(
                    c.recevoir(EvenementIcone::Selection, ms(201), d),
                    GesteIcone::Rien
                );
            } else {
                assert_eq!(
                    c.recevoir(EvenementIcone::Selection, ms(201), d),
                    GesteIcone::Ouvrir
                );
            }
            // Plus tard, un clic simple ouvre de nouveau le volet.
            assert_eq!(
                c.recevoir(EvenementIcone::Selection, ms(2_000), d),
                GesteIcone::Volet
            );
        }
    }

    /// Sans fenêtre principale, rien ne change : double-clic, les Paramètres ; clic gauche,
    /// le volet. Avec : le double-clic l'ouvre ; avec `clic_gauche`, le clic gauche aussi.
    #[test]
    fn suite_selon_la_fenetre_principale() {
        assert_eq!(suite(GesteIcone::Ouvrir, None), Suite::Parametres);
        assert_eq!(suite(GesteIcone::Volet, None), Suite::Volet);
        assert_eq!(suite(GesteIcone::Menu, None), Suite::Menu);
        assert_eq!(suite(GesteIcone::Rien, None), Suite::Rien);
        let p = Some(FenetrePrincipale::default());
        assert_eq!(suite(GesteIcone::Ouvrir, p), Suite::FenetrePrincipale);
        assert_eq!(suite(GesteIcone::Volet, p), Suite::Volet);
        assert_eq!(suite(GesteIcone::Menu, p), Suite::Menu);
        let g = Some(FenetrePrincipale { clic_gauche: true });
        assert_eq!(suite(GesteIcone::Volet, g), Suite::FenetrePrincipale);
        assert_eq!(suite(GesteIcone::Ouvrir, g), Suite::FenetrePrincipale);
        assert_eq!(suite(GesteIcone::Menu, g), Suite::Menu);
    }

    /// Les temps sont comptés au plus juste : un second `NIN_KEYSELECT` à 300 ms pile, ou un
    /// clic gauche au temps du double-clic pile après lui, est un nouveau geste.
    #[test]
    fn les_temps_au_plus_juste() {
        let mut c = Faux::default();
        let t = Duration::from_secs(1_000);
        let d = Duration::from_millis(500);
        assert_eq!(c.recevoir(EvenementIcone::Clavier, t, d), GesteIcone::Volet);
        let pile = t + MEME_TOUCHE;
        assert_eq!(c.recevoir(EvenementIcone::Clavier, pile, d), GesteIcone::Volet);
        assert_eq!(c.recevoir(EvenementIcone::DoubleClic, t, d), GesteIcone::Rien);
        assert_eq!(c.recevoir(EvenementIcone::Relache, t, d), GesteIcone::Ouvrir);
        let juste_avant = t + d - Duration::from_millis(1);
        assert_eq!(
            c.recevoir(EvenementIcone::Selection, juste_avant, d),
            GesteIcone::Rien
        );
        assert_eq!(c.recevoir(EvenementIcone::Selection, t + d, d), GesteIcone::Volet);
    }

    /// Le temps du double-clic de Windows est pris tel quel entre 100 ms et 5 s, ramené
    /// aux bornes au-delà.
    #[test]
    fn temps_double_clic_borne() {
        assert_eq!(temps_double_clic(500), Duration::from_millis(500));
        assert_eq!(temps_double_clic(100), Duration::from_millis(100));
        assert_eq!(temps_double_clic(0), Duration::from_millis(100));
        assert_eq!(temps_double_clic(5_000), Duration::from_secs(5));
        assert_eq!(temps_double_clic(u32::MAX), Duration::from_secs(5));
    }

    /// Le nom de chaque geste pour la sonde (les mots qu'écrivait l'horloge).
    #[test]
    fn nom_des_gestes_pour_la_sonde() {
        let noms: Vec<_> = [
            EvenementIcone::Selection,
            EvenementIcone::Clavier,
            EvenementIcone::MenuContextuel,
            EvenementIcone::DoubleClic,
            EvenementIcone::Relache,
        ]
        .map(nom)
        .into();
        assert_eq!(noms, ["gauche", "clavier", "droit", "double", "relâché"]);
    }
}
