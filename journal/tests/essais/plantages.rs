//! De vrais plantages, dans un vrai programme.

use super::*;

const PLANTAGE: &str = "[ERREUR] journal : plantage, scenes.rs:";

/// Le plantage écrit par la scène, une ligne : les textes cités et les noms n'y sont pas.
fn un_plantage(ligne: &str) {
    assert!(ligne.starts_with(PLANTAGE), "{ligne}");
    assert!(ligne.contains(", index 3 de «…» refusé à <nom#"), "{ligne}");
}

/// Rien de privé dans aucun fichier du dossier.
fn rien_de_prive(d: &Dossier) {
    for nom in FICHIERS {
        let texte = d.lignes(nom).concat().to_lowercase();
        for mot in ["exemple", "invente", "dicté", "lettre"] {
            assert!(!texte.contains(mot), "« {mot} » est sorti : {texte}");
        }
    }
}

/// Un fil plante, le logiciel continue : le plantage est noté, et la suite aussi.
#[test]
fn un_fil_qui_plante_est_note() {
    let d = Dossier::new("fil");
    assert!(d.lancer(&["fil"]));
    let lignes = d.journal();
    // Les noms à cacher peuvent ne pas être prêts au tout début : son lieu seulement.
    let place = lignes.iter().position(|l| l.starts_with(PLANTAGE)).unwrap();
    assert!(lignes[place + 1..].iter().any(|l| l.ends_with("la suite")));
    // Même alors, la ligne d'avant n'est pas perdue.
    assert!(lignes.iter().any(|l| l.contains("%USERPROFILE%")), "{lignes:?}");
    assert!(!lignes.concat().contains("perdue"), "{lignes:?}");
    rien_de_prive(&d);
}

/// Un message composé pendant la marche peut contenir un texte de l'utilisateur : seul le lieu est
/// noté. Un message écrit d'avance dans le code est noté en entier.
#[test]
fn un_message_compose_n_est_pas_note() {
    let d = Dossier::new("compose");
    assert!(d.lancer(&["compose"]));
    let lignes = d.journal();
    let dits: Vec<_> = lignes
        .iter()
        .filter_map(|l| l.strip_prefix(PLANTAGE)?.split_once(", "))
        .map(|(_, dit)| dit)
        .collect();
    let attendus = ["message non noté", "message non noté", "un message fixe"];
    assert_eq!(dits, attendus, "{lignes:?}");
    for mot in ["tournesol", "phrase", "dicté"] {
        assert!(!lignes.concat().contains(mot), "« {mot} » est sorti : {lignes:?}");
    }
}

/// Un plantage rattrapé pendant que le journal s'ouvre : rien n'est perdu, l'ordre est gardé.
#[test]
fn un_plantage_rattrape_ne_perd_rien() {
    let d = Dossier::new("rattrape");
    assert!(d.lancer(&["rattrape"]));
    let lignes = d.journal();
    assert_eq!(
        lignes[0],
        "[ATTENTION] journal : 2 lignes attendent encore d'être écrites"
    );
    assert!(lignes[1].starts_with(PLANTAGE), "{lignes:?}");
    assert_eq!(lignes[2], "[INFO] essai : un");
    assert!(lignes[3].contains("%USERPROFILE%"), "{lignes:?}");
    assert_eq!(lignes[4..], ["[INFO] essai : la suite"]);
    rien_de_prive(&d);
}

/// Le fil principal plante : ce qui attendait est écrit avant le plantage.
#[test]
fn le_fil_principal_qui_plante_est_note() {
    let d = Dossier::new("principal");
    assert!(!d.lancer(&["principal"]));
    let lignes = d.journal();
    let place = |fin: &str| lignes.iter().position(|l| l.ends_with(fin)).unwrap();
    let plantage = lignes.iter().position(|l| l.starts_with(PLANTAGE)).unwrap();
    assert!(
        place("un") < place("deux") && place("deux") < plantage,
        "{lignes:?}"
    );
    un_plantage(&lignes[plantage]);
    rien_de_prive(&d);
}

