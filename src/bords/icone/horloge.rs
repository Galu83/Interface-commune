//! L'icône seule près de l'horloge et le fil principal (bloc M) : une façade sur une
//! [`Zone`](super::zone::Zone) à une seule icône. La zone tient la fenêtre cachée, l'icône, sa remise quand
//! l'Explorateur redémarre, les notifications et le menu gris ; ce fichier y ajoute ce qui est
//! propre à l'icône seule : la boucle des messages de la bibliothèque, le guichet
//! ([`Poste`]), le fil des fenêtres, l'instance unique et le menu de secours.
//!
//! Ici, ce que le logiciel règle et lance ([`Horloge`]) ; le fil principal (son état, ses
//! messages, sa boucle) est dans `horloge/principal.rs`.

mod principal;

use std::sync::Arc;

use super::decodage::{WM_COMMANDE, jeton};
use super::fil::{attendre_la_fin, lancer_le_fil_des_fenetres, secours_de_l_horloge};
use crate::Logiciel;
use crate::bords::ignorer::ignorer;
use crate::bords::poste::{Poste, ReveilParMessage};
use crate::bords::systeme::echelle::reglage_dpi;
use crate::fenetres::{self, Demande, Liens, Reception};
use ic_coeur::gestes::secours::ATTENTE_FERMETURE;
use principal::boucle;

/// Un message de Windows reçu par la fenêtre cachée du logiciel (celle de l'icône).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MessageWindows {
    /// La fenêtre cachée (son adresse).
    pub fenetre: isize,
    /// Le numéro du message (`WM_HOTKEY`, `WM_POWERBROADCAST`…).
    pub message: u32,
    /// Son premier paramètre, tel que Windows le donne.
    pub wparam: usize,
    /// Son second paramètre, tel que Windows le donne.
    pub lparam: isize,
}

/// Ce que le logiciel fait des messages de Windows ([`Horloge::recevoir_messages`]).
pub(crate) type Recepteur = Box<dyn FnMut(&MessageWindows) -> Option<isize>>;

/// Ce que le logiciel fait des arguments d'un second lancement ([`Horloge::recevoir_arguments`]).
pub(crate) type RecepteurArguments = Box<dyn FnMut(Vec<String>)>;

/// L'icône près de l'horloge, avant son lancement.
pub struct Horloge {
    nom: String,
    poste: Poste,
    reception: Reception,
    messages: Option<Recepteur>,
    arguments: Option<RecepteurArguments>,
    sans_fantome: bool,
}

impl Horloge {
    /// `nom` : le nom court du logiciel, le même que pour [`crate::horloge::instance_unique`].
    pub fn new(nom: &str) -> Horloge {
        let (demandes, reception) = fenetres::canal();
        let liens = Arc::new(Liens::default());
        // Le guichet réveille la fenêtre cachée par son message des commandes, avec son jeton.
        let reveil = Arc::new(ReveilParMessage {
            liens: liens.clone(),
            message: WM_COMMANDE,
            jeton: jeton(),
        });
        Horloge {
            nom: nom.into(),
            poste: Poste::nouveau(liens, demandes, reveil),
            reception,
            messages: None,
            arguments: None,
            sans_fantome: false,
        }
    }

    /// Windows ne remplace jamais une fenêtre du logiciel par son « fantôme » (cadre gris,
    /// « Ne répond pas ») quand elle est occupée un moment : voir
    /// [`crate::systeme::sans_fantome`]. À choisir pour un logiciel dont les fenêtres peuvent
    /// être retenues par un travail long, qu'on ne veut pas voir arrêter de force.
    pub fn sans_fantome(mut self) -> Horloge {
        self.sans_fantome = true;
        self
    }

