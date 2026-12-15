//! Le sel : son fichier ; gardé d'un lancement à l'autre ; s'il ne peut pas l'être, le journal
//! le dit. Tous ses essais sont ici.

use super::outils::*;
use crate::ecrivain::SEL_REFUSE;
use crate::sel::{ecrire, lire};

#[test]
fn aller_et_retour_et_refus_d_un_fichier_abime() {
    let sel = *b"un sel d'essai !";
    assert_eq!(lire(&ecrire(sel)), Some(sel));
    assert_eq!(lire(&ecrire([0; 16])), Some([0; 16]));
    let bon = ecrire(sel);
    for abime in [
        String::new(),
        bon.trim_end().to_string(),
        bon.replace("sel 1", "sel 2"),
        bon.replace('\n', "0\n"),
        bon.replacen(char::is_numeric, "g", 2),
        format!("sel 1 +{:031x}\n", 7),
    ] {
        assert_eq!(lire(&abime), None);
    }
}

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

/// Le sel abîmé est refait ; un bon sel est gardé.
#[test]
fn le_sel_abime_est_refait() {
    for (avant, garde) in [
        (None, false),
        (Some("n'importe quoi".to_string()), false),
        (Some(ecrire([7; 16])), true),
    ] {
        let b = Banc::new();
        *b.disque.sel.lock().unwrap() = avant.clone();
        let j = b.ouvrir();
        j.info("essai", "un");
        vider(&j);
        let apres = b.disque.sel.lock().unwrap().clone();
        assert!(lire(apres.as_deref().unwrap()).is_some());
        assert_eq!(apres == avant, garde);
    }
}

/// Un autre lancement crée le sel entre la lecture de celui-ci et sa création : c'est le sien qui
/// sert, sans rien dire, et les mêmes noms ont les mêmes codes dans les deux.
#[test]
fn le_sel_cree_par_un_autre_lancement_sert() {
    let autre = ecrire([9; 16]);
    let b = Banc::new();
    *b.disque.sel_d_un_autre.lock().unwrap() = Some(autre.clone());
    let j = b.ouvrir();
    j.info("essai", "sur POSTE-INVENTE");
    vider(&j);
    assert_eq!(b.disque.sel.lock().unwrap().as_deref(), Some(autre.as_str()));
    // Le même message, ce sel déjà là : la même ligne, et rien d'autre.
    let deja = Banc::new();
    *deja.disque.sel.lock().unwrap() = Some(autre);
    let k = deja.ouvrir();
    k.info("essai", "sur POSTE-INVENTE");
    vider(&k);
    assert_eq!(b.lignes(JOURNAL), deja.lignes(JOURNAL));
    // La ligne attendue, écrite en dur pour ce sel : une erreur partagée par les deux lancements
    // (le même chemin les écrit) se verrait ici.
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : sur <nom#3a7c78>"]);
}
