//! Ce que le banc demande à Windows : les fenêtres de `demo`, les gestes (messages et
//! `SendInput`), le presse-papiers, le registre, les points de l'écran et le temps de processeur.

mod fenetres;
mod gestes;
mod points;
mod presse_papiers;
mod processus;
mod registre;

use std::time::{Duration, Instant};

/// Ce que le banc a lu, ou pourquoi il ne l'a pas lu. Une mesure absente n'est jamais un zéro, une
/// liste vide ou « rien vu » : elle donne un écart, avec cette raison.
pub type Mesure<T> = Result<T, String>;

pub use fenetres::{
    CLASSE_CACHEE, Fenetre, SansFocus, au_premier_plan, classes_des_fenetres, differences, ecran, en_plus,
    explorateur, fenetre_cachee, fenetres, fermer, voilee, zone_cliente,
};
pub use gestes::{
    appui_court, clic_icone, cliquer, poser_la_souris, premier_plan, sans_verrou_de_premier_plan, taper,
    touche, touche_avec,
};
pub use points::{clarte, ecart, empreinte, encre, points, points_d_accent, rouges_verts};
pub use presse_papiers::{lire_presse_papiers, vider_presse_papiers};
pub use processus::{fils, fils_gourmands, processeur};
pub use registre::{diffuser, ecrire_dword, ecrire_octets, lire_dword, taille_du_pointeur};

/// Attend (au plus `delai`) que `test` rende quelque chose ; essaie toutes les 30 ms.
pub fn attendre<T>(delai: Duration, mut test: impl FnMut() -> Option<T>) -> Option<(T, Duration)> {
    let depart = Instant::now();
    loop {
        if let Some(t) = test() {
            return Some((t, depart.elapsed()));
        }
        if depart.elapsed() > delai {
            return None;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
}

/// Un geste ou un réglage dont on n'attend aucun effet : s'il n'est pas parti, « rien ne s'est
/// passé » ne prouve rien.
pub fn fait(parti: bool, quoi: &str) -> Mesure<()> {
    parti.then_some(()).ok_or_else(|| format!("pas fait : {quoi}"))
}

pub fn pause(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}
