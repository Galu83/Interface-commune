//! Les numéros de série, de compte et les longues suites hexadécimales.
//!
//! Un mot annonceur (`ANNONCEURS`, `src/nettoyage/numeros.rs` : « série », « serial », « SN »,
//! « S/N »… ; « clé », « key », « numéro », « number »… suivis d'un signe, de mots puis d'un signe,
//! ou d'un blanc et de morceaux qui ressemblent à un numéro) cache tout le champ qui le suit :
//! jusqu'à la fin de la ligne, `;`, `|`, ce qui ferme la valeur si elle s'est ouverte (`"…"`,
//! `(…)`), ou le mot annonceur suivant. Seul au bout de sa ligne, il cache la ligne qui suit (un mot
//! ordinaire sans signe, seulement si elle ressemble à un numéro).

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

/// « clé », « key », « numéro », « number » suivis d'un blanc annoncent quand un des `MORCEAUX`
/// premiers morceaux qui suivent (jusqu'au blanc suivant) a un chiffre et au moins `MORCEAU_MIN`
/// signes (lettres, chiffres, `-`) : alors, tout le champ part.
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
        // Un tiret juste derrière vaut un blanc.
        ("clé-1234", "clé-#*"),
    ]);
    for reste in [
        "la clé USB",
        "le numéro 3 sur 12",
        "la CLÉ USB 3.0",
        // Trois signes ; pas de chiffre ; des signes qui ne comptent pas.
        "clé A12 vue",
        "clé ABCD-EFGH",
        "numéro 1.2.3",
        "clé 12,3",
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
        // Le mot annonceur suivant, sur la même ligne, annonce son propre champ.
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
        // Derrière un point, comme derrière un blanc : une fin de phrase aussi.
        ("fin de la série. Ensuite", "fin de la série. #*"),
        ("fin de la série.\nDémarrage", "fin de la série.\n#*"),
    ]);
}

