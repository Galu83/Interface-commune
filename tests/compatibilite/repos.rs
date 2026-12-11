//! La sonde et le thème au repos (C-126 à C-128).

use interface_commune as ic;

/// Ce que `main` a ajouté à `sonde`, `apparence`, `fenetres` et `volet` (C-126 à C-128).
#[test]
fn les_noms_et_les_signatures_restent() {
    let _: fn() = ic::sonde::au_repos;
    let _: fn(&str) -> Option<bool> = ic::sonde::fil_au_repos;
    let _: fn() -> ic::apparence::EcouteDeWindows = ic::apparence::ecouter_windows;
    let _: fn(u32) -> bool = ic::apparence::message_de_windows;
    let _: fn() -> bool = ic::apparence::windows_ecoute;
    const { assert!(ic::apparence::est_un_message_du_theme(0x001A)) };
    let _: fn(&std::sync::Arc<ic::fenetres::Liens>) -> ic::sonde::Inscription =
        ic::fenetres::inscrire_le_fil_des_fenetres;
    let _: fn() -> u64 = ic::volet::reveils_de_la_logique;
}

/// `Apparence` reste sans `Drop` : un logiciel en prend un champ.
#[test]
fn un_champ_de_l_apparence_se_prend() {
    let _palette = ic::apparence::Apparence::de(Default::default(), Some(true)).palette;
}
