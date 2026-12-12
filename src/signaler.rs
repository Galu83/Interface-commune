//! La fenêtre « Signaler un problème », toute faite, que le logiciel ouvre d'un appel
//! ([`ouvrir`]). Deux écrans : « Que s'est-il passé ? », puis le rapport **en entier**, où
//! l'utilisateur retire ce qu'il veut avant de le copier ou de l'enregistrer, tel qu'à l'écran.
//!
//! Elle n'envoie rien, n'ouvre ni courriel ni page, et ne connaît pas le journal : le logiciel
//! reçoit la description et rend un texte.
//!
//! ```no_run
//! # fn exemple(
//! #     fenetres: interface_commune::autres_fenetres::AutresFenetres,
//! #     reglages: &dyn interface_commune::Reglages,
//! # ) {
//! use interface_commune::signaler;
//! signaler::ouvrir(&fenetres, reglages, |description| {
//!     // Sur un fil à part : peut prendre un instant, et peut échouer.
//!     Ok(format!("Rapport d'exemple\n\n{description}"))
//! });
//! # }
//! ```
//!
//! **Copier** dit à Windows de ne garder le texte ni dans l'historique du presse-papiers ni en
//! ligne ; Ctrl+C et Ctrl+X dans la fenêtre passent par le même chemin, jamais par la copie
//! ordinaire d'egui ([`dessiner`]).
//!
//! Rien de lent sur le fil des fenêtres : préparer, copier, enregistrer se font sur un fil à part,
//! qui dépose son résultat dans un courrier lu à l'image suivante.
//!
//! La fenêtre vit dans `crate::bords::fenetres::signaler` (avec ses fils, le presse-papiers et la
//! boîte de Windows), son dessin dans `crate::dessin::signaler`, ses décisions dans le cœur
//! (`ic_coeur::gestes::signaler`) ; repris ici à son chemin.

pub use crate::bords::fenetres::signaler::{CLE, Preparer, TAILLE, TAILLE_MIN, ouvrir};
pub use crate::dessin::signaler::{
    BoutonSignaler, DESCRIPTION_MAX, Ecran, EtatSignaler, GesteSignaler, dessiner,
};

// L'ancien nom, gardé pour les logiciels (`docs/MIGRATION.md`, « Les noms d'avant »).
pub use crate::dessin::signaler::GesteSignaler as Geste;
