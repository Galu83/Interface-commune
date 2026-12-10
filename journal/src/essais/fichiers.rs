//! Ce que deviennent les fichiers : tourner, mettre de côté, effacer, déclarer.

use std::time::Duration;

use journal_commun_coeur::tenue::{ANCIEN_GARDE, TAILLE_LIMITE, TAILLE_MAX};

use super::outils::*;
use crate::Journal;

/// Une ligne d'une ancienne version, jamais nettoyée.
const D_AVANT: &str = "03/02/2001 une ligne d'avant, de exemple\n";

/// Un journal à nous, qui n'a plus la place d'une ligne.
fn plein() -> String {
    let ligne = format!("2001-02-03 04:05:06,007 [INFO] essai : {}\n", "x".repeat(959));
    let mut texte = EN_TETE.to_string();
    while texte.len() + ligne.len() <= TAILLE_MAX as usize {
        texte.push_str(&ligne);
    }
    texte
}

/// Note des lignes de 1 000 octets environ, sans jamais remplir la file.
fn remplir(j: &Journal, lignes: u64) {
    for n in 0..lignes {
        j.info("essai", format!("{n} {}", "y".repeat(950)));
        if n % 100 == 99 {
            vider(j);
        }
    }
    vider(j);
}

#[test]
fn le_journal_plein_devient_l_ancienne_copie() {
    let b = Banc::new();
    b.disque.poser(JOURNAL, &plein());
    b.disque.poser(COPIES[0], "la copie d'avant");
    *b.disque.adopte.lock().unwrap() = true;
    let j = b.principal();
    remplir(&j, 3);
    let copie = b.disque.texte(COPIES[0]).unwrap();
    assert!(copie.starts_with(&plein()));
    assert_eq!(b.disque.texte(COPIES[1]).as_deref(), Some("la copie d'avant"));
    let neuf = b.lignes(JOURNAL).len();
    assert!((1..=3).contains(&neuf));
    assert_eq!(
        copie.lines().count() + neuf,
        plein().lines().count() + 3,
        "rien de perdu"
    );
}

/// Tourner est refusé : on continue dedans jusqu'à 2 Mio, puis on compte ; et dès que c'est
/// possible, on tourne. Chaque ligne est écrite, ou comptée.
#[test]
fn un_journal_qui_ne_peut_pas_tourner_continue_puis_compte() {
    let b = Banc::new();
    b.disque.poser(JOURNAL, &plein());
    let j = b.principal();
    vider(&j);
    b.disque.refuser(Action::Renommer);
    remplir(&j, 1500);
    let taille = b.disque.texte(JOURNAL).unwrap().len() as u64;
    assert!(
        taille <= TAILLE_LIMITE && taille > TAILLE_LIMITE - 1100,
        "{taille}"
    );
    assert!(b.disque.texte(COPIES[0]).is_none());
    b.disque.accepter(Action::Renommer);
    j.info("essai", "enfin");
    vider(&j);
    assert_eq!(b.lignes(JOURNAL)[0], "[INFO] essai : enfin");
    let (mut ecrites, mut perdues) = (0, 0);
    for ligne in [b.lignes(COPIES[0]), b.lignes(JOURNAL)].concat() {
        match ligne.strip_prefix("[ATTENTION] journal : ") {
            Some(dit) => perdues += dit.split(' ').next().unwrap().parse::<usize>().unwrap(),
            None => ecrites += 1,
        }
    }
    assert!(perdues > 0);
    assert_eq!(ecrites + perdues, plein().lines().count() - 1 + 1500 + 1);
}

