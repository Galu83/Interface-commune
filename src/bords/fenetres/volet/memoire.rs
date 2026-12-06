//! La mémoire tenue par egui dans le contexte de la fenêtre du volet ([`MemoireEgui`]),
//! mesurée dans son dessin toutes les [`MESURE_EGUI_TOUTES_LES`] images : un diagnostic de
//! fuite pour les essais d'endurance des logiciels.

use std::sync::atomic::{AtomicU64, Ordering};

use eframe::egui;

/// La mémoire tenue par egui dans le contexte du volet, partagé par le volet, le petit menu,
/// les Paramètres, les autres fenêtres et les briques du logiciel. Diagnostic d'une fuite :
/// si la mémoire privée du logiciel monte et pas ces nombres, la mémoire se perd hors d'egui
/// (pilote OpenGL, Windows, le code du logiciel).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoireEgui {
    /// Le nombre d'images où la mesure a été prise (0 : jamais encore).
    pub image: u64,
    /// Les textures allouées (l'atlas des polices, les images, les captures…).
    pub textures: u64,
    /// Leurs octets (largeur × hauteur × octets par pixel).
    pub octets_textures: u64,
    /// Les octets gardés par les chargeurs d'images d'egui (`ctx.loaders()`), une adresse
    /// d'image qui change à chaque image y fait monter.
    pub octets_chargeurs: u64,
}

/// La mesure de [`MemoireEgui`] est reprise toutes les tant d'images (la première comprise).
pub(super) const MESURE_EGUI_TOUTES_LES: u64 = 60;

/// La dernière mesure, dans l'ordre des champs de [`MemoireEgui`].
// ÉTAT GLOBAL : lu par `memoire_egui()`, fonction publique sans poignée vers la boucle (comme
// `IMAGES_DESSINEES`) ; doit survivre à la recréation de la boucle après une panique.
static MEMOIRE_EGUI: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Voir [`MemoireEgui`] : la dernière mesure, prise dans le dessin du volet toutes les 60
/// images. Sans image (fenêtre au repos), elle ne bouge plus.
pub fn memoire_egui() -> MemoireEgui {
    MemoireEgui {
        image: MEMOIRE_EGUI[0].load(Ordering::Acquire),
        textures: MEMOIRE_EGUI[1].load(Ordering::Acquire),
        octets_textures: MEMOIRE_EGUI[2].load(Ordering::Acquire),
        octets_chargeurs: MEMOIRE_EGUI[3].load(Ordering::Acquire),
    }
}

/// Prend la mesure de [`MemoireEgui`] sur ce contexte, à l'image n° `image` (comptée depuis 1).
pub(super) fn mesurer_egui(ctx: &egui::Context, image: u64) {
    let (textures, octets_textures) = {
        let gestion = ctx.tex_manager();
        let gestion = gestion.read();
        let octets = gestion
            .allocated()
            .map(|(_, meta)| meta.bytes_used() as u64)
            .sum::<u64>();
        (gestion.num_allocated() as u64, octets)
    };
    let chargeurs = ctx.loaders();
    let octets_chargeurs = [
        chargeurs
            .bytes
            .lock()
            .iter()
            .map(|c| c.byte_size() as u64)
            .sum::<u64>(),
        chargeurs
            .image
            .lock()
            .iter()
            .map(|c| c.byte_size() as u64)
            .sum::<u64>(),
        chargeurs
            .texture
            .lock()
            .iter()
            .map(|c| c.byte_size() as u64)
            .sum::<u64>(),
    ]
    .iter()
    .fold(0u64, |total, o| total.saturating_add(*o));
    for (case, valeur) in MEMOIRE_EGUI
        .iter()
        .zip([image, textures, octets_textures, octets_chargeurs])
    {
        case.store(valeur, Ordering::Release);
    }
}
