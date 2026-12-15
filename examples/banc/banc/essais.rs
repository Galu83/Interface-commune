//! Une mesure absente se voit, et donne un écart : jamais un zéro, une liste vide ou « rien vu »
//! (A12h-1). Ces essais tournent avec `cargo test`, partout : ils ne lancent rien, n'ouvrent aucune
//! fenêtre et ne font aucun geste.

use std::path::PathBuf;
use std::time::Duration;

use windows::Win32::Foundation::HANDLE;

use super::compteurs::{Compteurs, finies, lire_ligne};
use super::fenetres::montrees;
use super::theme::suivre;
use super::verdict;
use crate::bord::{self, Fenetre, fait};

/// Une ligne entière, aux valeurs inventées.
const ENTIERE: &str =
    "+   10 s images=4 reveils=14 gardees=0 memoire_privee=1000 Ko user=20 gdi=30 poignees=200";
/// Un processus qui n'existe pas (Windows n'en donne jamais de ce numéro).
const PERSONNE: u32 = u32::MAX;

fn fenetre(h: isize, classe: &str, montree: bool) -> Fenetre {
    Fenetre {
        h,
        classe: classe.into(),
        titre: String::new(),
        rect: [0, 0, 100, 100],
        icone: false,
        montree,
    }
}

#[test]
fn une_mesure_absente_est_un_ecart() {
    let (ok, ligne) = verdict("C-000", &Err("compteurs non lus".into()));
    assert!(!ok);
    assert_eq!(ligne, "C-000 : ÉCART mesure absente : compteurs non lus");
    assert!(verdict("C-000", &Ok((true, "preuve".into()))).0);
    assert!(!verdict("C-000", &Ok((false, "preuve".into()))).0);
}

#[test]
fn un_compteur_absent_ou_illisible_n_est_pas_un_zero() {
    let l = lire_ligne(ENTIERE).expect("une ligne entière se lit");
    assert_eq!((l.images, l.reveils, l.gardees, l.memoire), (4, 14, 0, 1000));
    assert_eq!((l.user, l.gdi, l.poignees), (20, 30, 200));
    for cle in [
        "images",
        "reveils",
        "gardees",
        "memoire_privee",
        "user",
        "gdi",
        "poignees",
    ] {
        let absent = ENTIERE.replace(&format!("{cle}="), "autre=");
        let illisible = ENTIERE.replace(&format!("{cle}="), &format!("{cle}=x"));
        for ligne in [absent, illisible] {
            let raison = lire_ligne(&ligne).expect_err("la ligne n'est pas entière");
            assert!(raison.contains(&format!("« {cle} »")), "{raison}");
        }
    }
}

/// La bibliothèque écrit 0 quand Windows refuse ces mesures.
#[test]
fn un_zero_impossible_est_une_mesure_refusee() {
    for mot in ["memoire_privee=1000", "user=20", "gdi=30", "poignees=200"] {
        let cle = mot.split('=').next().expect("une clé");
        assert!(
            lire_ligne(&ENTIERE.replace(mot, &format!("{cle}=0"))).is_err(),
            "{cle}"
        );
    }
}

#[test]
fn une_ligne_en_train_de_s_ecrire_attend() {
    let texte = format!("{ENTIERE}\r\nnote : action alerte\n+   15 s images=4 rev");
    assert_eq!(
        finies(&texte).collect::<Vec<_>>(),
        [ENTIERE, "note : action alerte"]
    );
}

#[test]
fn un_fichier_de_compteurs_non_lu_le_dit() {
    let absent = Compteurs(PathBuf::from("ce-fichier-n-existe-pas.txt"));
    for raison in [
        absent.nouvelle_ligne().err(),
        absent.lignes().err(),
        absent.notes().err(),
        absent.notes_depuis(0, "ne répond plus").err(),
    ] {
        assert!(raison.expect("rien n'a été lu").starts_with("compteurs non lus"));
    }
    // Lu, mais aucune ligne neuve n'y vient.
    let muet = Compteurs(PathBuf::from("Cargo.toml"));
    let raison = muet.ligne_avant(Duration::ZERO).expect_err("aucune ligne");
    assert!(raison.starts_with("compteurs non lus"), "{raison}");
}

#[test]
fn le_processus_non_lu_le_dit() {
    assert!(bord::processeur(HANDLE::default()).is_err());
    assert!(bord::fils(PERSONNE).is_err());
    let miens = bord::fils(std::process::id()).expect("les fils de cet essai se lisent");
    assert!(!miens.is_empty());
}

/// Sans la fenêtre cachée de `demo`, « aucune fenêtre montrée » ne veut rien dire.
#[test]
fn des_fenetres_non_lues_ne_sont_pas_fermees() {
    assert!(montrees(Vec::new(), &[]).is_err());
    assert!(montrees(vec![fenetre(2, "autre", true)], &[]).is_err());
    let toutes = vec![
        fenetre(1, bord::CLASSE_CACHEE, true),
        fenetre(2, "autre", true),
        fenetre(3, "autre", false),
        fenetre(4, "autre", true),
    ];
    let vues = montrees(toutes, &[4]).expect("la fenêtre cachée est là");
    assert_eq!(vues.iter().map(|f| f.h).collect::<Vec<_>>(), [2]);
    let repos = montrees(vec![fenetre(1, bord::CLASSE_CACHEE, true)], &[]);
    assert_eq!(repos.expect("la fenêtre cachée est là"), []);
}

#[test]
fn des_points_non_lus_ne_sont_pas_rien_n_a_change() {
    assert!(bord::points([10, 10, 10, 20]).is_err());
    assert!(bord::zone_cliente(0).is_err());
    let refus = || Err("points de l'écran non lus".to_string());
    assert!(suivre(Duration::ZERO, refus, |_| true).is_err());
    let lus = || Ok(vec![[0u8; 3]]);
    assert_eq!(suivre(Duration::ZERO, lus, |_| false), Ok(None));
    assert!(suivre(Duration::ZERO, lus, |_| true).is_ok_and(|d| d.is_some()));
}

#[test]
fn un_geste_non_parti_le_dit() {
    assert_eq!(fait(true, "l'annonce"), Ok(()));
    assert_eq!(fait(false, "l'annonce"), Err("pas fait : l'annonce".into()));
}
