//! Ce qui parle à Windows pour les fenêtres : le thème et l'accent, les coins arrondis et la
//! barre de titre sombre (DWM), la place, l'opacité (fondu), « Effets d'animation », le
//! réveil du fil des fenêtres, le sélecteur de dossier, `DisableProcessWindowsGhosting`.
//!
//! Écrit dans `src/bords/systeme/` (bloc L de la refonte), repris ici à son chemin
//! d'aujourd'hui.

pub(crate) use crate::bords::systeme::fenetre::hwnd;

pub use crate::bords::systeme::dossier::{choisir_dossier, disque_local, dossier_de_depart};
pub(crate) use crate::bords::systeme::ecran::{
    boutons_de_la_souris, centree, derniere_entree, zone_de_travail_de_la_souris,
};
pub use crate::bords::systeme::ecran::{
    ecran_autour, effets_d_animation, position_souris, temps_double_clic, zone_de_travail_pres_de,
};
pub(crate) use crate::bords::systeme::fenetre::{
    cacher, habiller, marquer_reduite, montree_pour_windows, montrer_sans_activer, premier_plan, sans_cadre,
    sans_focus, taille_fenetre, transparente,
};
pub use crate::bords::systeme::fenetre::{
    demarquer_reduite, deplacer, fenetre_du_fil, fenetre_existe, hwnd_de, poser, rect_fenetre, reveiller,
    sans_fantome, visible_et_style, voiler, vue_reduite,
};
pub use crate::bords::systeme::registre::choix_windows;
pub use crate::bords::systeme::ressources::{Ressources, ressources};
pub(crate) use crate::bords::systeme::reveil::ReveilDuFil;
