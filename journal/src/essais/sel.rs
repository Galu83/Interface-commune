//! Le sel : gardé d'un lancement à l'autre ; s'il ne peut pas l'être, le journal le dit.

use super::outils::*;
use crate::ecrivain::SEL_REFUSE;

/// Le sel neuf est gardé, sans rien dire.
#[test]
fn un_sel_neuf_est_garde() {
    let b = Banc::new();
    let j = b.ouvrir();
    j.info("essai", "un");
    vider(&j);
    assert!(b.disque.sel.lock().unwrap().is_some());
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : un"]);
}

/// Le disque refuse de garder le sel neuf : il sert à ce lancement, et le journal le dit, une fois.
#[test]
fn un_sel_refuse_se_dit() {
    let b = Banc::new();
    b.disque.refuser(Action::Sel);
    let j = b.ouvrir();
    j.info("essai", "sur POSTE-INVENTE");
    vider(&j);
    assert!(b.disque.sel.lock().unwrap().is_none());
    let lignes = b.lignes(JOURNAL);
    assert_eq!(lignes[0], format!("[ATTENTION] journal : {SEL_REFUSE}"));
    assert!(lignes[1].starts_with("[INFO] essai : sur <nom#"), "{lignes:?}");
    assert_eq!(lignes.len(), 2, "{lignes:?}");
}
