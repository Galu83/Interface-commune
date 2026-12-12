//! Le mode détaillé : son fichier à part, borné, effacé à l'extinction.

use journal_commun_coeur::tenue::{DETAILLE_SECONDES, TAILLE_MAX};

use super::outils::*;

#[test]
fn le_detaille_a_son_fichier_a_part() {
    let b = Banc::new();
    let j = b.principal();
    j.detaille("essai", "éteint, jamais écrit");
    assert!(!j.detaille_allume());
    j.allumer_detaille(ALLUME);
    assert!(j.detaille_allume());
    j.detaille("essai", "un détail");
    j.info("essai", "une ligne");
    vider(&j);
    assert_eq!(b.lignes(DETAILLE), ["[INFO] essai : un détail"]);
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : une ligne"]);
    assert_eq!(b.relues().len(), 1);
    j.eteindre_detaille();
    vider(&j);
    assert_eq!(b.disque.texte(DETAILLE), None);
    j.detaille("essai", "éteint, jamais écrit");
    vider(&j);
    assert_eq!(b.disque.texte(DETAILLE), None);
}

/// Au bout de 24 h, il s'éteint seul, même si le logiciel n'y pense pas.
#[test]
fn le_detaille_s_eteint_seul() {
    let b = Banc::new();
    let j = b.ouvrir_avec(b.reglages().detaille(Some(ALLUME)));
    j.devenir_principal();
    j.detaille("essai", "un détail");
    vider(&j);
    assert!(b.disque.texte(DETAILLE).is_some());
    b.bord.avancer(DETAILLE_SECONDES / 60);
    assert!(!j.detaille_allume());
    j.detaille("essai", "trop tard");
    j.info("essai", "réveil");
    vider(&j);
    assert_eq!(b.disque.texte(DETAILLE), None);
    assert!(b.declare().is_some());
}

/// À l'ouverture, s'il est éteint, ce qui en restait s'efface ; allumé, il continue.
#[test]
fn a_l_ouverture_le_detaille_eteint_s_efface() {
    for (depuis, reste) in [(None, false), (Some(ALLUME), true)] {
        let b = Banc::new();
        b.disque.poser(DETAILLE, EN_TETE);
        let j = b.ouvrir_avec(b.reglages().detaille(depuis));
        j.devenir_principal();
        vider(&j);
        assert_eq!(b.disque.texte(DETAILLE).is_some(), reste);
        assert_eq!(b.declare().is_some(), !reste);
    }
}

/// À l'ouverture, un effacement refusé du détaillé éteint est refait à la minute.
#[test]
fn a_l_ouverture_un_effacement_refuse_est_refait() {
    let b = Banc::new();
    b.disque.poser(DETAILLE, EN_TETE);
    b.disque.refuser(Action::Effacer);
    let j = b.principal();
    vider(&j);
    assert!(b.disque.texte(DETAILLE).is_some());
    b.disque.accepter(Action::Effacer);
    b.bord.avancer(2);
    j.info("essai", "réveil");
    vider(&j);
    assert_eq!(b.disque.texte(DETAILLE), None);
}

/// Éteindre retire ce qui attendait pour le détaillé, pas le reste ; un effacement qui attendait
/// passe toujours.
#[test]
fn eteindre_ne_retire_que_le_detaille() {
    let b = Banc::new();
    let j = b.principal();
    j.info("essai", "avant");
    vider(&j);
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    assert!(j.effacer());
    j.info("essai", "entre");
    j.eteindre_detaille();
    j.info("essai", "après");
    b.disque.porte.ouvrir();
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL),
        ["[INFO] essai : entre", "[INFO] essai : après"]
    );
}

/// Effacer ne retire pas un allumage qui attendait.
#[test]
fn effacer_garde_l_allumage_qui_attend() {
    let b = Banc::new();
    let j = b.principal();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    j.allumer_detaille(ALLUME);
    assert!(j.effacer());
    b.disque.porte.ouvrir();
    j.detaille("essai", "un détail");
    vider(&j);
    assert_eq!(b.lignes(DETAILLE), ["[INFO] essai : un détail"]);
}

/// Plein, il recommence sans garder de copie.
#[test]
fn le_detaille_tourne_sans_copie() {
    let b = Banc::new();
    let plein = "x".repeat(TAILLE_MAX as usize - 60);
    b.disque.poser(DETAILLE, &format!("{EN_TETE}{plein}\n"));
    let j = b.ouvrir_avec(b.reglages().detaille(Some(ALLUME)));
    j.devenir_principal();
    j.detaille("essai", "un détail de plus, qui n'a plus la place d'entrer");
    vider(&j);
    assert_eq!(b.lignes(DETAILLE).len(), 1);
    assert_eq!(b.disque.noms(), [JOURNAL, DETAILLE]);
}

/// L'extinction retire ce qui attendait encore d'être écrit ; un effacement refusé est refait.
#[test]
fn l_extinction_n_oublie_rien() {
    let b = Banc::new();
    let j = b.ouvrir_avec(b.reglages().detaille(Some(ALLUME)));
    j.devenir_principal();
    j.detaille("essai", "écrit");
    vider(&j);
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    j.detaille("essai", "qui attend");
    b.disque.refuser(Action::Effacer);
    j.eteindre_detaille();
    b.disque.porte.ouvrir();
    vider(&j);
    assert_eq!(b.lignes(DETAILLE), ["[INFO] essai : écrit"]);
    b.disque.accepter(Action::Effacer);
    b.bord.avancer(2);
    j.info("essai", "réveil");
    vider(&j);
    assert_eq!(b.disque.texte(DETAILLE), None);
}
