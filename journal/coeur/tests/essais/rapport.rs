//! Le rapport de « Signaler un problème », fait d'un journal inventé plein de données inventées.

use journal_commun_coeur::rapport::{LARGEUR_MAX, LIGNES_MAX, Rapport, Windows};

use super::{caches, sel};

fn rapport(description: &str, lignes: &[&str]) -> String {
    let lignes: Vec<String> = lignes.iter().map(|l| (*l).to_string()).collect();
    let rapport = Rapport {
        logiciel: "Invente",
        version: "1.2.3.4",
        windows: Windows::Onze,
        description,
        lignes: &lignes,
    };
    rapport.texte(&caches(), &sel())
}

/// Une ligne du journal qui dit `message`, sans nettoyage : le rapport doit tout rattraper.
fn ligne(message: &str) -> String {
    format!("2031-02-03 04:05:06,007 [INFO] essai : {message}")
}

/// Ce que devient ce message dans un rapport.
fn dit(message: &str) -> String {
    let texte = rapport("", &[&ligne(message)]);
    texte
        .lines()
        .last()
        .unwrap()
        .strip_prefix("+00:00:00 [INFO] essai : ")
        .unwrap()
        .to_string()
}

#[test]
fn un_rapport_entier() {
    let texte = rapport(
        "  Plus rien ne s'affiche.\nDepuis hier.  ",
        &[
            "Journal de Invente, format 1",
            "2031-02-28 23:59:58,900 [INFO] essai.un : démarre",
            "une ligne d'une autre version, avec un nom privé",
            "2031-03-01 00:00:08,100 [ERREUR] essai.deux : raté",
            // L'heure du PC a reculé : jamais moins que la ligne d'avant.
            "2031-02-28 23:00:00,000 [ATTENTION] essai.deux : reculé",
            "2031-03-05 12:30:00,000 [INFO] essai.deux : fin",
        ],
    );
    assert_eq!(
        texte,
        "Invente 1.2.3.4\nWindows 11\n\nCe qui s'est passé :\nPlus rien ne s'affiche.\nDepuis hier.\n\n\
         Les dernières lignes du journal :\n\
         +00:00:00 [INFO] essai.un : démarre\n\
         +00:00:10 [ERREUR] essai.deux : raté\n\
         +00:00:10 [ATTENTION] essai.deux : reculé\n\
         +108:30:02 [INFO] essai.deux : fin\n"
    );
}

#[test]
fn un_rapport_vide() {
    let texte = rapport(" \n ", &["pas à nous"]);
    assert!(
        texte.contains("Ce qui s'est passé :\n(rien)\n") && texte.ends_with("journal :\n(aucune)\n"),
        "{texte}"
    );
    assert!(!texte.contains("pas à nous"));
}

#[test]
fn seulement_les_dernieres_lignes() {
    let lignes: Vec<String> = (0..LIGNES_MAX + 5)
        .map(|n| ligne(&format!("numéro {n} fin")))
        .collect();
    let vues: Vec<&str> = lignes.iter().map(String::as_str).collect();
    let texte = rapport("x", &vues);
    assert_eq!(texte.matches(" fin\n").count(), LIGNES_MAX);
    assert!(
        !texte.contains("numéro 4 fin") && texte.contains("numéro 5 fin") && texte.contains("numéro 204 fin")
    );
}

#[test]
fn une_ligne_trop_longue_est_coupee() {
    let texte = rapport("x", &[&ligne(&"é ".repeat(LARGEUR_MAX))]);
    let longue = texte.lines().last().unwrap();
    assert!(longue.chars().count() == LARGEUR_MAX && longue.ends_with('…'));
}

