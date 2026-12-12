//! Les numéros de série, de compte et les longues suites hexadécimales.

use journal_commun_coeur::{Sel, nettoyer};

use super::{caches, propre, rien_ne_reste, sans_codes, verifier};

#[test]
fn un_numero_de_serie_devient_son_empreinte() {
    verifier(&[
        ("souris serial: XYZ123456789, ok", "souris serial: #*, ok"),
        ("serial_number=XYZ12", "serial_number=#*"),
        ("serialNumber=\"XYZ 12 A\" fin", "serialNumber=\"#*\" fin"),
        (r#"{"serial":"XYZ12","x":1}"#, r##"{"serial":"#*","x":1}"##),
        (r#"{\"serial\":\"XYZ12\"}"#, r##"{\"serial\":\"#*"}"##),
        ("numéro de série : XYZ12", "numéro de série : #*"),
        ("NUMÉRO DE SÉRIE: xyz12.", "NUMÉRO DE SÉRIE: #*"),
        (
            "numero de serie du casque : XYZ12",
            "numero de serie du casque : #*",
        ),
        ("S/N XYZ12", "S/N #*"),
        ("s/n: abcdef", "s/n: #*"),
        ("SN=XYZ12;", "SN=#*;"),
        ("série XYZ12 AB34 vue", "série #* vue"),
        ("série n° XYZ12", "série n° #*"),
        ("série number : abc", "série number : #*"),
        // Une virgule suivie d'un blanc finit la valeur.
        ("série : AB12, 34 vu", "série : #*, 34 vu"),
        // Ce qu'écrit Rust autour d'une valeur ; d'autres façons de l'annoncer.
        (r#"serial: Some("XYZ12"), vu"#, r##"serial: Some("#*"), vu"##),
        ("serial=Ok(XYZ12)", "serial=Ok(#*)"),
        (r#"serial: ["XYZ12"] vu"#, r##"serial: ["#*"] vu"##),
        (r#"serial: Some(Some("XYZ12"))"#, r##"serial: Some(Some("#*"))"##),
        (r#"serial Some("XYZ12")"#, r##"serial Some("#*")"##),
        ("serial \"XYZ12\" vu", "serial \"#*\" vu"),
        ("série « XYZ12 » vue", "série « #* » vue"),
        ("serial -> XYZ12", "serial -> #*"),
        ("serial → XYZ12, vu", "serial → #*, vu"),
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

/// Un signe collé entre deux lettres ou chiffres ne coupe pas le numéro : sa fin resterait lisible.
#[test]
fn un_signe_colle_ne_coupe_pas_un_numero() {
    verifier(&[
        ("série : AB12,34 vu", "série : #* vu"),
        ("série : AB12;34 vu", "série : #* vu"),
        ("série : AB12|34 vu", "série : #* vu"),
        ("série : AB12)34 vu", "série : #* vu"),
        ("série : AB12]34 vu", "série : #* vu"),
        ("série : AB12'34 vu", "série : #* vu"),
        ("série : AB12»34 vu", "série : #* vu"),
        ("série : AB12`34 vu", "série : #* vu"),
        ("série : AB12,34,56 vu", "série : #* vu"),
        ("série AB12,34 vu", "série #* vu"),
        ("série : AB 12,34 vu", "série : #* vu"),
        ("SN=XYZ12;", "SN=#*;"),
        ("SN=XYZ12;x=1", "SN=#*"),
    ]);
    rien_ne_reste("série : AB12<34 vu ; série : AB12\"34 vu", &["34"]);
    // Entre guillemets, la valeur finit au guillemet : l'empreinte reste, et ce qui suit aussi.
    let entre = "série\"0123456789ab\"partage";
    let lu = propre(entre);
    assert_eq!(sans_codes(&lu), "série\"#*\"partage");
    assert_eq!(propre(&lu), lu);
    // Une empreinte imitée, suivie de la fin du numéro : le tout.
    rien_ne_reste("série : #numéro-1a2b3c,34 vu", &["34"]);
    // Annoncée de loin : le chiffre qui suit l'empreinte compte, et rien après elle n'est sauté.
    rien_ne_reste("série du casque : x#numéro-1a2b3c,3456", &["3456"]);
}

/// Le nombre d'empreintes ne dépend pas du sel : une empreinte déjà posée n'est jamais lue comme
/// un morceau du numéro, quels que soient ses chiffres.
#[test]
fn le_sel_ne_change_pas_le_nombre_d_empreintes() {
    let texte = r"série#a1b2c3 \\?\vid_1b1c<adresse>";
    let mut octets = [0; 16];
    octets[5] = 20;
    let autre = nettoyer(texte, &caches(), &Sel::new(octets));
    assert_eq!(sans_codes(autre.texte()), sans_codes(&propre(texte)));
    assert_eq!(sans_codes(&propre(texte)), "série#* #*<adresse>");
    // Un morceau qui n'a de chiffre que dans une empreinte n'en a pas.
    let morceau = "série du casque : x#numéro-a1b2c3";
    let toutes_en_lettres = "série du casque : x#numéro-abcdef";
    assert_eq!(propre(morceau), morceau);
    assert_eq!(propre(toutes_en_lettres), toutes_en_lettres);
    // De même pour l'empreinte d'un nom.
    let nom = "série du casque : x<nom#a1b2c3>";
    assert_eq!(propre(nom), nom);
}

/// Ce qui ressemble à la fin d'une empreinte sans en être une ne cache pas un chiffre.
#[test]
fn une_fausse_empreinte_ne_cache_pas_un_chiffre() {
    verifier(&[
        ("série du casque : 1bcd2a3b4c5> vu", "série du casque : #*> vu"),
        ("série du casque : 1bcdefghijk> vu", "série du casque : #*> vu"),
    ]);
}

/// Une valeur annoncée de loin, trop courte ou sans vrai signe ; une clé collée à un mot.
#[test]
fn ce_qui_n_est_pas_vraiment_annonce_reste() {
    for dit in [
        "série du casque : A1",
        "série > AB1",
        "aSN=XYZ12 et SNx=XYZ12",
        "série de ce casque sans fil bien rangé dans le tiroir : AB12",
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
    // La nôtre reste ; pas ce qui la suit.
    for dit in [
        "série : #numéro-1a2b3c",
        "serial #numéro-1a2b3c",
        "(#numéro-1a2b3c)",
        "série : <nom#1a2b3c>",
        r"série : D:\…",
        r"série : D:\… dans les dossiers",
        r"série : %USERPROFILE%\…",
        "S/N :  %TEMP%",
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
        (
            "{550e8400-e29b-41d4-a716-446655440000}",
            "{550e8400-<adresse>-#*}",
        ),
    ]);
    // Douze, pas onze ; et le même numéro garde son code.
    assert_eq!(propre("0123456789a"), "0123456789a");
    assert_eq!(propre("0123456789ab"), propre("0123456789AB"));
}

/// Un numéro écrit en morceaux, séparés par des blancs de toutes sortes ou par un tiret entouré
/// de blancs : aucun morceau ne reste lisible. Jamais au-delà de la ligne.
#[test]
fn un_numero_en_morceaux_ne_laisse_rien_lisible() {
    verifier(&[
        ("série : AB12  3456", "série : #*"),
        ("série : AB12\t3456", "série : #*"),
        ("série : AB12\u{a0}3456", "série : #*"),
        ("série : AB12 - 3456", "série : #*"),
        ("série : AB12  3456 vu", "série : #* vu"),
        (
            "série : AB12\u{2007}\u{202f}\u{3000}34 56\u{2009}–\u{2009}78 vu",
            "série : #* vu",
        ),
        ("série : AB12 / 3456 _ 78 vu", "série : #* vu"),
        ("S/N : AB12 \t 3456, vu", "S/N : #*, vu"),
        ("série AB12\t3456 vue", "série #* vue"),
        // Un blanc autre que l'espace autour du signe qui annonce la valeur.
        ("série :\u{a0}AB12345678 vu", "série :\u{a0}#* vu"),
        ("série\u{a0}:\u{a0}ABCDEFGH vu", "série\u{a0}:\u{a0}#* vu"),
        ("série\t= AB12\t3456", "série\t= #*"),
        // Une empreinte imitée, suivie d'un morceau : le tout.
        ("série : #numéro-1a2b3c 3456 vu", "série : #* vu"),
        // Un morceau sans chiffre, ou sur la ligne suivante, n'en est pas un.
        ("série : AB12  vu  ici", "série : #*  vu  ici"),
        ("série : AB12 - fin", "série : #* - fin"),
        ("série : AB12\n3456", "série : #*\n3456"),
        ("série : AB12\r\n3456", "série : #*\r\n3456"),
        ("série : AB12, 34 vu", "série : #*, 34 vu"),
        // Un morceau dont la fin ressemble à une empreinte n'en est pas une.
        ("série : AB12 3456 7890123456", "série : #*"),
        // Entre guillemets, un morceau collé au guillemet qui ferme ; un morceau après un blanc
        // n'en est pas un.
        ("série : \"AB12\"3456 vu", "série : \"#*\" vu"),
        ("série : \"AB12\" 3456 vu", "série : \"#*\" 3456 vu"),
    ]);
    rien_ne_reste(
        "série : AB12  3456 ; série : AB12\t3456 ; série : AB12\u{a0}3456 ; série : AB12 - 3456",
        &["3456", "ab12"],
    );
}
