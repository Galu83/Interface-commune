//! La file et le fil « journal » : noter n'attend jamais, rien ne se perd sans être compté.

use std::sync::atomic::Ordering;
use std::time::Duration;

use journal_commun_coeur::forme::{Heure, NiveauDeLigne};
use journal_commun_coeur::tenue::ATTENTE_MAX;

use super::outils::*;

#[test]
fn les_lignes_s_ecrivent_dans_l_ordre() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.info("a", "un");
    j.attention("b", "deux");
    j.erreur("c", "trois\nquatre");
    let heure = Heure::new(2000, 12, 31, 23, 59, 58, 999).unwrap();
    j.noter_a(heure, NiveauDeLigne::Info, "d", "venu d'ailleurs");
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL),
        [
            "[INFO] a : un",
            "[ATTENTION] b : deux",
            "[ERREUR] c : trois / quatre",
            "[INFO] d : venu d'ailleurs",
        ]
    );
    let tout = b.disque.texte(JOURNAL).unwrap();
    assert!(tout.contains("\n2001-02-03 04:05:06,007 [INFO] a"));
    assert!(tout.ends_with("2000-12-31 23:59:58,999 [INFO] d : venu d'ailleurs\n"));
}

/// Un disque qui ne répond plus : si noter l'attendait, l'essai ne finirait pas. La file pleine,
/// les suivants sont comptés, puis dits.
#[test]
fn noter_n_attend_jamais_et_la_file_pleine_se_compte() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    for n in 0..ATTENTE_MAX + 100 {
        j.info("essai", format!("message {n}"));
    }
    assert!(!j.vider(Duration::from_millis(1)));
    b.disque.porte.ouvrir();
    vider(&j);
    let lignes = b.lignes(JOURNAL);
    assert_eq!(lignes.len(), 1 + ATTENTE_MAX + 1);
    assert_eq!(
        lignes[ATTENTE_MAX],
        format!("[INFO] essai : message {}", ATTENTE_MAX - 1)
    );
    assert_eq!(
        lignes[ATTENTE_MAX + 1],
        "[ATTENTION] journal : 100 lignes perdues"
    );
}

/// Un disque qui refuse : les lignes sont comptées, et dites quand il accepte de nouveau.
#[test]
fn un_disque_qui_refuse_fait_compter_les_lignes() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.refuser(Action::Ajouter);
    for n in 0..3 {
        j.info("essai", format!("perdu {n}"));
    }
    vider(&j);
    b.disque.accepter(Action::Ajouter);
    j.info("essai", "enfin");
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL),
        ["[INFO] essai : enfin", "[ATTENTION] journal : 3 lignes perdues"]
    );
    // Dites une seule fois.
    j.info("essai", "encore");
    vider(&j);
    assert_eq!(b.lignes(JOURNAL).len(), 3);
}

/// Le fil « journal » meurt : relancé, il continue ; ce qu'il faisait est compté perdu.
#[test]
fn le_fil_mort_est_relance_une_fois() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.info("essai", "avant");
    vider(&j);
    b.disque.plante.store(1, Ordering::SeqCst);
    j.info("essai", "celui qui plante");
    j.info("essai", "après");
    b.attendre("la suite", |b| b.lignes(JOURNAL).len() == 3);
    assert_eq!(
        b.lignes(JOURNAL),
        [
            "[INFO] essai : avant",
            "[INFO] essai : après",
            "[ATTENTION] journal : 1 ligne perdue",
        ]
    );
}

/// Mort encore : plus rien ne s'écrit, tout se compte, et personne n'attend.
#[test]
fn le_fil_mort_deux_fois_compte_les_pertes() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.plante.store(2, Ordering::SeqCst);
    for n in 0..2 * ATTENTE_MAX {
        j.info("essai", format!("message {n}"));
    }
    attendre_la_fin(&j);
    assert!(!j.effacer(), "plus personne pour le suivre");
    j.info("essai", "trop tard");
    vider(&j);
    j.arreter();
    assert_eq!(b.lignes(JOURNAL), [""; 0]);
    assert_eq!(j.partage().perdus(), 2 * ATTENTE_MAX as u64 + 1);
}

/// Un disque qui ne répond plus ne retient ni l'arrêt, ni la disparition du dernier exemplaire :
/// l'essai ne finirait pas.
#[test]
fn l_arret_n_attend_pas_un_disque_qui_ne_repond_plus() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    j.arreter();
    drop(j);
    b.disque.porte.ouvrir();
}

/// L'arrêt rend la main quand tout est écrit.
#[test]
fn l_arret_rend_la_main_quand_tout_est_ecrit() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.info("essai", "le dernier");
    j.arreter();
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : le dernier"]);
}

/// À l'arrêt : ce qui attendait, puis les bilans, puis les pertes ; ensuite, plus rien n'entre.
#[test]
fn l_arret_ecrit_ce_qui_attend_et_les_bilans() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.erreur("essai", "panne");
    b.disque.porte.attendre();
    j.erreur("essai", "panne");
    j.erreur("essai", "panne");
    j.info("essai", "le dernier");
    j.arreter(); // Le disque ne répond plus : il rend la main quand même.
    b.disque.porte.ouvrir();
    attendre_la_fin(&j);
    j.info("essai", "trop tard");
    j.devenir_principal();
    assert_eq!(
        b.lignes(JOURNAL),
        [
            "[ERREUR] essai : panne",
            "[INFO] essai : le dernier",
            "[ERREUR] essai : répété 2 fois : panne",
        ]
    );
    assert_eq!(j.partage().perdus(), 1);
}

/// Le dernier exemplaire qui disparaît arrête le journal ; les autres, non.
#[test]
fn le_dernier_exemplaire_arrete_le_journal() {
    let b = Banc::new();
    let j = b.ouvrir();
    let autre = j.clone();
    j.erreur("essai", "panne");
    drop(j);
    autre.erreur("essai", "panne");
    vider(&autre);
    assert_eq!(b.lignes(JOURNAL).len(), 1);
    drop(autre);
    b.attendre("le bilan", |b| b.lignes(JOURNAL).len() == 2);
}

/// Les erreurs répétées : le bilan vient tout seul, quand le temps passe.
#[test]
fn une_erreur_repetee_se_dit_au_bout_de_dix_minutes() {
    let b = Banc::new();
    let j = b.ouvrir();
    for _ in 0..38 {
        j.erreur("essai", "panne");
    }
    vider(&j);
    assert_eq!(b.lignes(JOURNAL), ["[ERREUR] essai : panne"]);
    b.bord.avancer(11);
    j.info("essai", "réveil");
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL)[1..],
        ["[ERREUR] essai : répété 37 fois : panne", "[INFO] essai : réveil"]
    );
}
