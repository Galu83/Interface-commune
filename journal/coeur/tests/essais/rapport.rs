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
        lignes: Some(&lignes),
    };
    rapport.texte(&caches(), &sel())
}

/// Le journal n'a pas pu être relu : le rapport le dit, et ne prétend pas qu'il est vide.
#[test]
fn un_rapport_sans_journal_le_dit() {
    let rapport = Rapport {
        logiciel: "Invente",
        version: "1.2.3.4",
        windows: Windows::Dix,
        description: "",
        lignes: None,
    };
    let texte = rapport.texte(&caches(), &sel());
    assert!(
        texte.ends_with("journal :\n(le journal n'a pas pu être relu)\n"),
        "{texte}"
    );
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
            "1970-01-01 00:00:00,000 [INFO] essai.deux : sans heure",
            "2031-03-01 01:00:08,000 [ERREUR] essai.deux : une heure après",
            // L'heure du PC a reculé, puis la nuit est passée : rien ne le chiffre.
            "2031-02-28 23:00:00,000 [ATTENTION] essai.deux : reculé",
            "2031-02-28 23:00:07,000 [INFO] essai.deux : suite",
            "2031-03-05 12:30:00,000 [INFO] essai.deux : lendemain",
            "2031-03-05 13:30:00,000 [INFO] essai.deux : fin",
            "2031-03-05 14:30:01,000 [INFO] essai.deux : vraie fin",
        ],
    );
    assert_eq!(
        texte,
        "Invente 1.2.3.4\nWindows 11\n\nCe qui s'est passé :\nPlus rien ne s'affiche.\nDepuis hier.\n\n\
         Les dernières lignes du journal :\n\
         +00:00:00 [INFO] essai.un : démarre\n\
         +00:00:10 [ERREUR] essai.deux : raté\n\
         +00:00:10 [INFO] essai.deux : sans heure\n\
         +01:00:10 [ERREUR] essai.deux : une heure après\n\
         (plus tard)\n\
         +00:00:00 [ATTENTION] essai.deux : reculé\n\
         +00:00:07 [INFO] essai.deux : suite\n\
         (plus tard)\n\
         +00:00:00 [INFO] essai.deux : lendemain\n\
         +01:00:00 [INFO] essai.deux : fin\n\
         (plus tard)\n\
         +00:00:00 [INFO] essai.deux : vraie fin\n"
    );
}

/// Windows remet l'heure juste : un petit recul n'est pas un silence.
#[test]
fn un_petit_recul_de_l_heure_garde_le_compte() {
    let heures = [
        "10:00:00", "10:00:30", "09:59:35", "10:00:20", "10:00:40", "09:59:40",
    ];
    let lignes = heures.map(|h| format!("2031-03-01 {h},000 [INFO] essai : x"));
    let texte = rapport("", &lignes.each_ref().map(String::as_str));
    let comptes: Vec<&str> = texte
        .lines()
        .skip_while(|l| !l.starts_with('+'))
        .map(|l| l.get(..9).unwrap_or(l))
        .collect();
    assert_eq!(
        comptes,
        [
            "+00:00:00",
            "+00:00:30",
            "+00:00:30",
            "+00:00:30",
            "+00:00:40",
            "(plus tar",
            "+00:00:00"
        ]
    );
}

/// La fin de février, les années bissextiles et les siècles (2100 n'a pas de 29 février, 2000 et
/// 2400 en ont un) : le temps écoulé ne compte ni un jour de trop, ni un de moins.
#[test]
fn le_temps_passe_la_fin_de_fevrier() {
    for (avant, apres, ecoule) in [
        ("2031-02-28 23:59:30", "2031-03-01 00:00:10", "+00:00:40"),
        ("2032-02-29 23:59:30", "2032-03-01 00:00:10", "+00:00:40"),
        ("2100-02-28 23:59:30", "2100-03-01 00:00:10", "+00:00:40"),
        ("2000-02-29 23:59:50", "2000-03-01 00:00:05", "+00:00:15"),
        ("2400-02-29 23:59:50", "2400-03-01 00:00:05", "+00:00:15"),
    ] {
        let lignes = [avant, apres].map(|h| format!("{h},000 [INFO] essai : x"));
        let texte = rapport("", &lignes.each_ref().map(String::as_str));
        let comptes: Vec<&str> = texte
            .lines()
            .skip_while(|l| !l.starts_with('+'))
            .map(|l| l.get(..9).unwrap_or(l))
            .collect();
        assert_eq!(comptes, ["+00:00:00", ecoule], "{avant} → {apres}");
    }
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
        ("à:11:35, vu:11:35:20", "à:<heure>, vu:<heure>"),
        ("le 03/02/2031:11:35:20", "le <date>:<heure>"),
        (
            "20310203, 20310203-113520 20310203_1135 20310203T113520Z",
            "<date>, <date> <date> <date>",
        ),
        ("2031-02-03T11-35-20 et x…T11-35-20", "<date>T<date> et x…T<date>"),
        ("1T11-35-20", "1T<date>"),
        (
            "11h35min, 11h35mn 11h35m20s 11 h 35 min 20 s",
            "<heure>, <heure> <heure> <heure>",
        ),
        ("CET, CEST ou WET", "<heure>, <heure> ou <heure>"),
        (
            "Invente Standard Time, W. Invente Daylight Time",
            "<heure>, <heure>",
        ),
        ("fuseau invente standard time", "fuseau <heure>"),
        (
            "Heure d'été d'Invente centrale, heure normale d’Invente",
            "<heure>, <heure>",
        ),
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
        (
            "20319999, 12345678, 203102031, x20310203",
            "20319999, 12345678, 203102031, x20310203",
        ),
        (
            "src/a.rs:12:35, heure de début, cet essai",
            "src/a.rs:12:35, heure de début, cet essai",
        ),
        ("11 hommes, 3 hm", "11 hommes, 3 hm"),
    ] {
        assert_eq!(dit(avant), apres, "{avant}");
    }
}

