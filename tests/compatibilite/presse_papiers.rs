//! Ce que prend, pour copier et coller dans ses champs (C-142), un logiciel qui ouvre sa fenêtre
//! lui-même : les deux, toujours ensemble.

use interface_commune as ic;

#[test]
fn les_noms_et_les_signatures_restent() {
    let _: fn(&mut eframe::NativeOptions) = ic::presse_papiers::laisser_les_raccourcis;
    let _: fn(&egui::Context) = ic::presse_papiers::brancher;
}

/// egui laisse les raccourcis au greffon.
#[test]
fn les_raccourcis_sont_laisses() {
    let mut options = eframe::NativeOptions::default();
    assert!(options.clipboard_shortcuts);
    ic::presse_papiers::laisser_les_raccourcis(&mut options);
    assert!(!options.clipboard_shortcuts);
}
