//! Les gestes et les secours, en calcul pur (bloc D) : ce qu'un geste sur l'icône ouvre, une
//! seule fois pour l'icône unique et pour les icônes d'une zone ; l'ouverture et la fermeture
//! du volet et du petit menu ; les fenêtres perdues et leur reprise ; l'info-bulle ; le petit
//! menu. L'instant arrive en paramètre ([`Horodatage`]) : le cœur ne lit jamais l'heure.
//!
//! - [`clics`] : le geste reconnu (double-clic, Entrée en double) et sa suite ;
//! - [`aiguilleur`] : le suivi par icône et l'ordre unique qui en découle ;
//! - [`alerte`] : l'alerte du volet, la place de ses boutons, leur délai, la réponse (C-122) ;
//! - [`ouverture`] : la décision d'un clic, l'anti-rebond, la garde, le clic en dehors, le focus
//!   redemandé ;
//! - [`secours`] : les pertes de fenêtres, la rafale, la reprise, la fenêtre fautive (C-143), la
//!   fermeture qui n'attend pas une fenêtre bloquée (C-12) ;
//! - [`attentes`] : les attentes avant de créer ou de dessiner une fenêtre (création ratée,
//!   changement d'affichage, destruction, réveil de Windows) ;
//! - [`demandes`] : les demandes d'ouverture pas lues, ou pour la surface déjà montrée (C-130) ;
//! - [`garage`] : les fenêtres fermées gardées cachées, puis reprises (C-131) ;
//! - [`rouverture`] : une fenêtre rouverte pendant qu'elle se ferme (C-134) ;
//! - [`lancement`] : le second lancement d'un logiciel, ses arguments et sa décision (bloc N) ;
//! - [`icone`] : l'info-bulle et le délai contre le clignotement ;
//! - [`menu`] : les lignes du petit menu et ses actions (`Action`, que le logiciel reçoit) ;
//! - [`choix`] : le menu de choix au clavier (bloc F) ;
//! - [`presse_papiers`] : copier, couper et coller dans les champs (C-142) ;
//! - [`refus`] : les actions d'un autre programme refusées sur un bouton sensible, au journal
//!   (C-145) ;
//! - [`seuils`] : la barre à seuils, ses limites et ses touches (bloc F) ;
//! - [`clavier`] : les flèches du volet, qui passent d'une ligne à l'autre comme Tab (bloc G) ;
//! - [`signaler`] : la fenêtre « Signaler un problème », ce qui s'y décide et ce qui en sort (C-136
//!   à C-140) ;
//! - [`simple`] : la fenêtre « simple », sa largeur et la validation de ses boutons (bloc H) ;
//! - [`toutes_faites`] : ce que fait Échap dans la fenêtre simple et la fenêtre de lecture ;
//! - [`sonde`] : la décision « bloqué », la veille du PC, les créations longues (bloc O) ; la
//!   cause des images au repos du volet (C-125).

pub mod aiguilleur;
pub mod alerte;
pub mod attentes;
pub mod choix;
pub mod clavier;
pub mod clics;
pub mod demandes;
pub mod garage;
pub mod icone;
pub mod lancement;
pub mod menu;
pub mod ouverture;
pub mod presse_papiers;
pub mod refus;
pub mod rouverture;
pub mod secours;
pub mod seuils;
pub mod signaler;
pub mod simple;
pub mod sonde;
mod temps;
pub mod toutes_faites;

pub use temps::Horodatage;
