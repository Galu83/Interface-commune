//! Les numéros de série, de compte et les longues suites hexadécimales.
//!
//! Un mot annonceur (« série », « serial », « SN », « S/N » ; « clé », « key », « numéro »,
//! « number » suivis d'un signe, ou d'un blanc et d'un morceau qui ressemble à un numéro) cache
//! tout le champ qui le suit : jusqu'à la fin de la ligne, `;`,
//! `|`, ce qui ferme la valeur si elle s'est ouverte (`"…"`, `(…)`), ou le mot annonceur suivant.

use journal_commun_coeur::{Sel, nettoyer};

use super::{caches, propre, rien_ne_reste, sans_codes, verifier};

#[test]
fn un_numero_de_serie_devient_son_empreinte() {
    verifier(&[
        ("souris serial: XYZ123456789, ok", "souris serial: #*"),
        ("serial_number=XYZ12", "serial_number=#*"),
        ("serialNumber=\"XYZ 12 A\" fin", "serialNumber=\"#*\" fin"),
        (r#"{"serial":"XYZ12","x":1}"#, r##"{"serial":"#*","x":1}"##),
        (r#"{\"serial\":\"XYZ12\"}"#, r##"{\"serial\":\"#*"}"##),
        ("numéro de série : XYZ12", "numéro de série : #*"),
        ("NUMÉRO DE SÉRIE: xyz12.", "NUMÉRO DE SÉRIE: #*"),
        ("S/N XYZ12", "S/N #*"),
        ("s/n: abcdef", "s/n: #*"),
        ("SN=XYZ12;", "SN=#*;"),
        ("série XYZ12 AB34 vue", "série #*"),
        ("série n° XYZ12", "série n° #*"),
        ("série number : abc", "série number : #*"),
        // Ce qu'écrit Rust autour d'une valeur ; d'autres façons de l'annoncer.
        (r#"serial: Some("XYZ12"), vu"#, r##"serial: Some("#*"), vu"##),
        ("serial=Ok(XYZ12) vu", "serial=Ok(#*) vu"),
        (r#"serial: ["XYZ12"] vu"#, r##"serial: ["#*"] vu"##),
        (r#"serial: Some(Some("XYZ12"))"#, r##"serial: Some(Some("#*"))"##),
        (r#"serial Some("XYZ12")"#, r##"serial Some("#*")"##),
        ("serial \"XYZ12\" vu", "serial \"#*\" vu"),
        ("série « XYZ12 » vue", "série « #* » vue"),
        ("serial -> XYZ12", "serial -> #*"),
        ("serial → XYZ12, vu", "serial → #*"),
        ("serial #XYZ12", "serial #*"),
        ("S/N#XYZ12", "S/N#*"),
        ("serial #1a2b3c", "serial #*"),
        // Une empreinte déjà là reste ; une empreinte imitée, non.
        ("série : #1a2b3c", "série : #*"),
        ("série : #SECRET123", "série : #*"),
    ]);
    rien_ne_reste("série : #1a2b3c-secret ; serial=#1a2b3c'secret", &["-secret"]);
    rien_ne_reste("série : #SECRET123 ; serial=#1a2b3csecret", &["secret"]);
}

/// Tout le champ part, quoi qu'il contienne : on ne cherche plus où finit le numéro.
#[test]
fn tout_le_champ_annonce_part() {
    verifier(&[
        // Des lettres d'abord, puis des chiffres en morceaux, sans signe.
        ("S/N ABCD 1234 5678", "S/N #*"),
        ("S/N ABCD 1234 5678 vu hier", "S/N #*"),
        // Des blancs de toutes sortes, des tirets, des barres : un seul champ.
        ("série : AB12  3456", "série : #*"),
        ("série : AB12\t3456", "série : #*"),
        ("série : AB12\u{a0}3456", "série : #*"),
        ("série : AB12 - 3456", "série : #*"),
        ("série : AB12, 34 vu", "série : #*"),
        ("série : AB12 / 3456 _ 78 vu", "série : #*"),
        (
            "série : AB12\u{2007}\u{202f}\u{3000}34 56\u{2009}–\u{2009}78 vu",
            "série : #*",
        ),
        // Un blanc autre que l'espace autour du signe qui annonce la valeur.
        ("série :\u{a0}AB12345678 vu", "série :\u{a0}#*"),
        ("série\u{a0}:\u{a0}ABCDEFGH vu", "série\u{a0}:\u{a0}#*"),
        ("série\t= AB12\t3456", "série\t= #*"),
        // Annoncée de loin : les mots d'entre deux partent aussi.
        ("série du casque : XYZ12", "série #*"),
        ("numero de serie du casque : XYZ12", "numero de serie #*"),
        // Une empreinte, une marque, déjà là et suivies d'autre chose : le tout.
        ("série : #numéro-1a2b3c 3456 vu", "série : #*"),
        ("série du casque : x#numéro-1a2b3c,3456", "série #*"),
        ("série du casque : x<nom#a1b2c3>", "série #*"),
        (r"série : D:\… dans les dossiers", "série : #*"),
        // Les mots qui n'annoncent que suivis d'un signe.
        ("clé : xx-yy zz ; suite", "clé : #* ; suite"),
        ("key=AB12 CD34 | suite", "key=#* | suite"),
        ("Numéro : 12 34 56", "Numéro : #*"),
        ("number -> 12 34", "number -> #*"),
    ]);
}

/// « clé », « key », « numéro », « number » suivis d'un blanc annoncent quand le premier morceau
/// qui suit (jusqu'au blanc suivant) a un chiffre et au moins `MORCEAU_MIN` signes (lettres,
/// chiffres, `-`) : alors, tout le champ part.
#[test]
fn un_mot_ordinaire_suivi_d_un_numero_l_annonce() {
    verifier(&[
        ("clé WXYZ-1234-ABCD", "clé #*"),
        ("numéro 4C4C-4544", "numéro #*"),
        ("vu la clé WXYZ-1234-ABCD hier ; fin", "vu la clé #* ; fin"),
        ("key 1234 et la suite", "key #*"),
        ("Number\u{a0}AB-1 lu", "Number\u{a0}#*"),
        // Quatre signes, pas moins ; les majuscules comptent comme les minuscules.
        ("clé A1B2", "clé #*"),
        ("clé A-12", "clé #*"),
        ("CLÉ AB12 vue", "CLÉ #*"),
        ("Numéro\t4C4C-4544 lu", "Numéro\t#*"),
        ("NUMÉRO  1234", "NUMÉRO  #*"),
    ]);
    for reste in [
        "la clé USB",
        "le numéro 3 sur 12",
        "la CLÉ USB 3.0",
        // Trois signes ; pas de chiffre ; des signes qui ne comptent pas.
        "clé A12 vue",
        "Numéro 123 sur 456",
        "clé ABCD-EFGH",
        "numéro 1.2.3",
        "clé 12,3",
        // Pas un blanc juste derrière, ou un blanc qui finit la ligne.
        "clé-1234",
        "numéro\n4C4C-4544",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// La fin du champ : la fin de la ligne, `;`, `|`, ce qui ferme une valeur ouverte, le mot
/// annonceur suivant. Ce qui la suit reste.
#[test]
fn la_fin_du_champ_arrete_la_valeur() {
    verifier(&[
        ("série : AB12\n3456", "série : #*\n3456"),
        ("série : AB12\r\n3456", "série : #*\r\n3456"),
        ("série : AB12\u{2028}3456", "série : #*\u{2028}3456"),
        ("série : AB12 ; 3456", "série : #* ; 3456"),
        ("série : AB12 | 3456", "série : #* | 3456"),
        ("série : \"AB12\" 3456 vu", "série : \"#*\" 3456 vu"),
        ("serial=(AB12) vu", "serial=(#*) vu"),
        // Un annonceur en fin de ligne n'annonce rien ; le suivant, sur la même ligne, son champ.
        ("série\nAB12", "série\nAB12"),
        ("série :\nAB12", "série :\nAB12"),
        ("série : AB12 S/N : CD34 ; fin", "série : #* S/N : #* ; fin"),
        ("série : S/N : CD34", "série : S/N : #*"),
        ("S/N AB12 clé = CD34", "S/N #* clé = #*"),
    ]);
    rien_ne_reste("série : AB12 S/N : CD34", &["ab12", "cd34"]);
}

/// Un signe collé entre deux lettres ou chiffres ne finit pas le champ : sa fin resterait lisible.
#[test]
fn un_signe_colle_ne_coupe_pas_un_numero() {
    verifier(&[
        ("série : AB12,34 vu", "série : #*"),
        ("série : AB12;34 vu", "série : #*"),
        ("série : AB12|34 vu", "série : #*"),
        ("série : AB12)34 vu", "série : #*"),
        ("SN=XYZ12;x=1", "SN=#*"),
        ("serial=(AB12)34 vu", "serial=(#*"),
        // Le guillemet qui ferme, collé à un morceau : le morceau part, et tout le champ.
        ("série : \"AB12\"34", "série : \"#*"),
        ("série : \"AB12\"3456 vu", "série : \"#*"),
    ]);
    rien_ne_reste("série : AB12<34 vu ; série : AB12\"34 vu", &["34"]);
    let colle = "série\"0123456789ab\"partage";
    let lu = propre(colle);
    assert_eq!(sans_codes(&lu), "série\"#*");
    assert_eq!(propre(&lu), lu);
}

/// Le nombre d'empreintes ne dépend pas du sel : une empreinte déjà posée dans un champ part avec
/// lui, quels que soient ses chiffres.
#[test]
fn le_sel_ne_change_pas_le_nombre_d_empreintes() {
    let texte = r"série#a1b2c3 \\?\vid_1b1c<adresse>";
    let mut octets = [0; 16];
    octets[5] = 20;
    let autre = nettoyer(texte, &caches(), &Sel::new(octets));
    assert_eq!(sans_codes(autre.texte()), sans_codes(&propre(texte)));
    assert_eq!(sans_codes(&propre(texte)), "série#*");
}

/// Le prix du principe : une phrase ordinaire derrière un mot annonceur est cachée aussi.
#[test]
fn une_phrase_derriere_un_annonceur_est_cachee() {
    verifier(&[
        ("une série de 3 essais", "une série #*"),
        ("serial channel: sent 01 02", "serial #*"),
        ("série > AB1", "série > #*"),
        ("série du casque : A1", "série #*"),
    ]);
}

/// Ce qui n'annonce rien reste : un mot collé à un autre, une ponctuation juste derrière,
/// « clé » ou « numéro » sans signe, un annonceur sans rien derrière.
#[test]
fn ce_qui_n_est_pas_vraiment_annonce_reste() {
    for dit in [
        "aSN=XYZ12 et SNx=XYZ12",
        "S-1 et SN, n° 4 sur 12",
        "fin de la série. Ensuite",
        "séries : 3 essais",
        "la clé USB 3.0 et le numéro 3 sur 12",
        "clés : 3, numéros : 4, keyboard=k1",
        "série",
        "série ;",
        "SN=;",
        "série : ",
    ] {
        assert_eq!(propre(dit), dit);
    }
}

#[test]
fn un_numero_de_six_signes_n_est_pas_une_empreinte() {
    // Un numéro de six signes, derrière un dièse : ce n'est pas notre empreinte.
    for dit in [
        "série : #481516",
        "serial #1a2b3c",
        "S/N#facade",
        "serial: \"#481516 AB\"",
    ] {
        rien_ne_reste(dit, &["481516", "1a2b3c", "facade"]);
    }
    // La nôtre reste, seule dans son champ.
    for dit in [
        "série : #numéro-1a2b3c",
        "serial #numéro-1a2b3c",
        "(#numéro-1a2b3c)",
        "série : <nom#1a2b3c>",
        r"série : D:\…",
        r"série : %USERPROFILE%\…",
        "S/N :  %TEMP%",
        "série : #numéro-1a2b3c ; vu",
    ] {
        assert_eq!(propre(dit), dit);
    }
    // Une marque imitée, non.
    assert_eq!(sans_codes(&propre(r"série : xy\…")), "série : #*");
    assert_eq!(propre("#numéro-1a2b3cx.example.com"), "#<adresse>");
    rien_ne_reste(
        "série : #numéro-1a2b3c-secret ; serial=#numéro-1a2b3cd'secret",
        &["-secret", "1a2b3cd"],
    );
}

#[test]
fn un_compte_windows_devient_son_empreinte() {
    verifier(&[
        (
            "compte S-1-5-21-1111111111-2222222222-3333333333-1001 vu",
            "compte #* vu",
        ),
        ("(s-1-5-18)", "(#*)"),
        ("compte S-1-5-21-, vu", "compte #*-, vu"),
        ("compte S-1-x et S-1-", "compte S-1-x et S-1-"),
    ]);
}

#[test]
fn une_longue_suite_hexadecimale_devient_son_empreinte() {
    verifier(&[
        ("0123456789ab", "#*"),
        ("id=0123456789ABCDEF0123, ok", "id=#*, ok"),
        ("xabcdef012345y", "x#*y"),
        ("0x0123456789ABCDEF", "0x#*"),
        // Un identifiant unique part en entier : son début suffirait à le retrouver.
        ("{550e8400-e29b-41d4-a716-446655440000}", "{#*}"),
        (
            "MachineGuid 6f1c2b3a-1234-4ABC-9def-0123456789ab vue",
            "MachineGuid #* vue",
        ),
        ("deviceid6f1c2b3a-1234-4abc-9def-0123456789ab;", "deviceid#*;"),
    ]);
    rien_ne_reste(
        "machine 6f1c2b3a-1234-4abc-9def-0123456789ab vue, x6f1c2b3a-1234-4abc-9def-0123456789abx",
        &["6f1c2b3a", "1234", "4abc", "9def"],
    );
    // Douze, pas onze ; et le même numéro garde son code.
    assert_eq!(propre("0123456789a"), "0123456789a");
    assert_eq!(propre("0123456789ab"), propre("0123456789AB"));
}