/// Les noms à cacher n'arrivent jamais : son lieu seulement.
#[test]
fn sans_les_noms_a_cacher_le_lieu_seulement() {
    let d = Dossier::new("sans-noms");
    assert!(!d.lancer(&["sans-noms"]));
    let lignes = d.journal();
    assert_eq!(
        lignes[0],
        "[ATTENTION] journal : 2 lignes attendent encore d'être écrites"
    );
    // L'arrêt, lui, n'a pas toujours le temps de dire qu'elles sont perdues.
    let reste = lignes.get(2..).unwrap_or_default();
    assert!(
        reste.is_empty() || reste == ["[ATTENTION] journal : 2 lignes perdues"],
        "{lignes:?}"
    );
    let lieu = lignes[1].strip_prefix(PLANTAGE).unwrap();
    assert!(lieu.parse::<u32>().is_ok(), "{lieu}");
}

/// Deux fils plantent en même temps : les deux sont notés, personne ne se bloque.
#[test]
fn deux_fils_qui_plantent_sont_notes() {
    let d = Dossier::new("deux-fils");
    assert!(d.lancer(&["deux-fils"]));
    let plantages = d.journal().iter().filter(|l| l.starts_with(PLANTAGE)).count();
    assert_eq!(plantages, 2);
}

/// Les crochets posés avant et après le nôtre gardent leur rôle.
#[test]
fn les_autres_crochets_gardent_leur_role() {
    let d = Dossier::new("crochets");
    assert!(d.lancer(&["crochet-avant"]));
    assert!(d.0.join("crochet-avant").exists());
    assert!(d.0.join("crochet-apres").exists());
    assert!(d.journal().iter().any(|l| l.starts_with(PLANTAGE)));
}

/// Un plantage pendant qu'on prépare un message.
#[test]
fn un_plantage_pendant_une_mise_en_file_est_note() {
    let d = Dossier::new("affichage");
    assert!(d.lancer(&["affichage"]));
    assert!(d.journal().iter().any(|l| l.starts_with(PLANTAGE)));
}

/// Le logiciel quitte net juste après : le crochet a déjà tout écrit.
#[test]
fn le_plantage_est_ecrit_avant_que_le_logiciel_quitte() {
    let d = Dossier::new("net");
    assert!(d.lancer(&["net"]));
    assert!(d.journal().iter().any(|l| l.starts_with(PLANTAGE)));
}

/// Un fil du journal plante en demandant les noms à cacher : noté sans rien de privé, et le logiciel
/// vit.
#[test]
fn le_fil_journal_qui_plante_est_note() {
    let d = Dossier::new("journal-plante");
    assert!(d.lancer(&["journal-plante"]));
    let plantages = d.journal().iter().filter(|l| l.starts_with(PLANTAGE)).count();
    assert_eq!(plantages, 1);
    rien_de_prive(&d);
}

/// Des plantages sans cesse : dix notés, les autres comptés.
#[test]
fn des_plantages_en_rafale_se_comptent() {
    let d = Dossier::new("rafale");
    assert!(d.lancer(&["rafale"]));
    let lignes = d.journal();
    let plantages = lignes.iter().filter(|l| l.starts_with(PLANTAGE)).count();
    assert_eq!(plantages, 10);
    assert_eq!(
        lignes.last().unwrap(),
        "[ERREUR] journal : 37 autres plantages, non notés"
    );
}

/// Lancé en administrateur : aucun fichier, et le logiciel continue.
#[test]
fn pas_de_journal_en_administrateur() {
    let d = Dossier::new("eleve");
    assert!(d.lancer(&["eleve"]));
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 0);
}

/// Ce qui écrit le plantage plante à son tour : le logiciel ne s'arrête pas net.
#[test]
fn un_secours_qui_plante_n_arrete_pas_le_logiciel() {
    let d = Dossier::new("secours-plante");
    assert!(d.lancer(&["secours-plante"]));
    assert_eq!(d.journal(), ["[INFO] essai : la suite"]);
}
