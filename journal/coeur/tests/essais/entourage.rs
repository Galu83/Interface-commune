//! Ce qui entoure un mot annonceur et sépare sa valeur de lui : une paire de signes, la case d'un tableau,
//! des guillemets qui prennent aussi son signe, des guillemets vides.

use super::{propre, rien_ne_reste, verifier};

/// Des étoiles ou des accolades autour du mot, avec ou sans signe derrière elles, ou autour des deux.
#[test]
fn un_mot_entre_deux_signes_annonce_sa_valeur() {
    verifier(&[
        ("**Serial**: 4C53zorglub", "**Serial**: #*"),
        ("**Serial Number**: 4C53zorglub", "**Serial Number**: #*"),
        ("**Serial** 4C53zorglub", "**Serial** #*"),
        ("**serial** zorglub vu", "**serial** #*"),
        ("*serial*: 4C53zorglub", "*serial*: #*"),
        ("vu serial* 4C53zorglub", "vu serial* #*"),
        ("numéro* 4C530001234", "numéro* #*"),
        // Un signe qui n'a pas d'annonce derrière lui ne ferme pas le mot : il part avec la valeur.
        ("Serial *zorglub", "Serial #*"),
        ("SN.*zorglub", "SN.#*"),
        ("serial }zorglub", "serial #*"),
        ("**[Serial]**: 4C53zorglub", "**[Serial]**: #*"),
        ("**--token**: zorglub", "**--token**: #*"),
        ("**--token:** zorglub", "**--token:#*"),
        ("**--token** zorglub", "**--token** #*"),
        ("{serial} 4C53zorglub", "{serial} #*"),
        ("{serial}: 4C53zorglub", "{serial}: #*"),
        ("{numéro}: 4C53zorglub", "{numéro}: #*"),
        ("${SN}=4C53zorglub", "${SN}=#*"),
        ("{--token} zorglub", "{--token} #*"),
        ("[serial]}: 4C53zorglub", "[serial]}: #*"),
        ("{[serial]}: 4C53zorglub", "{[serial]}: #*"),
    ]);
}

