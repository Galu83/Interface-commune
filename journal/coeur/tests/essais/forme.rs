//! La forme de la ligne : composée, puis relue.

use journal_commun_coeur::forme::{LIGNE_MAX, en_tete};
use journal_commun_coeur::{Heure, NiveauDeLigne, composer, nettoyer, relire};
use proptest::prelude::*;

use super::{caches, sel};

fn heure() -> Heure {
    Heure::new(2031, 2, 3, 4, 5, 6, 7).unwrap()
}

fn ligne(message: &str) -> String {
    composer(
        heure(),
        NiveauDeLigne::Info,
        "essai.forme",
        &nettoyer(message, &caches(), &sel()),
    )
}

#[test]
fn une_ligne_composee() {
    assert_eq!(
        ligne("bonjour"),
        "2031-02-03 04:05:06,007 [INFO] essai.forme : bonjour"
    );
    for (niveau, nom) in [
        (NiveauDeLigne::Info, "INFO"),
        (NiveauDeLigne::Attention, "ATTENTION"),
        (NiveauDeLigne::Erreur, "ERREUR"),
    ] {
        let l = composer(heure(), niveau, "a", &nettoyer("x", &caches(), &sel()));
        assert_eq!(l, format!("2031-02-03 04:05:06,007 [{nom}] a : x"));
        assert_eq!(relire(&l).map(|l| l.niveau), Some(niveau));
    }
}

#[test]
fn un_message_tient_sur_une_seule_ligne() {
    let debut = "2031-02-03 04:05:06,007 [INFO] essai.forme : ";
    assert_eq!(
        ligne("un\r\ndeux\n\n  trois\tquatre \r\n"),
        format!("{debut}un / deux / trois quatre")
    );
    assert_eq!(
        ligne("un\u{2028}deux\u{2029}trois"),
        format!("{debut}un / deux / trois")
    );
    // Une fausse ligne glissée dans un message n'en devient pas une.
    let piege = ligne("x\n2031-02-03 04:05:06,007 [ERREUR] faux : y");
    assert_eq!(piege.lines().count(), 1);
    assert_eq!(relire(&piege).unwrap().niveau, NiveauDeLigne::Info);
    assert_eq!(ligne(""), debut);
    assert_eq!(relire(&ligne("")).unwrap().message, "");
}

#[test]
fn un_auteur_qui_ne_convient_pas_est_corrige() {
    let n = nettoyer("x", &caches(), &sel());
    let l = composer(heure(), NiveauDeLigne::Info, "un auteur : é]", &n);
    assert_eq!(relire(&l).unwrap().auteur, "un-auteur-----");
    assert_eq!(
        relire(&composer(heure(), NiveauDeLigne::Info, "", &n))
            .unwrap()
            .auteur,
        "-"
    );
    let long = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz";
    assert!(relire(&composer(heure(), NiveauDeLigne::Info, long, &n)).is_some());
}

#[test]
fn une_ligne_trop_longue_est_coupee() {
    let l = ligne(&"é".repeat(3 * LIGNE_MAX));
    assert_eq!(l.chars().count(), LIGNE_MAX);
    assert!(l.ends_with("é…") && relire(&l).is_some());
}

#[test]
fn une_ligne_relue() {
    let l = relire("2031-02-03 04:05:06,007 [ERREUR] essai : un : deux").unwrap();
    assert_eq!(
        (l.heure, l.niveau, l.auteur, l.message),
        (heure(), NiveauDeLigne::Erreur, "essai", "un : deux")
    );
}

#[test]
fn une_ligne_inconnue_n_est_pas_a_nous() {
    for inconnue in [
        "",
        "bonjour",
        // Les anciennes formes des logiciels.
        "2031-02-03 04:05:06 [INFO] bonjour",
        "2031-02-03 04:05:06,007 INFO essai : bonjour",
        // Presque.
        "2031-02-03 04:05:06,007 [info] essai : x",
        "2031-02-03 04:05:06,007 [AUTRE] essai : x",
        "2031-02-03 04:05:06,007 [INFO] essai: x",
        "2031-02-03 04:05:06,007 [INFO] un essai : x",
        "2031-02-03 04:05:06,007 [INFO]  : x",
        "2031-02-03 04:05:06.007 [INFO] essai : x",
        "2031-13-03 04:05:06,007 [INFO] essai : x",
        "2031-02-00 04:05:06,007 [INFO] essai : x",
        "2031-02-03 24:05:06,007 [INFO] essai : x",
        "+031-02-03 04:05:06,007 [INFO] essai : x",
        " 2031-02-03 04:05:06,007 [INFO] essai : x",
        "2031-02-03 04:05:06,007 [INFO] essai : x\ty",
        "2031-02-03 04:05:06,007 [INFO] essai : x\n",
        "é031-02-03 04:05:06,007 [INFO] essai : x",
        "Journal de Invente, format 1",
    ] {
        assert_eq!(relire(inconnue), None, "{inconnue:?}");
    }
    assert_eq!(
        relire(&format!("{}{}", ligne(""), "x".repeat(LIGNE_MAX))),
        None,
        "trop longue"
    );
}

#[test]
fn une_heure_impossible_est_refusee() {
    assert_eq!(Heure::new(2031, 0, 1, 0, 0, 0, 0), None);
    assert_eq!(Heure::new(2031, 1, 32, 0, 0, 0, 0), None);
    assert_eq!(Heure::new(2031, 1, 1, 0, 60, 0, 0), None);
    assert_eq!(Heure::new(2031, 1, 1, 0, 0, 60, 0), None);
    assert_eq!(Heure::new(2031, 1, 1, 0, 0, 0, 1000), None);
    assert_eq!(Heure::new(10_000, 1, 1, 0, 0, 0, 0), None);
}

#[test]
fn la_premiere_ligne() {
    assert_eq!(en_tete("Invente"), "Journal de Invente, format 1");
}

proptest! {
    /// Toute ligne composée tient sur une ligne et se relit à l'identique.
    #[test]
    fn toute_ligne_composee_se_relit(
        message in "(?s).{0,200}",
        (annee, mois, jour) in (0u16..=9999, 1u8..=12, 1u8..=31),
        (h, m, s, ms) in (0u8..24, 0u8..60, 0u8..60, 0u16..1000),
        n in 0usize..3,
    ) {
        let quand = Heure::new(annee, mois, jour, h, m, s, ms).unwrap();
        let l = composer(quand, NiveauDeLigne::TOUS[n], "essai", &nettoyer(&message, &caches(), &sel()));
        prop_assert!(l.lines().count() == 1, "{l:?}");
        let lue = relire(&l).unwrap();
        prop_assert_eq!((lue.heure, lue.niveau, lue.auteur), (quand, NiveauDeLigne::TOUS[n], "essai"));
    }

    /// Aucun texte ne fait planter la lecture.
    #[test]
    fn aucun_texte_ne_fait_planter_la_lecture(texte in "\\PC{0,80}", coupe in 0usize..50) {
        let _ = relire(&texte);
        let entiere = "2031-02-03 04:05:06,007 [INFO] essai : x";
        let _ = relire(&format!("{}{texte}", &entiere[..coupe.min(entiere.len())]));
    }
}
