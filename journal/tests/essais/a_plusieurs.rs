//! Deux processus sur le même journal : l'un le principal, l'autre en ajout seul.

use std::collections::BTreeSet;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;

use journal_commun::relire;
use journal_commun_coeur::tenue::declaration;

use super::*;

/// Chacun ajoute ses lignes pendant que le principal fait tourner le journal : chaque ligne est
/// entière, aucune n'est perdue, chaque fichier n'a qu'une première ligne.
#[test]
fn deux_processus_ne_se_perdent_aucune_ligne() {
    const N: u32 = 9000;
    let d = Dossier::new("a-plusieurs");
    let n = N.to_string();
    let mut un = d.programme(&["noter", "un", &n, "principal"]).spawn().unwrap();
    let mut deux = d.programme(&["noter", "deux", &n]).spawn().unwrap();
    assert!(un.wait().unwrap().success());
    assert!(deux.wait().unwrap().success());

    let mut vues = BTreeSet::new();
    let mut tournes = 0;
    for nom in FICHIERS {
        let lignes = d.lignes(nom);
        tournes += u32::from(!lignes.is_empty());
        for l in &lignes {
            let ligne = relire(l).unwrap_or_else(|| panic!("une ligne abîmée : {l}"));
            assert!(ligne.message.ends_with(&"z".repeat(60)), "{l}");
            assert!(vues.insert(ligne.message.to_string()), "en double : {l}");
        }
    }
    assert!(tournes > 1, "le journal n'a pas tourné");
    assert_eq!(vues.len(), 2 * N as usize);
}

/// Le principal fait tourner le journal pendant que l'autre vit : l'autre continue dans le neuf.
#[test]
fn l_autre_processus_suit_le_journal_qui_tourne() {
    let d = Dossier::new("suivre");
    let mut autre = d
        .programme(&["a-la-demande"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ordres = autre.stdin.take().unwrap();
    let mut reponses = BufReader::new(autre.stdout.take().unwrap()).lines();
    let mut demander = |quoi: &str| {
        writeln!(ordres, "{quoi}").unwrap();
        assert_eq!(reponses.next().unwrap().unwrap(), "fait");
    };
    demander("avant");
    assert!(d.journal()[0].ends_with("avant"));
    // De quoi tourner une fois.
    assert!(d.lancer(&["noter", "un", "10000", "principal"]));
    assert!(d.lignes("essai.log.1")[0].ends_with("avant"));
    demander("après");
    drop(demander);
    drop(ordres);
    assert!(autre.wait().unwrap().success());
    assert!(d.journal().last().unwrap().ends_with("après"));
}

/// Le principal déclare le journal ; un lancement d'appoint n'y touche pas.
#[test]
fn seul_le_principal_declare() {
    let d = Dossier::new("declare");
    let declaration = d.0.join(declaration::DOSSIER).join("essai.json");
    assert!(d.lancer(&["noter", "un", "1"]));
    assert!(!declaration.exists());
    assert!(d.lancer(&["noter", "un", "1", "principal"]));
    let texte = fs::read_to_string(&declaration).unwrap();
    assert!(texte.starts_with(r#"{"version":1,"journal":""#) && texte.ends_with(r#"essai.log"}"#));
    assert!(d.lancer(&["noter", "un", "1"]));
    assert!(declaration.exists());
    // Son sel est resté le même.
    let sel = fs::read_to_string(d.0.join("journal-sel")).unwrap();
    assert!(d.lancer(&["noter", "un", "1", "principal"]));
    assert!(sel == fs::read_to_string(d.0.join("journal-sel")).unwrap());
    assert_eq!(d.journal().len(), 4);
}
