//! Le **système Windows** (bloc L de la refonte, `docs/ORGANIGRAMME.md` §3.3) : ce qui parle à
//! Windows pour les fenêtres, l'écran, le thème, les polices et le sélecteur de dossier.
//! Chaque `unsafe` est commenté. Ce qui se décide sans Windows vit dans le cœur : le sens des
//! valeurs du registre (`ic_coeur::theme::choix_du_registre`), le choix des polices
//! (`ic_coeur::theme::polices`), les bornes du double-clic (`ic_coeur::gestes::clics`), la
//! place au changement d'échelle (`ic_coeur::placement`).
//!
//! Les chemins publics d'aujourd'hui restent : `systeme`, `echelle`, `apparence`, `polices`
//! et `verification` reprennent ces modules.
//!
//! - [`fenetre`] : DWM, place, premier plan, styles, opacité, réveil du volet, recherche d'une
//!   fenêtre d'egui, « pas de fantôme » ;
//! - [`ecran`] : l'écran, la souris, « Effets d'animation », le double-clic (C-112) ;
//! - [`echelle`] : le réglage d'échelle du processus (C-113) et le correctif du changement
//!   d'échelle de winit ; [`theme_winit`] : le thème de Windows jamais lu par winit (C-127) ;
//! - [`cachee`] : la seule fabrique de fenêtre cachée (icône unique, zone d'icônes, essais) ;
//! - [`reveil`] : le réveil du fil des fenêtres ;
//! - [`dossier`] : le sélecteur de dossier, jamais sur un chemin lent (C-111) ;
//! - [`enregistrer_sous`] : la boîte « Enregistrer sous » ; [`presse_papiers`] : le presse-papiers
//!   (C-137, C-138, C-142) ;
//! - [`registre`] : le thème lu dans le registre ;
//! - [`ressources`] : ce que le processus tient (mémoire, objets, poignées), contre les fuites ;
//! - [`apparence`] : le thème suivi en direct ; [`polices`] : les polices de Windows (C-92).

pub(crate) mod apparence;
pub(crate) mod polices;

pub(crate) mod cachee;
pub(crate) mod dossier;
pub(crate) mod echelle;
pub(crate) mod ecran;
pub(crate) mod enregistrer_sous;
pub(crate) mod fenetre;
pub(crate) mod presse_papiers;
pub(crate) mod registre;
pub(crate) mod ressources;
pub(crate) mod reveil;
pub(crate) mod theme_winit;

#[cfg(test)]
mod essais;