/// Un tableau : la case qui suit celle du mot, même si ce n'est pas sa valeur. Les cases d'après restent,
/// si un blanc les sépare d'elle ; collées, elles partent avec elle.
#[test]
fn la_case_qui_suit_le_mot_se_cache() {
    verifier(&[
        ("| Serial | 4C53zorglub |", "| Serial | #* |"),
        ("|serial|4C53zorglub|", "|serial|#*|"),
        (
            "| Numéro de série | 4C53zorglub | port 3 |",
            "| Numéro de série | #* | port 3 |",
        ),
        ("| **Serial** | 4C53zorglub |", "| **Serial** | #* |"),
        ("| **Serial** | `4C53zorglub` |", "| **Serial** | `#* |"),
        ("| Serial: | zorglub |", "| Serial: | #* |"),
        ("| clé | 4C53zorglub |", "| clé | #* |"),
        (
            "| Serial | Zorglub |\n| 12 | usb |",
            "| Serial | #* |\n| 12 | usb |",
        ),
        ("app --token | grep zorglub", "app --token | #*"),
        ("| `--token` | zorglub |", "| `--token` | #* |"),
        // Sans bordure devant, ou derrière un signe.
        ("Serial | 4C53zorglub", "Serial | #*"),
        ("S.N.|zorglub", "S.N.|#*"),
        ("clé|4C530001234", "clé|#*"),
        ("S/N: | 4C53zorglub", "S/N: | #*"),
        ("--token | zorglub", "--token | #*"),
        (r#""serial",|4C53zorglub"#, r#""serial",|#*"#),
        // Des cases collées.
        ("INFO|serial|port ouvert|COM3", "INFO|serial|#*"),
        // Un mot ordinaire avec son signe, ou son tiret, ne se pèse pas.
        ("| Clé : | absente |", "| Clé : | #* |"),
        ("| --key | usb |", "| --key | #* |"),
        // Un autre mot annonceur dans la case garde son nom.
        ("| Serial | Clé: x |", "| Serial | Clé: #* |"),
    ]);
}

/// Le nom d'une liste porte son signe dans ses propres guillemets : la virgule n'est pas sa valeur.
#[test]
fn une_liste_dont_le_nom_porte_son_signe_cache_sa_valeur() {
    verifier(&[
        (r#"["SN:", "4C53zorglub"]"#, r##"["SN:", "#*"]"##),
        (r#"["--token=", "zorglub"]"#, r##"["--token=", "#*"]"##),
        (
            r#"["Numéro de série :", "4C53zorglub"]"#,
            r##"["Numéro de série :", "#*"]"##,
        ),
        (
            r#"("SN:", "4C53zorglub"), "disque plein""#,
            r##"("SN:", "#*"), "disque plein""##,
        ),
        (
            r#"["SN: ", "4C53zorglub"], "disque plein""#,
            r##"["SN: ", "#*"], "disque plein""##,
        ),
        (r#"["SN:", 4C53zorglub]"#, r##"["SN:", #*"##),
        // La virgule n'est pas une valeur : la case qui la suit se cache.
        (r#"["SN:",|zorglub"#, r#"["SN:",|#*"#),
        (r#""SN:",|4C530001234|"#, r#""SN:",|#*|"#),
        (r#""clé:", | 4C530001234"#, r#""clé:", | #*"#),
        // Un groupe part jusqu'au bout du champ.
        (r#"["serial=", ("4C53", "zorglub")]"#, r##"["serial=", ("#*"##),
    ]);
}

/// Des guillemets typographiques vides n'arrêtent pas la valeur, comme les guillemets droits.
#[test]
fn des_guillemets_vides_n_arretent_pas_la_valeur() {
    verifier(&[
        ("SN: «» 4C53zorglub", "SN: «» #*"),
        ("SN “” 4C53zorglub", "SN “” #*"),
        (r#""SN", «» 4C53zorglub"#, r#""SN", «» #*"#),
        (r#""SN", “” 4C53zorglub"#, r#""SN", “” #*"#),
        ("--token=“” zorglub", "--token=“” #*"),
        (r#""--token", «» zorglub"#, r#""--token", «» #*"#),
    ]);
}

/// Un signe qui fait partie de la valeur, et non du mot, part avec elle.
#[test]
fn un_signe_de_la_valeur_part_avec_elle() {
    for forme in [
        "S/N ** .;4C53zorglub",
        "S/N ** \"4C53\" zorglub",
        "SN **;4C53zorglub",
        "S/N: -|4C53zorglub",
        "S/N: -|serial 4C53zorglub",
        "S/N: -|usb zorglub",
        // La case qui suit est vide.
        "key. zorglub›série{ |",
    ] {
        rien_ne_reste(forme, &["zorglub"]);
    }
    verifier(&[("S/N: -|4C53zorglub", "S/N: #*"), ("S/N:|4C53zorglub", "S/N:|#*")]);
}

/// Ce que ces formes ne cachent pas : un mot ordinaire dont la suite ne ressemble pas à un numéro, une
/// balise, un chemin, la ligne d'après.
#[test]
fn ce_qui_n_annonce_rien_se_lit() {
    for (forme, lisible) in [
        ("| clé | usb branchée |", "usb branchée"),
        ("| clé | usb | 4C530001234 |", "usb"),
        ("{clé} usb absente", "usb absente"),
        ("**clé** usb absente", "usb absente"),
        ("<SERIENNUMMER>T</SERIENNUMMER> | suite intacte", "suite intacte"),
        ("lu /dev/serial/|zorglub : disque plein", "disque plein"),
        ("| Serial |\n| disque plein |", "disque plein"),
    ] {
        let lu = propre(forme);
        assert!(lu.contains(lisible), "{forme:?} : {lu:?}");
        assert_eq!(propre(&lu), lu, "nettoyé deux fois : {forme:?}");
    }
}

/// Les limites que `docs/SECURITE.md` annonce : chacune laisse bien lire le numéro. Une forme cachée un
/// jour se retire des deux.
#[test]
fn ce_qui_se_lit_encore_dans_un_tableau_ou_une_liste() {
    for forme in [
        // `token` seul n'est pas un mot annonceur (`SECRETS`).
        "| token | zorglub |",
        // Le mot en titre de colonne : sa valeur est à une autre ligne.
        "| Nom | Serial |\n| usb | 4C53zorglub |",
        "| Serial | Nom |\n|---|---|\n| 4C53zorglub | usb |",
        "«SN», \"4C53zorglub\"",
        "“SN”, “4C53zorglub”",
        r#"["SN:", "4C53", "zorglub"]"#,
        // Un `;` finit le champ, même derrière la virgule de la liste.
        r#"["SN:",;zorglub"#,
        "| Serial | 4C53 | zorglub |",
        "| Serial | | 4C53zorglub |",
        "| Serial / Nom | 4C53zorglub |",
    ] {
        let lu = propre(forme);
        assert!(lu.contains("zorglub"), "{forme:?} se cache : {lu:?}");
    }
}
