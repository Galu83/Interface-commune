//! Le banc d'essai des huit vérifications « à la main » (`docs/A-LA-MAIN.md`) : il lance `demo`
//! sur le bureau d'une machine jetable de GitHub (`.github/workflows/banc.yml`), fait les gestes
//! (messages de rappel de l'icône, `SendInput`, UI Automation pour la boîte de Windows), change les
//! vrais réglages de cette machine (thème, accent, historique du presse-papiers) et lit les
//! compteurs de `demo --compteurs`.
//!
//! **Jamais ailleurs** : il refuse de tourner sans `GITHUB_ACTIONS=true` (il prend la souris, le
//! clavier, le presse-papiers et les réglages de la session).
//!
//! Lancement : `banc <dossier d'essais>` ; `demo.exe` est pris à côté de ce programme.
//! `BANC_DUREES=courtes` raccourcit les attentes (C-126 et C-132) pour mettre le banc au point :
//! un tel passage n'est pas une preuve, et finit en échec.
//!
//! Le journal ne dit que des compteurs et des verdicts, un par ligne :
//! `C-127 : OK <preuve courte>` ou `C-127 : ÉCART <ce qui manque>` ; un écart fait échouer le
//! passage. Aucune capture n'est gardée : les points de l'écran ne sont lus qu'en mémoire (clarté,
//! teinte d'accent, encre d'une ligne).

#![cfg_attr(not(windows), allow(missing_docs, reason = "rien hors de Windows"))]
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::too_many_lines,
    reason = "un banc d'essai : tout échec l'arrête, les tableaux sont lus à des places sûres"
)]
#![allow(
    clippy::let_underscore_must_use,
    reason = "un appel de Windows qui échoue se voit à ce que le banc relève ensuite"
)]
#![allow(clippy::print_stdout, reason = "le banc dit ses verdicts")]
#![allow(
    unsafe_code,
    reason = "les gestes, le presse-papiers et les points de l'écran passent par Windows"
)]

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
mod banc;
#[cfg(windows)]
mod boite;
#[cfg(windows)]
mod bord;

#[cfg(windows)]
fn main() {
    std::process::exit(banc::principal());
}