/// Un lancement qui n'est pas le principal ajoute ses lignes, et rien d'autre.
#[test]
fn l_ajout_seul_ne_tourne_ni_ne_met_de_cote_ni_ne_declare() {
    let b = Banc::new();
    b.disque.poser(JOURNAL, &plein());
    b.disque.poser(COPIES[0], D_AVANT);
    b.disque.poser_vieux(ANCIEN, D_AVANT, ANCIEN_GARDE);
    b.disque.poser(DETAILLE, EN_TETE);
    let j = b.ouvrir();
    remplir(&j, 5);
    assert!(b.disque.texte(JOURNAL).unwrap().len() as u64 > TAILLE_MAX);
    for nom in [COPIES[0], ANCIEN, DETAILLE] {
        assert!(b.disque.texte(nom).is_some(), "{nom}");
    }
    assert_eq!(b.declare(), None);

    let c = Banc::new();
    c.disque.poser(JOURNAL, D_AVANT);
    let j = c.ouvrir();
    j.info("essai", "à la suite");
    vider(&j);
    let texte = c.disque.texte(JOURNAL).unwrap();
    assert!(texte.starts_with(D_AVANT) && texte.ends_with("à la suite\n"));

    // Les lignes d'un fichier qui n'est pas à nous ne sont pas relues, même si elles ressemblent
    // aux nôtres : elles n'ont pas été nettoyées.
    let d = Banc::new();
    let autre = EN_TETE.replace("Essai", "Autre");
    let ligne = "2001-02-03 04:05:06,007 [INFO] autre : pas nettoyé";
    d.disque.poser(JOURNAL, &format!("{autre}{ligne}\n"));
    let j = d.ouvrir();
    j.info("essai", "à la suite");
    vider(&j);
    let rapport = j.rapport("");
    assert!(
        rapport.ends_with("(le journal n'a pas pu être relu)\n"),
        "{rapport}"
    );
}

/// Le principal met de côté un journal où il y a une seule ligne inconnue, et efface ses copies.
#[test]
fn une_ligne_inconnue_met_le_journal_de_cote() {
    let b = Banc::new();
    let melange = format!("{}{D_AVANT}", plein());
    b.disque.poser(JOURNAL, &melange);
    b.disque.poser(COPIES[0], D_AVANT);
    // Un ancien plus vieux que 30 jours est remplacé ; le nouveau repart pour 30 jours.
    b.disque.poser_vieux(ANCIEN, "très vieux", ANCIEN_GARDE * 2);
    let j = b.principal();
    j.info("essai", "neuf");
    vider(&j);
    assert!(b.disque.texte(ANCIEN) == Some(melange));
    assert_eq!(b.disque.texte(COPIES[0]), None);
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : neuf"]);
    assert!(b.declare().is_some());
    let j = b.principal();
    vider(&j);
    assert!(b.disque.texte(ANCIEN).is_some(), "gardé 30 jours");
}

/// Mettre de côté est refusé : le journal n'est pas déclaré.
#[test]
fn un_journal_qui_n_est_pas_a_nous_n_est_jamais_declare() {
    let b = Banc::new();
    b.disque.poser(JOURNAL, D_AVANT);
    b.disque.refuser(Action::Renommer);
    let j = b.principal();
    j.info("essai", "à la suite");
    vider(&j);
    assert_eq!(b.declare(), None);
}

/// La première fois qu'un lancement principal passe, les copies d'avant s'effacent, même si un
/// programme d'appoint est venu avant lui ; ensuite, non. L'ancien s'efface à 30 jours.
#[test]
fn les_fichiers_d_avant_s_effacent_a_leur_heure() {
    let b = Banc::new();
    b.disque.poser(COPIES[1], D_AVANT);
    let appoint = b.ouvrir();
    appoint.info("essai", "d'appoint");
    vider(&appoint);
    assert!(b.disque.sel.lock().unwrap().is_some());
    assert!(b.disque.texte(COPIES[1]).is_some());
    b.disque
        .poser_vieux(ANCIEN, D_AVANT, ANCIEN_GARDE - Duration::from_secs(60));
    let j = b.principal();
    vider(&j);
    assert_eq!(b.disque.texte(COPIES[1]), None);
    assert!(b.disque.texte(ANCIEN).is_some());

    b.disque.poser(COPIES[1], EN_TETE);
    b.disque.poser_vieux(ANCIEN, D_AVANT, ANCIEN_GARDE);
    let j = b.principal();
    vider(&j);
    assert!(b.disque.texte(COPIES[1]).is_some());
    assert_eq!(b.disque.texte(ANCIEN), None);
}

