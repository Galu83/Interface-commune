//! Les numéros de série, de compte et les longues suites hexadécimales.

use super::{propre, rien_ne_reste, sans_codes, verifier};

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
        // Une virgule finit la valeur.
        ("série : AB12,34 vu", "série : #*,34 vu"),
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
