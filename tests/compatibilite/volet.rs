//! Le volet, ses demandes et son ouverture (C-123, C-130).

use interface_commune as ic;

/// Ce que `main` a ajouté pour ouvrir le volet par le logiciel (C-123).
#[test]
fn ouvrir_le_volet() {
    let _: fn(&ic::horloge::Poste, Option<&str>) = ic::horloge::Poste::ouvrir_volet;
}

/// Ce que `main` a ajouté pour les demandes pas lues (C-130).
#[test]
fn les_demandes_pas_lues() {
    use std::time::Duration;
    let _: Duration = ic::fenetres::DEMANDE_OUBLIEE;
    let _: fn(&ic::fenetres::Reception) -> Option<Duration> = ic::fenetres::Reception::attente;
}
