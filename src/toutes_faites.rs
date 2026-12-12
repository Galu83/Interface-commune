//! Les fenêtres toutes faites, ouvertes dans la boucle du logiciel ([`AutresFenetres`](crate::autres_fenetres::AutresFenetres)) :
//! - la fenêtre « simple » ([`Simple`]) : titre, texte, nouveautés, état, barre
//!   d'avancement, champ, choix, boutons (avec confirmation) ; sa hauteur suit son contenu,
//!   jusqu'à un plafond (640 points) au-delà duquel on défile ;
//! - la fenêtre de lecture ([`Lecture`]) : un texte lu à voix haute, le mot lu surligné et
//!   suivi ; un clic sur un mot le rend au logiciel (reprendre la lecture là).
//!
//! Reprises de Vocalis (`interface/src/simples.rs`), sans son canal : le logiciel décrit la
//! fenêtre par une structure, la change par sa [`Poignee`], et reçoit ce que l'utilisateur fait
//! par un rappel. Les fonctions de dessin ([`dessiner_simple`], [`dessiner_lecture`]) servent
//! aussi seules, dans une fenêtre du logiciel.
//!
//! Le rappel est appelé pendant le dessin de la fenêtre : il peut changer la fenêtre par sa
//! poignée ([`Poignee::changer`], [`Poignee::fermer`]) et ouvrir ou fermer d'autres
//! fenêtres, la sienne aussi.
//!
//! Ce module ne garde aucun code : il reprend, aux mêmes chemins qu'avant la refonte, le dessin de
//! ces fenêtres (`crate::dessin::toutes_faites` : `simple`, `prete`, `lecture`) et ce qui touche à
//! la boucle (`crate::bords::fenetres::toutes_faites` : la poignée, l'ouverture, le rappel, la
//! hauteur demandée à Windows).

pub use crate::bords::fenetres::toutes_faites::*;
pub use crate::dessin::toutes_faites::{
    BoutonSimple, Champ, ChoixSimple, ClicSimple, EtatLecture, EtatSimple, Lecture, PLUS_TARD, Simple, Ton,
    dessiner_lecture, dessiner_simple,
};

// Les anciens noms, gardés pour les logiciels (`docs/MIGRATION.md`, « Les noms d'avant »).
pub use crate::dessin::toutes_faites::{BoutonSimple as Bouton, ChoixSimple as Choix, ClicSimple as Clic};
