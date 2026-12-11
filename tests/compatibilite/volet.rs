//! Le volet, ses demandes et son ouverture (C-123, C-130).

use interface_commune as ic;

/// Ce que `main` a ajouté pour ouvrir le volet par le logiciel (C-123).
#[test]
fn ouvrir_le_volet() {
    let _: fn(&ic::horloge::Poste, Option<&str>) = ic::horloge::Poste::ouvrir_volet;
    let _: fn(
        &ic::fenetres::Liens,
        &ic::fenetres::Demandes,
        ic::place::Rect,
        Option<String>,
        std::time::Instant,
    ) -> ic::fenetres::Aiguillage = ic::fenetres::ouvrir_le_volet;
    let liens = ic::fenetres::Liens::default();
    liens.poser_alerte(Some("cle".into()));
    let pris: Option<String> = liens.prendre_alerte();
    assert_eq!(pris.as_deref(), Some("cle"));
    let _: &std::sync::Mutex<Option<String>> = &liens.alerte_voulue;
}

/// Ce que `main` a ajouté pour les demandes pas lues (C-130).
#[test]
fn les_demandes_pas_lues() {
    use ic::fenetres::{DejaMontree, NonLues};
    use ic::theme::Surface;
    use std::time::{Duration, Instant};
    let _: Duration = ic::fenetres::DEMANDE_OUBLIEE;
    let t = Instant::now();
    let mut n = NonLues::default();
    n.envoyee(t);
    let _: Option<Duration> = n.attente(t);
    let _: Option<(Duration, usize)> = n.oubliee(t);
    n.refusee();
    n.lue();
    let _: fn(bool, bool) -> DejaMontree = ic::fenetres::deja_montree;
    let _ = [DejaMontree::Rien, DejaMontree::Relancer, DejaMontree::Rouvrir];
    let _: fn(Surface) -> &'static str = ic::fenetres::nom_de;
    let _: fn(Duration, usize, Option<(bool, &str)>) -> String = ic::fenetres::phrase_demande_oubliee;
    let _: fn(Surface, DejaMontree, Duration) -> String = ic::fenetres::phrase_deja_montree;
    let _: fn(Surface, u8, Duration) -> String = ic::fenetres::phrase_ouverture_annulee;
    let _: fn(Duration) -> String = ic::fenetres::phrase_lue_en_retard;
    let _: fn(Duration) -> String = ic::fenetres::phrase_pas_lues_a_la_sortie;
    let _: fn(&ic::fenetres::Reception) -> Option<Duration> = ic::fenetres::Reception::attente;
}