/// Les bords de chaque forme : ce qui y entre tout juste, et ce qui n'y entre pas.
#[test]
fn les_dates_et_les_heures_a_leurs_bords() {
    for (avant, apres) in [
        ("de 00:00 à 24:00", "de <heure> à <heure>"),
        ("14h 30 et 14 h30", "<heure> et <heure>"),
        ("à 11:35: fin, 11:35 ABC vu", "à <heure>: fin, <heure> ABC vu"),
        ("11:35 ABCDEFT vu", "<heure> ABCDEFT vu"),
        ("UTC vu, xCET vu", "<heure> vu, xCET vu"),
        ("Europe vu, Asia/ vu", "Europe vu, Asia/ vu"),
        (
            "heure d'été suivie, heure d'été d'Invente,centrale",
            "<heure> suivie, <heure>,centrale",
        ),
        (
            "20310203-11352, 20310203-9935, 20310203-1199",
            "<date>-11352, <date>-9935, <date>-1199",
        ),
        ("xT11:35 1x11:35", "xT11:35 1x11:35"),
        ("11:5, 11:60 et 11:75", "11:5, 11:60 et 11:75"),
        ("11h35abc", "11h35abc"),
        ("Feb 3x, mars 11:35", "Feb 3x, mars <heure>"),
        (
            "xT11-35-20, 2031-02/03, 2031-123-04",
            "xT11-35-20, 2031-02/03, 2031-123-04",
        ),
    ] {
        assert_eq!(dit(avant), apres, "{avant}");
    }
}

/// Une heure au tout début de la description.
#[test]
fn une_heure_en_tete_est_masquee() {
    let texte = rapport("11:35 le casque", &[]);
    assert!(texte.contains("\n<heure> le casque\n"), "{texte}");
}

#[test]
fn les_heures_des_programmes_sont_masquees() {
    for (avant, apres) in [
        (
            "[10/Feb/2031:13:55:36 -0700] 10-Feb-2031",
            "[<date>:<heure>] <date>",
        ),
        (
            "app.log:11:35:20, fin...:11:35",
            "app.log:<heure>, fin...:<heure>",
        ),
        (
            "SYSTEMTIME { wYear: 2031, wMonth: 2, wDayOfWeek: 1, wDay: 3, wHour: 11, wMinute: 35, wSecond=20, wMilliseconds = 7 }",
            "SYSTEMTIME { wYear: <date>, wMonth: <date>, wDayOfWeek: <date>, wDay: <date>, wHour: <heure>, wMinute: <heure>, wSecond=<heure>, wMilliseconds = <heure> }",
        ),
        // Ce qui n'en est pas.
        (
            "main.cpp:12:35:20, a.h:11:35, MOD.RS:12:05",
            "main.cpp:12:35:20, a.h:11:35, MOD.RS:12:05",
        ),
        ("EST MET IST", "EST MET IST"),
        ("xwYear: 3, wYearX: 3, wYear", "xwYear: 3, wYearX: 3, wYear"),
        ("10/Dossier/2031, 10/mar-2031", "10/Dossier/2031, 10/mar-2031"),
    ] {
        assert_eq!(dit(avant), apres, "{avant}");
    }
}

/// Ce qui ne doit jamais sortir du PC : toutes ces données sont inventées.
const SECRETS: [(&str, &[&str]); 20] = [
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
    (
        "vu:23:47:11 le 20310203T234711Z, Invente Standard Time, 23h47min",
        &["23:47", "2347", "2031", "Invente S", "23h47"],
    ),
    (
        r"Docs\Privé\x.txt, H\u00e9l\u00e8ne Invent\u00e9e, HÃ©lÃ¨ne InventÃ©e",
        &["Docs", "Privé", r"l\u00e8", "lÃ¨ne"],
    ),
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