/// Ce qui n'annonce rien reste : un mot collé à un autre, une ponctuation juste derrière,
/// « clé » ou « numéro » sans signe ni numéro, un annonceur sans rien derrière.
#[test]
fn ce_qui_n_est_pas_vraiment_annonce_reste() {
    for dit in [
        "aSN=XYZ12 et SNx=XYZ12",
        "S-1 et SN, n° 4 sur 12",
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

/// Les `MORCEAUX` premiers morceaux : l'un a un chiffre et `MORCEAU_MIN` signes, ou ils ont
/// ensemble `CHIFFRES_MIN` chiffres (de toute écriture).
#[test]
fn trois_morceaux_sont_regardes() {
    verifier(&[
        // Un premier morceau trop court, ou sans chiffre, devant le vrai numéro.
        ("clé USB 4C4C4544-0047", "clé #*"),
        ("numéro BIOS 7XYZ123", "numéro #*"),
        ("clé ABCD EFGH-1234", "clé #*"),
        ("clé AAAAA BBBBB C1CCC vue", "clé #*"),
        // Des groupes courts : un numéro de téléphone.
        ("numéro 06 00 00 00 00", "numéro #*"),
        ("numéro +33 6 00 00 00 00", "numéro #*"),
        ("numéro (555) 000-0000", "numéro #*"),
        ("Numéro 123 sur 456", "Numéro #*"),
        ("key 12 34", "key #*"),
        // Des chiffres d'une autre écriture comptent aussi.
        ("key ４Ｃ４Ｃ-４５", "key #*"),
        ("numéro ０６ ００ ００", "numéro #*"),
        // « is » n'est pas un signe : c'est un morceau, et le suivant ressemble à un numéro.
        ("product key is AAAA1-BBBB2-CCCC3-DDDD4-EEEE5", "product key #*"),
        // Un mot ordinaire de la table, ou un annonceur suivi d'un chiffre collé, n'arrête pas
        // le compte : son morceau compte comme les autres.
        ("clé 12 numéro 34", "clé #*"),
        ("clé 12 SN3 4", "clé #*"),
    ]);
    for reste in [
        "la clé USB 3.0",
        "le numéro 3 sur 12",
        "numéro 2",
        "clé de voûte",
        "la clé USB 3.0 et le numéro 3 sur 12",
        "numéro 1 sur 2 ou 3",
        "product key is missing",
        // Une marque sans empreinte n'est pas un numéro : elle ne dit rien d'un sel.
        "la clé <adresse> est lue",
        "la clé <chemin> est lue",
        // Un quatrième morceau ne compte pas.
        "numéro un deux trois 4567",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// Un annonceur seul au bout de sa ligne (des blancs, puis au plus un signe permis derrière lui) cache
/// la première ligne non vide qui suit, en entier, et rien de plus ; un mot ordinaire sans signe,
/// seulement si elle ressemble à un numéro.
#[test]
fn un_annonceur_seul_sur_sa_ligne_annonce_la_suivante() {
    verifier(&[
        ("SerialNumber\r\n7XYZ123", "SerialNumber\r\n#*"),
        ("SerialNumber  \nABC1234", "SerialNumber  \n#*"),
        ("série\nAB12", "série\n#*"),
        ("série :\nAB12", "série :\n#*"),
        (
            "Serial Number :\u{a0}\r\n\r\n  \t\r\n  7XYZ123",
            "Serial Number :\u{a0}\r\n\r\n  \t\r\n  #*",
        ),
        // Toute la ligne, quoi qu'elle contienne ; la suivante reste.
        ("S/N\n7XYZ 123 ; AB | CD\nsuite", "S/N\n#*\nsuite"),
        ("série\nAB12  \nsuite", "série\n#*  \nsuite"),
        // Un mot qui n'annonce qu'avec un signe : le signe, ou un numéro sur la ligne suivante.
        ("clé :\nUSB", "clé :\n#*"),
        ("numéro\n4C4C-4544", "numéro\n#*"),
        ("vu le numéro\n06 00 00 00 00", "vu le numéro\n#*"),
        ("ProductKey=\nAAAA1-BBBB2", "ProductKey=\n#*"),
        // Pas seul : son champ est sur sa ligne.
        ("série AB12\nCD34", "série #*\nCD34"),
        // La ligne suivante commence par un annonceur : elle est à lui.
        ("série\nS/N : AB12", "série\nS/N : #*"),
        // Un annonceur au milieu de la ligne suivante ne la coupe pas.
        ("S/N:\nAB12 serial CD34", "S/N:\n#*"),
        // Un annonceur collé au signe d'un autre garde sa valeur, et reste lisible.
        ("S/N:serial 4C53", "S/N:serial #*"),
    ]);
    for reste in [
        "la clé\nUSB 3.0",
        "le numéro\nsuivant",
        "série",
        "série\n\n \n",
        "série :\r\n",
        "série, \nAB12",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// Un annonceur qui peut se coller (`Colle`), collé derrière un mot, compte quand un signe le suit.
#[test]
fn un_annonceur_colle_suivi_d_un_signe_compte() {
    verifier(&[
        ("ProductKey=AAAA1-BBBB2-CCCC3-DDDD4-EEEE5", "ProductKey=#*"),
        ("licenseKey: ABCD-1234", "licenseKey: #*"),
        ("phoneNumber: 0600000000", "phoneNumber: #*"),
        ("deviceNumber=AB12XY", "deviceNumber=#*"),
        ("phoneNumber : 0600000000 ; fin", "phoneNumber : #* ; fin"),
        ("apiKey -> ABCD-1234", "apiKey -> #*"),
    ]);
    for reste in [
        "keyboard=k1",
        "monkey 1234 bananes",
        "phoneNumber 0600000000",
        "oncle : 1234",
        "article: 12",
        "anumero : 1234",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// Jusqu'à `MOTS_MAX` mots entre l'annonceur et son signe.
#[test]
fn des_mots_entre_l_annonceur_et_son_signe() {
    verifier(&[
        ("clé de produit : AAAA1-BBBB2-CCCC3-DDDD4-EEEE5", "clé #*"),
        ("numéro de téléphone : 0600000000", "numéro #*"),
        ("clé d'activation = ABCD", "clé #*"),
        ("Product Key Windows -> ABCD", "Product Key #*"),
        ("vu le numéro de la carte : 1234 ; fin", "vu le numéro #* ; fin"),
        // Un annonceur qui annonce toujours parmi ces mots : la valeur est à lui.
        ("numéro de série : XYZ12", "numéro de série : #*"),
        ("clé série : XYZ12", "clé série : #*"),
    ]);
    for reste in [
        "la clé de la porte du fond : 3",
        "la clé de voûte",
        "numéro de version",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// D'autres mots qui annoncent un numéro.
#[test]
fn les_autres_annonceurs() {
    verifier(&[
        ("Service Tag: 7XYZ123", "Service Tag: #*"),
        ("Asset Tag: ABC123", "Asset Tag: #*"),
        ("Product ID: 00000-00000-00000-AA123", "Product ID: #*"),
        ("N° ABC123", "N° #*"),
        ("Nº ABC123", "Nº #*"),
        ("S.N.: ABC123", "S.N.: #*"),
        ("SN. ABC123", "SN. #*"),
        ("Ser. No. ABC123", "Ser. No. #*"),
        ("Seriennummer: ABC123", "Seriennummer: #*"),
        // Collés, ou écrits autrement.
        ("serviceTag=7XYZ123", "serviceTag=#*"),
        (r#"{"productId":"00000-AA123"}"#, r##"{"productId":"#*"}"##),
        ("asset_tag ABC123", "asset_tag #*"),
        ("Service Tag\r\n7XYZ123", "Service Tag\r\n#*"),
    ]);
    for reste in [
        "le tag : v1.2.3",
        "S-1 et N° 4 sur 12",
        "un service tag",
        "Product ID inconnu",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// Un annonceur échappé ou mal lu se reconnaît, comme un nom (sauf un mot de moins de `MAL_LU_MIN`
/// lettres).
#[test]
fn un_annonceur_echappe_ou_mal_lu_annonce() {
    verifier(&[
        ("SÃ©rie : ABC123", "SÃ©rie : #*"),
        ("s%C3%A9rie=ABC123", "s%C3%A9rie=#*"),
        (r"s\u00e9rie : ABC123", r"s\u00e9rie : #*"),
        (r"num\u{e9}ro : 0600000000", r"num\u{e9}ro : #*"),
        ("num?ro : 0600000000", "num?ro : #*"),
        ("cl\u{FFFD} : ABCD-1234", "cl\u{FFFD} : #*"),
        ("NUMÃ‰RO DE TÃ‰LÃ‰PHONE : 0600000000", "NUMÃ‰RO #*"),
    ]);
    for reste in ["s?n : 12", "?ey : 12", "cl? de voûte"] {
        assert_eq!(propre(reste), reste);
    }
}

/// Un chiffre collé derrière un annonceur se pèse comme derrière un mot ordinaire et un blanc : les
/// `MORCEAUX` premiers morceaux qui commencent à lui doivent ressembler à un numéro (l'un a un
/// chiffre et `MORCEAU_MIN` signes, ou ils ont ensemble `CHIFFRES_MIN` chiffres). Alors tout le
/// champ part.
#[test]
fn un_chiffre_colle_a_un_annonceur_se_pese() {
    verifier(&[
        ("n°12345678", "n°#*"),
        ("N°4C4C4544AB", "N°#*"),
        ("SN7XYZ1234", "SN#*"),
        ("Nº1234", "Nº#*"),
        ("S/N7XYZ1234", "S/N#*"),
        ("S.N.7XYZ1234", "S.N.#*"),
        ("Ser. No.7XYZ1234", "Ser. No.#*"),
        ("sn1234", "sn#*"),
        ("N°12-A", "N°#*"),
        // Plusieurs morceaux, comme derrière un blanc (« n° 06 12 34 56 78 »).
        ("n°06 12 34 56 78", "n°#*"),
        ("N°12 345 678", "N°#*"),
        ("N°12 sur 40", "N°#*"),
        // Un mot entier aussi.
        ("Serial7XYZ1234", "Serial#*"),
        ("serie12345678", "serie#*"),
        ("SerialNo12345678", "SerialNo#*"),
        ("SerialNumber7XYZ1234", "SerialNumber#*"),
        ("numéro12345678", "numéro#*"),
        // Le prix : un nom du code qui ressemble à un numéro part aussi.
        ("key2048", "key#*"),
        ("serial8250", "serial#*"),
        // Jusqu'à la fin du champ, comme derrière un blanc.
        ("commande n°12345678 vue hier ; fin", "commande n°#* ; fin"),
        ("vu (SN7XYZ1234) hier", "vu (SN#*"),
    ]);
    for reste in [
        "n°2",
        "page n°3 sur 12",
        "n°3.1",
        "SN7",
        "S/N12A",
        "serial0",
        "key1",
        // Collé derrière un mot, jamais.
        "aSN7XYZ1234",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// Un point, un tiret ou un souligné juste derrière un annonceur valent un blanc : un mot
/// ordinaire pèse sa valeur comme derrière un blanc ; un annonceur qui annonce toujours cache
/// tout, comme derrière un blanc, sans exception pour le point.
#[test]
fn un_point_ou_un_tiret_derriere_l_annonceur_vaut_un_blanc() {
    verifier(&[
        ("S/N. ABCDEFGH", "S/N. #*"),
        ("S/N. 123", "S/N. #*"),
        ("Serial. 123", "Serial. #*"),
        // « SN » suivi d'un point, et non « SN. » suivi d'un chiffre collé.
        ("SN.7", "SN.#*"),
        ("S/N. 7XYZ1234", "S/N. #*"),
        ("N°. 12345678", "N°. #*"),
        ("numéro-12345678", "numéro-#*"),
        ("N°-12345678", "N°-#*"),
        ("clé-12345678", "clé-#*"),
        ("clé_12345678", "clé_#*"),
        ("numéro-AB12CD", "numéro-#*"),
        ("SerialNo.12345678", "SerialNo.#*"),
        ("clé. ABCD-1234 ; fin", "clé. #* ; fin"),
        ("S/N.\n7XYZ1234", "S/N.\n#*"),
        ("SN.ABC123", "SN.#*"),
    ]);
    for reste in [
        // Rien qui ressemble à un numéro.
        "la clé-de-voûte",
        "le numéro. Puis 3 essais",
        "numéro-ABCD",
        "N°. 3 sur 12",
        // Une virgule n'annonce rien.
        "SN, n° 4",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// Ce qui ouvre une valeur (guillemet, parenthèse), collé derrière un mot ordinaire de la table,
/// vaut un blanc : la valeur se pèse comme derrière un blanc.
#[test]
fn une_ouverture_collee_vaut_un_blanc() {
    verifier(&[
        ("n°(12345678)", "n°#*"),
        ("numéro\"12345678\"", "numéro#*"),
        ("N°«12345678»", "N°#*"),
        ("clé[ABCD-1234] ; fin", "clé#* ; fin"),
    ]);
    for reste in ["n°(3)", "numéro\"2\"", "la clé(s) USB 3.0"] {
        assert_eq!(propre(reste), reste);
    }
}

/// `>` et `\` collés valent un blanc, comme `{`, `<`, `„` et `‚` : une balise
/// (`<numero>…</numero>`, qui part en entier), une accolade, un guillemet échappé.
#[test]
fn une_balise_ou_une_accolade_vaut_un_blanc() {
    verifier(&[
        ("<numero>12345678</numero>", "<numero#*"),
        ("<key>ABCD-1234-EFGH</key>", "<key#*"),
        ("<serial>7XYZ1234</serial> ; fin", "<serial>#* ; fin"),
        ("n°{12345678}", "n°#*"),
        ("serial<7XYZ1234>", "serial#*"),
        ("numéro\\\"12345678\\\"", "numéro#*"),
        ("Seriennummer„12345678“", "Seriennummer#*"),
        ("N°‚12345678‘", "N°#*"),
    ]);
    for reste in ["n°{3}", "numéro>2", "la clé<b>"] {
        assert_eq!(propre(reste), reste);
    }
}

/// Le point final d'un mot de la table (« S.N. », « Ser. No. ») vaut un point juste derrière
/// l'annonceur : ce qui le suit, collé ou non, est caché (sauf derrière `;` ou `|`, qui finissent le
/// champ).
#[test]
fn le_point_final_d_un_annonceur_vaut_un_point_derriere_lui() {
    verifier(&[
        ("S.N.ABCDEFGH", "S.N.#*"),
        ("S.N.123", "S.N.#*"),
        ("Ser.No.ABCDEFGH", "Ser.No.#*"),
        ("S.N. ABCDEFGH", "S.N. #*"),
        ("vu S.N.ABCDEFGH ; fin", "vu S.N.#* ; fin"),
    ]);
}

/// Un chiffre collé derrière un mot fermé (par `)`, `]`, `»`…) se pèse comme collé derrière le
/// mot lui-même.
#[test]
fn un_chiffre_colle_derriere_un_mot_ferme_se_pese() {
    verifier(&[
        ("(n°)12345678", "(n°)#*"),
        ("[SN]7XYZ1234", "[SN]#*"),
        ("«série»12345678", "«série»#*"),
        ("vu (SN)7XYZ1234 hier ; fin", "vu (SN)#* ; fin"),
    ]);
    for reste in ["(n°)2", "[SN]7", "«série»2", "(série)suite"] {
        assert_eq!(propre(reste), reste);
    }
}

/// Une lettre collée derrière un annonceur écrit avec un signe (« N° », « S/N », « S.N. ») se
/// pèse comme un chiffre collé : aucune lettre ne le prolonge en un autre mot. Derrière un mot
/// fait de lettres seules (« SN », « serial »), une lettre collée le prolonge (« SNMP ») : ce
/// n'est plus lui.
#[test]
fn une_lettre_collee_derriere_une_abreviation_a_signe_se_pese() {
    verifier(&[
        ("N°ABC123", "N°#*"),
        ("S/NABC123", "S/N#*"),
        ("S.N.ABC123", "S.N.#*"),
        ("Nºabc12345", "Nº#*"),
    ]);
    for reste in [
        "N°ABC",
        "S/NABC",
        "SNABC123",
        "SerialABC123",
        "numéroABC123",
        "SNMP 3",
    ] {
        assert_eq!(propre(reste), reste);
    }
}

/// Un annonceur fermé par un guillemet ou une parenthèse (`”`, `»`, `’`, `›`, `)`, `]`) annonce
/// comme s'il finissait là.
#[test]
fn un_annonceur_entre_guillemets_ou_parentheses_annonce() {
    verifier(&[
        ("“serial”: AB12 3456", "“serial”: #*"),
        ("«série» : AB12-3456", "«série» : #*"),
        ("(série) AB12-3456", "(série) #*"),
        ("[SerialNumber] 7XYZ123", "[SerialNumber] #*"),
        ("« clé » : ABCD-1234 ; fin", "« clé » : #* ; fin"),
        ("(numéro) 4C4C-4544", "(numéro) #*"),
        ("(série)\nAB12", "(série)\n#*"),
        ("‘serial’: AB12 3456", "‘serial’: #*"),
        ("‹série› : AB12-3456", "‹série› : #*"),
    ]);
    for reste in ["(numéro) 3 sur 12", "(la clé) USB", "«série», vue"] {
        assert_eq!(propre(reste), reste);
    }
}

/// Un identifiant unique a ses tirets : séparés autrement, ses groupes ne font pas un identifiant,
/// et seule la longue suite de la fin part.
#[test]
fn un_identifiant_unique_a_ses_tirets() {
    verifier(&[(
        "6f1c2b3a+1234+4abc+9def+0123456789ab",
        "6f1c2b3a+1234+4abc+9def+#*",
    )]);
}

/// La suite d'un annonceur qui annonce toujours (« série n° … ») reste avec lui, même quand
/// elle n'annoncerait rien seule : seule la valeur part.
#[test]
fn la_suite_d_un_annonceur_reste_avec_lui() {
    verifier(&[("série n° AB", "série n° #*"), ("Serial No AB", "Serial No #*")]);
}

/// Ce qui est caché ne dépend pas du sel : une empreinte de six lettres, sans chiffre (une sur 350
/// environ), compte comme les autres dans ce qui « ressemble à un numéro ».
#[test]
fn une_empreinte_sans_chiffre_compte_comme_les_autres() {
    const APPAREIL: &str = r"\\?\vid_1b1c";
    for (texte, attendu) in [
        (r"s/n Exemple\\?\vid_1b1c", "s/n #*"),
        (r"n° voir\\?\vid_1b1c", "n° #*"),
    ] {
        let mut sans_chiffre = 0;
        for n in 0..4000_u128 {
            let sel = Sel::new(n.to_le_bytes());
            let propre = nettoyer(texte, &caches(), &sel);
            assert_eq!(
                sans_codes(propre.texte()),
                attendu,
                "sel {n} : {}",
                propre.texte()
            );
            // L'empreinte de l'appareil, posée d'abord : celle que l'annonceur trouve derrière lui.
            let appareil = nettoyer(APPAREIL, &caches(), &sel);
            sans_chiffre += usize::from(!appareil.texte().chars().any(char::is_numeric));
        }
        assert!(
            sans_chiffre > 0,
            "aucune empreinte sans chiffre : l'essai ne prouve rien"
        );
    }
}

/// Un mot sans blanc de plus de 1 024 signes, derrière un annonceur, n'est pas lu en entier : il
/// passe pour un numéro. Et un annonceur à plus de 1 024 signes de la fin d'un nom n'est plus pris pour
/// un morceau de ce nom.
#[test]
fn un_mot_ou_un_nom_sans_fin_se_cache() {
    let mot = |n: usize| "z".repeat(n);
    verifier(&[
        (
            &format!("clé {} fin", mot(1024)),
            &format!("clé {} fin", mot(1024)),
        ),
        (&format!("clé {} fin", mot(1025)), "clé #*"),
        (&format!("clé de {} : absente", mot(1025)), "clé #*"),
        // « S/N » annonce toujours : la valeur est à lui, même sans fin.
        (&format!("clé de S/N.{}", mot(1025)), "clé de S/N.#*"),
        (
            &format!(r"D:\Clé\{} : disque plein", mot(1020)),
            r"D:\… : disque plein",
        ),
        (&format!(r"D:\Clé\{} : disque plein", mot(1021)), r"D:\…"),
    ]);
}

/// Ce qui change encore au second nettoyage, comme `docs/SECURITE.md` le dit : le code seul change, rien
/// ne se lit. Une forme corrigée un jour se retire des deux.
#[test]
fn ce_qui_change_encore_au_second_nettoyage() {
    for ligne in [
        r#"S/N:\4C53" série""#,
        r#"S/N:\n4C53" série""#,
        r#"S/N:\zorglub" série""#,
        r"S/N://-<adresse>;<adresse>",
    ] {
        let une = propre(ligne);
        let deux = propre(&une);
        assert_ne!(une, deux, "corrigé : à retirer d'ici et du document");
        assert_eq!(sans_codes(&une), r"S/N:\#*");
        assert_eq!(sans_codes(&deux), r"S/N:\#*");
        assert_eq!(propre(&deux), deux);
    }
    // Un message coupé à `MESSAGE_MAX` au milieu d'une marque : au second, ce début de marque est caché.
    let coupe = format!("{}SN: 4C530001234 fin", "mot ".repeat(3_996));
    let une = propre(&coupe);
    let deux = propre(&une);
    assert_ne!(une, deux, "corrigé : à retirer d'ici et du document");
    for lu in [&une, &deux] {
        assert!(lu.contains("SN: #numéro-") && !lu.contains("4C53"));
    }
}

/// Un signe collé derrière le mot annonceur, qui ne le ferme pas et n'annonce rien, laisse lire la suite,
/// comme `docs/SECURITE.md` le dit : tous les signes du clavier sont essayés, un signe corrigé un jour se
/// retire des deux.
#[test]
fn ce_qui_se_lit_encore_derriere_un_signe_colle() {
    const AU_CLAVIER: &str = "!$%&*+,/;?@^|}~";
    let clavier = ('!'..='~').filter(char::is_ascii_punctuation);
    for signe in clavier.chain("…•·–—™".chars()) {
        let se_lit = !signe.is_ascii() || AU_CLAVIER.contains(signe);
        for nom in ["serial", "numéro", "SN", "S/N", "api-key", "--token"] {
            for suite in [" ", ": ", " : ", "=", ""] {
                // Collé des deux côtés, `@` fait une adresse électronique, cachée.
                if signe == '@' && suite.is_empty() {
                    continue;
                }
                let texte = format!("vu {nom}{signe}{suite}4C530001234");
                let lu = propre(&texte);
                assert_eq!(lu.contains("4C530001234"), se_lit, "{texte:?} : {lu:?}");
            }
        }
    }
    for forme in [
        "{serial} 4C53zorglub",
        "{serial}: 4C53zorglub",
        "{numéro}: 4C53zorglub",
        "${SN}=4C53zorglub",
        "**Serial**: 4C53zorglub",
        "|serial|4C53zorglub|",
        "**--token**: zorglub",
        // `;` et `|` finissent un champ, même sans être collés.
        "| Serial | 4C53zorglub |",
        "S/N: | 4C53zorglub",
        "S/N: ; 4C53zorglub",
        "--token | zorglub",
        // Un signe de plus derrière celui qui ferme le mot : il n'annonce rien non plus.
        "(SN), 4C53zorglub",
        "[serial]}: 4C53zorglub",
        "**[Serial]**: 4C53zorglub",
        // Un signe derrière le `:` d'une option.
        "**--token:** zorglub",
        // Un groupe vide derrière un signe ou un blanc, et non la virgule d'une liste.
        "SN: () 4C53zorglub",
        "SN: [] 4C53zorglub",
        r#""SN" () 4C53zorglub"#,
        "SN: «» 4C53zorglub",
        // Derrière une parenthèse refermée, quel que soit le mot.
        "numéro: (usb) : 4C53zorglub",
        "clé: (usb) : 4C53zorglub",
        r#""serial",|4C53zorglub"#,
        // La valeur à la ligne suivante, derrière un mot entre guillemets ou un signe de trop.
        "\"SN\"\n4C53zorglub",
        "S/N (\n4C53zorglub",
        "S/N: \"\n4C53zorglub",
        "S/N = :\n4C53zorglub",
        "S/N;\n4C53zorglub",
        // Des écritures que la table n'a pas.
        "№: 4C53zorglub",
        "ＳＮ: 4C53zorglub",
        "SN：4C53zorglub",
        "num&eacute;ro: 4C53zorglub",
    ] {
        let lu = propre(forme);
        assert!(lu.contains("zorglub"), "{forme:?} se cache : {lu:?}");
    }
    for forme in [
        r#"{"serial"}: 4C53zorglub"#,
        "{serial: 4C53zorglub}",
        "(serial): 4C53zorglub",
        "<serial> 4C53zorglub",
        "**Serial:** 4C53zorglub",
        r#""SN", () 4C53zorglub"#,
        r#"SN: "" 4C53zorglub"#,
        r#""SN", "" 4C53zorglub"#,
        "(SN) 4C53zorglub",
        "(SN)\n4C53zorglub",
        "S.N.,4C53zorglub",
        r#"["SN:","4C53zorglub"]"#,
        "clé «» 4C53zorglub",
        "numéro () 4C53zorglub",
        "serial number (usb) : 4C53zorglub",
    ] {
        rien_ne_reste(forme, &["zorglub"]);
    }
}
