//! Les polices du dessin : les familles d'egui de chaque usage (texte, semibold, grand titre,
//! icônes). Le dessin ne lit rien sur le disque : les bords lisent les polices de Windows au
//! démarrage et les posent dans egui (`ctx.set_fonts`) ; le dessin les y trouve, par leur nom
//! ([`ic_coeur::theme::polices`]).

use egui::{FontFamily, FontId};

use ic_coeur::theme::polices as plan;

use crate::theme::TAILLE_TITRE_VOLET;

/// Le titre d'une carte qui attend une réponse (« Conserver ces modifications ? », l'état de
/// la mise à jour), en points : entre le titre de section et le sous-titre de Windows 11.
const TAILLE_TITRE_CARTE: f32 = 18.0;

/// Le texte courant, à cette taille (points).
pub fn texte(taille: f32) -> FontId {
    FontId::proportional(taille)
}

/// Semibold : titres de section, élément choisi, état.
pub fn semibold(taille: f32) -> FontId {
    FontId::new(taille, FontFamily::Name(plan::SEMIBOLD.into()))
}

/// Semibold à la taille optique des grands titres (titre de page, gros titre du volet).
pub(crate) fn titre(taille: f32) -> FontId {
    FontId::new(taille, FontFamily::Name(plan::TITRE.into()))
}

/// Le titre d'une petite fenêtre (fenêtre simple, « Signaler un problème ») : le sous-titre
/// de Windows 11, à la taille du gros titre du volet.
pub(crate) fn titre_de_fenetre() -> FontId {
    semibold(TAILLE_TITRE_VOLET)
}

/// Le titre d'une carte qui attend une réponse.
pub(crate) fn titre_de_carte() -> FontId {
    semibold(TAILLE_TITRE_CARTE)
}

/// Les icônes (Segoe Fluent Icons), dessinées à leur taille réelle.
pub fn icones(taille: f32) -> FontId {
    FontId::new(taille, FontFamily::Name(plan::ICONES.into()))
}

/// La police d'icônes **posée dans egui** a-t-elle ce caractère ? Rien n'est lu sur le disque :
/// egui connaît les caractères de chaque police posée, et retient la liste à la première
/// demande. Seule la police d'icônes compte, pas celle du texte qui la complète dans sa famille.
/// Sans police posée (hors Windows) : `false`. Sert à retomber sur une lettre quand un glyphe
/// manque, jamais à dessiner un carré vide.
pub(crate) fn icone_posee(ctx: &egui::Context, c: char) -> bool {
    let famille = FontFamily::Name(plan::ICONES.into());
    ctx.fonts_mut(|f| {
        f.characters(&famille)
            .get(&c)
            .is_some_and(|noms| noms.iter().any(|n| n == plan::ICONES))
    })
}
