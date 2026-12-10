//! Aucune ligne pas nettoyée n'atteint le disque, par aucun chemin.

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::spawn;

use super::outils::*;
use crate::plantage::{Accident, secourir};
use crate::{Compte, Heure, Journal, Niveau, Refus};

/// Un message plein de données privées inventées (le chemin à la fin : tout ce qui le suit part
/// avec lui).
const PRIVE: &str = "Exemple sur POSTE-INVENTE (Casque Zoé), 192.0.2.7, zoe@example.org, \
    C:\\Users\\exemple\\Secrets\\lettre.txt";

fn rien_de_prive(texte: &str) {
    let bas = texte.to_lowercase();
    for mot in [
        "exemple", "poste", "invente", "zoé", "zoe", "192.0", "example", "secrets", "lettre",
    ] {
        assert!(!bas.contains(mot), "« {mot} » est sorti : {texte}");
    }
}

fn plantage() -> Accident {
    Accident {
        fichier: r"C:\Users\exemple\projet\src\moteur.rs".into(),
        ligne: 3,
        message: PRIVE.into(),
        le_sien: false,
    }
}

fn tout_noter(j: &Journal) {
    j.info("essai", PRIVE);
    j.attention("essai", PRIVE);
    for _ in 0..3 {
        j.erreur("essai", PRIVE);
    }
    j.detaille("essai", PRIVE);
    j.noter_a(Heure::INCONNUE, Niveau::Info, "essai", PRIVE);
}

#[test]
fn rien_de_prive_par_aucun_chemin() {
    for principal in [false, true] {
        let b = Banc::new();
        let j = b.ouvrir_avec(b.reglages().detaille(Some(ALLUME)));
        j.cacher("Casque Zoé").unwrap();
        if principal {
            j.devenir_principal();
        }
        // La file, l'en-tête, le détaillé.
        tout_noter(&j);
        vider(&j);
        // Le bilan.
        b.bord.avancer(11);
        tout_noter(&j);
        vider(&j);
        // Le plantage, avec une file pleine.
        b.disque.porte.fermer();
        j.info("essai", PRIVE);
        b.disque.porte.attendre();
        tout_noter(&j);
        let (partage, accident) = (Arc::clone(j.partage()), plantage());
        let secours = spawn(move || secourir(&partage, &accident));
        attendre_la_file(&j);
        b.disque.porte.ouvrir();
        secours.join().unwrap();
        // L'arrêt.
        tout_noter(&j);
        j.arreter();
        attendre_la_fin(&j);

        let tout = b.disque.tout();
        for signe in ["répété", "plantage, moteur.rs:3", "<adresse>", EN_TETE] {
            assert!(tout.contains(signe), "{signe} : {tout}");
        }
        assert!(b.disque.texte(DETAILLE).is_some_and(|t| t.lines().count() > 3));
        rien_de_prive(&tout);
        rien_de_prive(&b.relues().concat());
        rien_de_prive(&j.rapport(PRIVE));
    }
}

/// Rien n'est écrit tant que les noms à cacher ne sont pas connus, pas même par un plantage.
#[test]
fn rien_avant_de_savoir_quoi_cacher() {
    let b = Banc::new();
    b.bord.0.noms.fermer();
    let j = b.ouvrir();
    j.cacher("Casque Zoé").unwrap();
    b.bord.0.noms.attendre();
    tout_noter(&j);
    assert_eq!(b.disque.noms(), [""; 0]);
    secourir(j.partage(), &plantage());
    rien_de_prive(&b.disque.tout());
    b.bord.0.noms.ouvrir();
    tout_noter(&j);
    vider(&j);
    rien_de_prive(&b.disque.tout());
}

/// Un rapport demandé pendant que le journal s'ouvre encore demande lui-même quoi cacher.
#[test]
fn le_rapport_sait_quoi_cacher() {
    let b = Banc::new();
    b.bord.0.noms.fermer();
    let j = b.ouvrir();
    j.cacher("Casque Zoé").unwrap();
    b.bord.0.noms.attendre();
    let autre = j.clone();
    let rapport = spawn(move || autre.rapport(PRIVE));
    // Lui et le fil « journal » : aucun des deux ne sait encore.
    b.bord.0.noms.attendre_les(2);
    b.bord.0.noms.ouvrir();
    rien_de_prive(&rapport.join().unwrap());
}

/// Un nom ajouté en route est caché dans ce qui attend encore.
#[test]
fn un_nom_de_plus_est_cache_aussitot() {
    let b = Banc::new();
    let j = b.ouvrir();
    b.disque.porte.fermer();
    j.info("essai", "celui qui bloque");
    b.disque.porte.attendre();
    j.info("essai", "Casque Zoé branché");
    j.cacher("Casque Zoé").unwrap();
    b.disque.porte.ouvrir();
    vider(&j);
    assert!(b.lignes(JOURNAL)[1].starts_with("[INFO] essai : <nom#"));
}