#[test]
fn les_dates_et_les_heures_sont_masquees() {
    for (avant, apres) in [
        ("à 11:35, puis 11:35:20,123.", "à <heure>, puis <heure>."),
        (
            "vers 14h30, 14 h 30, 9 h et 23H",
            "vers <heure>, <heure>, <heure> et <heure>",
        ),
        (
            "11:35 +07:30 ou 11:35Z ou 11:35 XST",
            "<heure> ou <heure> ou <heure>",
        ),
        ("le 2031-02-03T04:05:06.007Z", "le <date>T<heure>"),
        (
            "le 2031/2/3, le 03/02/2031, le 3.2.2031 et le 03-02-31",
            "le <date>, le <date>, le <date> et le <date>",
        ),
        (
            "lundi 3 février 2031, 1er mai, Feb 3, mars 2031",
            "<date> <date>, <date>, <date>, <date>",
        ),
        (
            "UTC+7, GMT, utc -03:00, Asia/Ville_Inventee",
            "<heure>, <heure>, <heure>, <heure>",
        ),
        ("depuis 1900000000", "depuis <heure>"),
        // Ce qui n'en est pas.
        ("fichier.rs:12:05 : raté", "fichier.rs:12:05 : raté"),
        (
            "1B1C:0A51, 80 %, 12,5 %, 3 fois",
            "1B1C:0A51, 80 %, 12,5 %, 3 fois",
        ),
        (
            "version 1.2.3, port 10:8080, 25:10",
            "version 1.2.3, port 10:8080, 25:10",
        ),
        (
            "marche, maintenant, mai, Europe",
            "marche, maintenant, mai, Europe",
        ),
        ("2 hommes, 3 haut", "2 hommes, 3 haut"),
        ("erreur 0x8000FFFF", "erreur 0x8000FFFF"),
    ] {
        assert_eq!(dit(avant), apres, "{avant}");
    }
}

/// Ce qui ne doit jamais sortir du PC : toutes ces données sont inventées.
const SECRETS: [(&str, &[&str]); 18] = [
    (
        r"ouvert C:\Users\exemple\Documents\Impôts privés\2030.txt",
        &["exemple", "Documents", "Impôts", "2030"],
    ),
    (r#""C:\\Users\\exemple\\a" "/home/exemple/b""#, &["exemple"]),
    (
        r"lu \\nas-inventé\famille\photos",
        &["nas-inventé", "famille", "photos"],
    ),
    (r"E:\Sauvegarde\Contrat privé.pdf", &["Sauvegarde", "Contrat"]),
    ("session de Exemple sur POSTE-INVENTE", &["exemple", "poste"]),
    (
        "Hélène Inventée a dit non ; casque de zoé",
        &["hélène", "inventée", "zoé"],
    ),
    ("écrit à helene.inventee@example.com", &["helene", "example"]),
    (
        "voir https://example.com/compte/exemple?cle=abc",
        &["example", "compte/", "abc"],
    ),
    (
        "de 192.0.2.17:8080 vers 2001:db8::17",
        &["192", "8080", "db8", "::17"],
    ),
    (
        "bt 02:00:00:aa:bb:17, 02-00-00-AA-BB-18, 020000aabb19",
        &["aa:bb", "AA-BB", "aabb19"],
    ),
    ("serial: INV123456 ; S/N INV654321", &["INV1", "INV6"]),
    (
        "compte S-1-5-21-1111111111-2222222222-3333333333-1001",
        &["S-1-5", "1111", "1001"],
    ),
    (
        r"\\?\hid#vid_1b1c&pid_0a51#8&2e8f1a3&0#{4d1e}",
        &["hid#", "2e8f1a3", "4d1e"],
    ),
    (r"BTHENUM\DEV_020000AABB20\8&1", &["020000", "DEV_"]),
    (
        "hier à 23:47:11, le 03/02/2031, lundi",
        &["23:47", "2031", "lundi"],
    ),
    (
        "depuis 3 février 2031 à 8h15, Asia/Ville_Inventee",
        &["février", "8h15", "Asia", "Ville"],
    ),
    ("11:35 UTC+7 ou 11:35:20+07:30", &["UTC", "11:35", "+07"]),
    ("ex\u{200B}emple et e\u{300}xemple", &["emple"]),
];

/// Aucune de ces données ne sort, ni d'une ligne du journal, ni de la description.
#[test]
fn rien_de_prive_ne_sort() {
    let lignes: Vec<String> = SECRETS.iter().map(|(l, _)| ligne(l)).collect();
    let vues: Vec<&str> = lignes.iter().map(String::as_str).collect();
    let description: Vec<&str> = SECRETS.iter().map(|(l, _)| *l).collect();
    // L'auteur d'une ligne abîmée, aussi.
    let auteur = "2031-02-03 04:05:06,007 [INFO] exemple : x";
    for texte in [rapport("", &vues), rapport(&description.join("\n"), &[auteur])] {
        let bas = texte.to_lowercase();
        for (_, secrets) in SECRETS {
            for s in secrets {
                assert!(!bas.contains(&s.to_lowercase()), "« {s} » sort :\n{texte}");
            }
        }
        // L'heure des lignes non plus.
        assert!(!texte.contains("04:05:06") && !texte.contains("2031"));
    }
}
