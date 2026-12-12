//! La sonde des fils : dit au journal quand un fil du logiciel reste pris (l'icône qui ne
//! réagit plus, le volet qui ne s'ouvre plus) et où il est pris.
//!
//! Ce qu'elle suit, écrit au journal du logiciel par [`crate::Logiciel::noter`] :
//! - **les clics** de l'icône (gauche, droit, double), sans heure : le journal du
//!   logiciel met la sienne ([`clic`]) ;
//! - **les boucles imbriquées** : un appel qui fait tourner sa propre boucle de messages
//!   (menu de Windows, sélecteur de dossier…) est entouré de [`imbriquee`] : une ligne au
//!   début (le nom), une à la fin (la durée) ;
//! - **le chien de garde** : un seul fil de surveillance pour tous les fils inscrits
//!   ([`inscrire`]). Chaque fil a un compteur de battements ([`battement`]) qui avance à chaque
//!   tour de SA boucle. À chaque pas ([`Delais::pas`]), la surveillance lit les compteurs ; un
//!   compteur immobile depuis [`Delais::blocage`] donne une ligne (une seule par blocage), puis
//!   une ligne quand le fil repart, avec la durée totale. La ligne dit la **dernière étape** du
//!   fil ([`etape`]) et, s'il est dans une boucle imbriquée, laquelle et depuis combien de temps ;
//! - **le repos** : un fil qui n'a plus rien à faire jusqu'au prochain message le dit
//!   ([`au_repos`]) juste avant d'attendre. Un fil au repos n'est pas bloqué : la surveillance
//!   ne le compte pas et **ne le réveille pas** (ni message, ni image demandée) ; son prochain
//!   [`battement`] le remet sous surveillance. Un fil qui ne dit jamais son repos est réveillé
//!   à chaque tour, comme avant, pour qu'il batte.
//!
//! Les lignes ne contiennent jamais rien de l'utilisateur (frappes, textes, chemins) : seulement
//! des noms écrits dans le code (`&'static str`).
//!
//! Écrite en deux étages (bloc O) : la décision « bloqué », la veille du PC et le texte des
//! lignes dans le cœur (`ic_coeur::gestes::sonde`, testé à fausse horloge) ; les compteurs, le
//! journal et le fil du chien de garde dans les bords (`src/bords/sonde/`). Ce module les
//! reprend à leur chemin d'avant.
//!
//! # Utilisation par un projet
//!
//! La bibliothèque inscrit ses propres fils (l'icône, les fenêtres) et branche le journal
//! d'elle-même. Un projet peut seulement changer les délais, **avant** `Horloge::lancer` :
//!
//! ```no_run
//! use std::time::Duration;
//! interface_commune::sonde::regler(interface_commune::sonde::Delais {
//!     pas: Duration::from_secs(2),
//!     blocage: Duration::from_secs(10),
//! });
//! ```
//!
//! Un fil du projet qui a sa propre boucle s'inscrit pareil : `let _fil = sonde::inscrire(
//! "mon fil", None);` puis `sonde::battement()` à chaque tour, `sonde::etape("…")` avant un
//! appel à risque et `let _g = sonde::imbriquee("…");` autour d'un appel à boucle propre ; et,
//! s'il attend ses messages, `sonde::au_repos()` juste avant d'attendre (il n'est alors plus
//! réveillé par la surveillance).
//!
//! La bibliothèque pose elle-même son crochet de panique, au premier fil qu'elle lance. Un
//! projet qui pose aussi les siens et tient à l'ordre appelle d'abord [`retenir_les_paniques`] :
//! le dernier posé passe le premier, puis rend la main aux plus anciens.

pub use crate::bords::sonde::{
    Delais, Imbriquee, Inscription, au_repos, battement, brancher_le_journal, clic, etape, etape_du_fil,
    fil_au_repos, imbriquee, inscrire, lieu_de_la_derniere_panique, regler, retenir_les_paniques,
};
pub(crate) use crate::bords::sonde::{creation, noter};