/// Et dans un bilan, même si le message répété est passé avant lui.
#[test]
fn un_nom_de_plus_est_cache_dans_les_bilans() {
    let b = Banc::new();
    let j = b.ouvrir();
    for _ in 0..3 {
        j.erreur("essai", "Casque Zoé perdu");
    }
    vider(&j);
    j.cacher("Casque Zoé").unwrap();
    b.bord.avancer(11);
    j.info("essai", "réveil");
    vider(&j);
    let bilan = &b.lignes(JOURNAL)[1];
    assert!(
        bilan.starts_with("[ERREUR] essai : répété 2 fois : <nom#"),
        "{bilan}"
    );
}

/// Un logiciel qui donne trop de noms : ceux du PC sont cachés quand même, et le refus se voit.
#[test]
fn trop_de_noms_n_empechent_pas_ceux_du_pc() {
    let b = Banc::new();
    b.bord.0.noms.fermer();
    let j = b.ouvrir();
    for n in 0..256 {
        j.cacher(&format!("appareil-{n}")).unwrap();
    }
    assert!(j.cacher("Casque Zoé").is_err());
    b.bord.0.noms.ouvrir();
    j.info("essai", "sur POSTE-INVENTE");
    vider(&j);
    let lignes = b.lignes(JOURNAL);
    assert_eq!(
        lignes[0],
        "[ATTENTION] journal : trop de noms à cacher : un nom ne l'est pas"
    );
    assert!(lignes[1].starts_with("[INFO] essai : sur <nom#"), "{lignes:?}");
}

/// Un nom se fait attendre (un domaine injoignable) : rien ne s'écrit d'abord ; puis on s'en passe,
/// en le disant, et il est caché dès qu'il arrive.
#[test]
fn un_nom_lent_ne_retient_pas_le_journal() {
    let b = Banc::new();
    b.bord.0.lents.fermer();
    let j = b.ouvrir();
    b.bord.0.lents.attendre();
    j.info("essai", "un");
    assert_eq!(b.disque.noms(), [""; 0]);
    attendre("la suite", || {
        b.bord.avancer(1);
        b.lignes(JOURNAL).len() == 2
    });
    assert_eq!(
        b.lignes(JOURNAL),
        [
            "[ATTENTION] journal : un nom à cacher se fait attendre : il n'est pas encore caché",
            "[INFO] essai : un",
        ]
    );
    b.bord.0.lents.ouvrir();
    attendre("le nom caché", || {
        j.info("essai", "Hélène Durand");
        vider(&j);
        b.lignes(JOURNAL).last().unwrap().contains("<nom#")
    });
}

/// Le logiciel quitte avant que les noms soient connus : rien ne s'écrit, sinon combien de lignes
/// sont perdues.
#[test]
fn un_programme_tres_court_dit_ses_pertes() {
    for lents in [false, true] {
        let b = Banc::new();
        let porte = if lents { &b.bord.0.lents } else { &b.bord.0.noms };
        porte.fermer();
        let j = b.ouvrir();
        porte.attendre();
        j.info("essai", PRIVE);
        j.info("essai", "Hélène Durand");
        j.arreter();
        attendre_la_fin(&j);
        assert_eq!(b.lignes(JOURNAL), ["[ATTENTION] journal : 2 lignes perdues"]);
        porte.ouvrir();
    }
}

/// Demander les noms plante : on ne les attend pas sans fin, et rien ne s'écrit.
#[test]
fn des_noms_qui_plantent_ne_s_attendent_pas() {
    let b = Banc::new();
    b.bord.0.noms_plantent.store(true, Ordering::SeqCst);
    b.bord.0.noms.fermer();
    let j = b.ouvrir();
    j.info("essai", PRIVE);
    b.bord.0.noms.ouvrir();
    attendre_la_fin(&j);
    assert_eq!(b.lignes(JOURNAL), ["[ATTENTION] journal : 1 ligne perdue"]);
}

/// Ni pour un programme lancé en administrateur, ni pour un service : aucun fichier touché.
#[test]
fn pas_de_journal_avec_plus_de_droits() {
    for (compte, refus) in [(Compte::Eleve, Refus::Eleve), (Compte::Service, Refus::Service)] {
        let b = Banc::new();
        *b.bord.0.compte.lock().unwrap() = compte;
        let disque = Arc::new(Le(Arc::clone(&b.disque)));
        assert_eq!(Journal::monter(b.reglages(), disque).err(), Some(refus));
        assert_eq!(Journal::ouvrir(b.reglages()).err(), Some(refus));
        assert!(b.disque.sel.lock().unwrap().is_none());
    }
}
