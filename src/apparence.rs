//! Le thème suivi en direct (règles : interface Windows 11, point 1) : le mode clair ou
//! sombre et l'accent de Windows (quelques valeurs du registre, rien de lent), appliqués à egui
//! dès qu'ils changent. Quand relire, et ce qui change, se décide dans le cœur
//! (`ic_coeur::theme`, bloc C).
//!
//! **Quand le thème est relu.** Windows prévient ses fenêtres de premier niveau d'un
//! changement de réglage par un message diffusé (`WM_SETTINGCHANGE`, `WM_THEMECHANGED`,
//! `WM_SYSCOLORCHANGE`, `WM_DWMCOLORIZATIONCOLORCHANGED`). La fenêtre cachée de l'icône
//! (`Horloge`) et celle d'une `Zone` les reçoivent (ce ne sont pas des fenêtres « message-only »,
//! qui ne reçoivent aucune diffusion) et les passent à [`message_de_windows`] : le thème est
//! relu, et seulement s'il a changé, chaque [`Apparence`] suivie l'applique à sa prochaine image
//! et sa fenêtre est réveillée pour la faire. Rien n'est relu à heure fixe, rien ne réveille
//! les fenêtres au repos.
//!
//! **Sans fenêtre qui écoute** (un programme qui n'a ni `Horloge` ni `Zone`), [`Apparence::suivre`]
//! garde l'ancienne façon : relu toutes les [`RELECTURE`], une image demandée pour cela. Un
//! programme qui a sa propre fenêtre de premier niveau peut écouter lui-même :
//! `let _ecoute = apparence::ecouter_windows();` puis `apparence::message_de_windows(msg)` dans
//! sa procédure de fenêtre.
//!
//! Écrit dans `src/bords/systeme/apparence.rs` (lire Windows) et `src/dessin/apparence.rs`
//! (les couleurs données à egui), bloc L de la refonte ; repris ici à son chemin d'aujourd'hui.

pub use crate::bords::systeme::apparence::{
    Apparence, EcouteDeWindows, RELECTURE, choix_windows, couleurs_pastilles, ecouter_windows,
    message_de_windows, windows_ecoute,
};
/// La conversion d'une couleur du cœur vers egui : elle vit avec le dessin.
pub use crate::dessin::couleur::couleur;