/// La déclaration suit le mode détaillé ; un refus est réessayé.
#[test]
fn la_declaration_suit_le_mode_detaille() {
    let b = Banc::new();
    let j = b.principal();
    vider(&j);
    assert_eq!(
        b.declare().as_deref(),
        Some(r#"{"version":1,"journal":"C:\\Exemple\\essai.log"}"#)
    );
    b.disque.refuser(Action::Declarer);
    j.allumer_detaille(ALLUME);
    vider(&j);
    assert!(b.declare().is_some());
    b.disque.accepter(Action::Declarer);
    b.bord.avancer(2);
    j.info("essai", "réveil");
    vider(&j);
    assert_eq!(b.declare(), None);
    j.eteindre_detaille();
    vider(&j);
    assert!(b.declare().is_some());
}

/// Une copie d'essai ne se déclare pas.
#[test]
fn une_copie_d_essai_ne_se_declare_pas() {
    let b = Banc::new();
    let j = b.ouvrir_avec(b.reglages().declarer("essai", false));
    j.devenir_principal();
    vider(&j);
    assert_eq!(b.declare(), None);
}

/// « Effacer » emporte tout, ce qui attendait compris ; un bilan ne redit pas un message d'avant.
#[test]
fn effacer_emporte_tout() {
    let b = Banc::new();
    let j = b.principal();
    j.allumer_detaille(ALLUME);
    j.detaille("essai", "ancien secret");
    for _ in 0..3 {
        j.erreur("essai", "ancien secret");
    }
    vider(&j);
    for nom in [COPIES[0], COPIES[1], ANCIEN] {
        b.disque.poser(nom, "ancien secret");
    }
    b.disque.porte.fermer();
    j.info("essai", "ancien secret, celui qui bloque");
    b.disque.porte.attendre();
    j.info("essai", "ancien secret, qui attend");
    assert!(j.effacer());
    // L'ordre d'effacer, et rien d'autre : ce qui attendait n'ira pas jusqu'au disque.
    assert_eq!(j.partage().file.lock().unwrap().attente.len(), 1);
    j.info("essai", "neuf");
    b.disque.porte.ouvrir();
    vider(&j);
    assert_eq!(b.disque.noms(), [JOURNAL]);
    assert_eq!(b.lignes(JOURNAL), ["[INFO] essai : neuf"]);
    assert_eq!(b.relues().len(), 1);
    b.bord.avancer(30);
    j.arreter();
    attendre_la_fin(&j);
    assert!(!b.disque.tout().contains("ancien secret"));
}

/// Un fichier refuse de s'effacer : le journal le dit.
#[test]
fn un_effacement_refuse_se_dit() {
    let b = Banc::new();
    let j = b.principal();
    vider(&j);
    b.disque.refuser(Action::Effacer);
    assert!(j.effacer());
    vider(&j);
    assert_eq!(
        b.lignes(JOURNAL),
        ["[ATTENTION] journal : tout n'a pas pu être effacé"]
    );
}

/// Après un plantage, « Signaler » montre les lignes d'avant ; jamais celles du détaillé.
#[test]
fn les_dernieres_lignes_d_avant_sont_relues() {
    let b = Banc::new();
    let mut texte = EN_TETE.to_string();
    for n in 0..250 {
        texte.push_str(&format!("2001-02-03 04:05:06,007 [INFO] essai : ligne {n}\n"));
    }
    b.disque.poser(JOURNAL, &texte);
    let j = b.ouvrir_avec(b.reglages().detaille(Some(ALLUME)));
    j.detaille("essai", "très détaillé");
    j.info("essai", "la dernière");
    vider(&j);
    let lignes = b.relues();
    assert_eq!(lignes.len(), 200);
    assert!(lignes[0].ends_with("ligne 51"));
    assert!(lignes[199].ends_with("la dernière"));
    let rapport = j.rapport("plus de son chez POSTE-INVENTE");
    assert!(rapport.starts_with("Essai 1.2.3\nWindows 11\n"));
    assert!(rapport.contains("+00:00:00 [INFO] essai : la dernière"));
    assert!(!rapport.contains("détaillé") && !rapport.contains("POSTE-INVENTE"));
}

/// Le sel abîmé est refait ; un bon sel est gardé.
#[test]
fn le_sel_abime_est_refait() {
    for (avant, garde) in [
        (None, false),
        (Some("n'importe quoi".to_string()), false),
        (Some(crate::sel::ecrire([7; 16])), true),
    ] {
        let b = Banc::new();
        *b.disque.sel.lock().unwrap() = avant.clone();
        let j = b.ouvrir();
        j.info("essai", "un");
        vider(&j);
        let apres = b.disque.sel.lock().unwrap().clone();
        assert!(crate::sel::lire(apres.as_deref().unwrap()).is_some());
        assert_eq!(apres == avant, garde);
    }
}