    /// Reçoit les arguments qu'un second lancement transmet
    /// ([`crate::horloge::Reveil::Arguments`] de [`crate::horloge::instance_unique_avec`]), par
    /// exemple `--choisir=2`. Sans récepteur, ils sont ignorés. `f` est appelée sur le fil de
    /// l'icône et rend vite (poster un message, noter un ordre) : le second lancement attend
    /// au plus `ic_coeur::gestes::lancement::ATTENTE_TRANSMISSION_MS`.
    pub fn recevoir_arguments(mut self, f: impl FnMut(Vec<String>) + 'static) -> Horloge {
        self.arguments = Some(Box::new(f));
        self
    }

    /// Les messages de Windows du logiciel passent par la boucle de l'icône (une seule boucle
    /// pour tout le programme). `f` reçoit ceux de la fenêtre cachée (`WM_HOTKEY`, ses messages à
    /// lui, `WM_POWERBROADCAST`…), sur le fil de l'icône. `Some(résultat)` : traité ; `None` :
    /// Windows fait le traitement par défaut. Il voit aussi, sans pouvoir les arrêter,
    /// `WM_QUERYENDSESSION`, `WM_ENDSESSION`, `WM_SETTINGCHANGE`, `WM_DISPLAYCHANGE` et
    /// `WM_POWERBROADCAST` (veille, reprise, écran allumé ou éteint). Il ne voit jamais les
    /// messages propres à la bibliothèque.
    ///
    /// **Fin de session** : le récepteur est appelé de façon synchrone, avant que la bibliothèque
    /// ferme ses fenêtres. C'est là qu'enregistrer, sans attendre : Windows ne laisse que quelques
    /// secondes. `crate::zone::FinDeSession::de(message, wparam, lparam)` décode `WM_ENDSESSION`
    /// (`Some` seulement si la session se ferme vraiment).
    pub fn recevoir_messages(mut self, f: impl FnMut(&MessageWindows) -> Option<isize> + 'static) -> Horloge {
        self.messages = Some(Box::new(f));
        self
    }

    /// De quoi parler à l'icône depuis n'importe quel fil ; à prendre avant [`Horloge::lancer`], qui
    /// ne rend la main qu'à « Quitter ».
    pub fn poste(&self) -> Poste {
        self.poste.clone()
    }

    /// Lance le fil des fenêtres (le volet préparé au repos), pose l'icône et traite les
    /// messages jusqu'à « Quitter ». `parametres` : les Paramètres à ouvrir tout de suite
    /// (`--parametres <page>` : `Some(page)`).
    pub fn lancer(
        self,
        logiciel: Arc<dyn Logiciel>,
        parametres: Option<Option<String>>,
    ) -> Result<(), String> {
        reglage_dpi();
        let Horloge {
            nom,
            poste,
            reception,
            messages,
            arguments,
            sans_fantome,
        } = self;
        if sans_fantome {
            crate::systeme::sans_fantome();
        }
        if let Some(page) = parametres {
            ignorer(
                poste.demandes().send(Demande::Parametres(page)),
                "le fil des fenêtres, lancé plus bas, tient encore l'autre bout",
            );
        }
        // La sonde des fils écrit dans le journal du logiciel (clics, boucles imbriquées, blocages).
        let pour_la_sonde = logiciel.clone();
        crate::sonde::brancher_le_journal(move |ligne| pour_la_sonde.noter(ligne));
        let fil = lancer_le_fil_des_fenetres(
            logiciel.clone(),
            poste.liens().clone(),
            reception,
            secours_de_l_horloge(poste.liens().clone()),
        )?;
        let pour_noter = logiciel.clone();
        let r = boucle(&nom, logiciel, poste.clone(), messages, arguments);
        poste.liens().tout_fermer();
        ignorer(
            poste.demandes().send(Demande::Quitter),
            "le fil des fenêtres est déjà fini",
        );
        if !attendre_la_fin(fil, ATTENTE_FERMETURE) {
            pour_noter.noter("Une fenêtre ne répond plus : le logiciel se ferme sans l'attendre.".into());
        }
        r
    }
}
