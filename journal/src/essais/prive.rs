//! Aucune ligne pas nettoyée n'atteint le disque, par aucun chemin.

use std::sync::Arc;
use std::thread::spawn;

use super::outils::*;
use crate::plantage::{Accident, secourir};
use crate::{Heure, Journal, Niveau};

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
        rien_de_prive(&j.dernieres().concat());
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
