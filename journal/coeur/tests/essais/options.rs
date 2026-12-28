//! Un secret donné à une option (`--api-key`, `--token`, `--password`) se cache : avec ou sans
//! chiffre, avec `:`, `=` ou un blanc, même derrière un nom déjà caché. Ce qui s'en lit encore : `docs/SECURITE.md`.

use super::{propre, rien_ne_reste, verifier};

/// Les noms, déjà cachés, derrière lesquels un mot annonceur collé n'annonce d'ordinaire rien.
const NOMS: [&str; 11] = [
    r"D:\x",
    r"D:\x\y.txt",
    r"C:\Users\exemple\x",
    r"\\nas\x",
    "/tmp/x",
    "/home/nom/x",
    "https://example.com/x",
    r"%ZORG%\x",
    r"\Device\x\y",
    r"Documents\x",
    r"C:\x.txt vers /tmp/x",
];

#[test]
fn le_secret_d_une_option_se_cache_sous_toutes_ses_formes() {
    let options = [
        "--api-key",
        "--apikey",
        "-key",
        "--token",
        "-token",
        "--access-token",
        "--password",
        "--db.password",
        "--db_passwd",
        "--pwd",
        "--passphrase",
        "--client-secret",
        "--TOKEN",
    ];
    for devant in NOMS
        .map(|nom| format!("{nom} "))
        .iter()
        .map(String::as_str)
        .chain(["", "app "])
    {
        for option in options {
            for signe in [": ", " : ", ":", "=", " = ", " ", "=\"", " '"] {
                for secret in ["zorglub", "a1b", "zorgvou12"] {
                    rien_ne_reste(&format!("{devant}{option}{signe}{secret}"), &[secret]);
                }
            }
        }
    }
}

/// Le texte exact, forme par forme.
#[test]
fn ce_qui_reste_autour_du_secret_d_une_option() {
    verifier(&[
        (r"D:\x --api-key: zorglub", r"D:\…: #*"),
        (r"D:\x --api-key: a1b", r"D:\…: #*"),
        ("app --apikey zorglub", "app --apikey #*"),
        ("app --token zorglub", "app --token #*"),
        ("app --password=zorglub", "app --password=#*"),
        ("app --password \"zorg lub\" fin", "app --password \"#*\" fin"),
        ("app --token 'zorg;lub' fin", "app --token '#*' fin"),
        ("app --token:\nzorglub", "app --token:\n#*"),
        // Ce qui ferme, collé au nom, reste.
        ("(--token) zorglub", "(--token) #*"),
        // Un mot qui annonce toujours le fait aussi en option.
        ("app --serial\nzorglub", "app --serial\n#*"),
        ("app -key()4C530001234", "app -key#*"),
        // Une seconde option part avec le secret de la première.
        ("app --password zorglub --api-key vouivre", "app --password #*"),
        // Une liste d'arguments, comme Rust l'écrit.
        (
            r#"["--token", "zorglub", "--verbose"]"#,
            r##"["--token", "#*", "--verbose"]"##,
        ),
        // « key » annonce déjà sans tiret, et prend la fin de la ligne : l'option n'en rend rien.
        (r#"["--api-key", "zorglub", "--verbose"]"#, r##"["--api-key#*"##),
        (r#"["--password","zorglub"]"#, r##"["--password","#*"]"##),
        // Derrière un dossier d'Unix que le nom d'avant (un chemin de Windows, un appareil, une adresse
        // IPv6) a pris avec lui.
        (r"C:\x.txt vers /tmp/x --api-key: zorglub", r"C:\…: #*"),
        (
            r"\\?\hid#vid_1b1c&pid_0001#7&aa11/dev/disk/by-label/x --key: zorglub",
            "1B1C:0001#*: #*",
        ),
        (
            r"2001:db8::77)~\/@zorglub\/plan.txt --api-key: vouivre",
            "<adresse>: #*",
        ),
        (
            r"/tmp/x --api-key: zorgvouivresecret C:\y.txt --api-key: zorgvouautre",
            "<chemin>: #*",
        ),
    ]);
}

/// Chaque signe que `docs/SECURITE.md` cite peut précéder le nom d'une option, fermé ou non derrière lui.
#[test]
fn une_option_se_reconnait_derriere_chaque_signe_annonce() {
    for (devant, derriere) in [
        ("\"", "\""),
        ("'", "'"),
        ("`", "`"),
        ("(", ")"),
        ("[", "]"),
        ("{", ""),
        (",", ""),
        (";", ""),
        ("=", ""),
        ("|", ""),
    ] {
        for forme in [
            format!("{devant}--token zorglub"),
            format!("{devant}--token{derriere} zorglub"),
            format!("app {devant}--token{derriere}: zorglub"),
        ] {
            rien_ne_reste(&forme, &["zorglub"]);
        }
    }
}

/// Un mot annonceur derrière un tiret n'est une option que si un blanc, ou ce qui ouvre une valeur,
/// précède le tiret : ailleurs, c'est la fin d'un nom, et l'erreur se lit.
#[test]
fn un_nom_qui_finit_comme_une_option_laisse_lire_l_erreur() {
    verifier(&[
        (r"D:\Clé : disque plein", r"D:\… : disque plein"),
        (r"D:\x-key : introuvable", r"D:\… : introuvable"),
        (r"D:\a\-Série : accès refusé", r"D:\… : accès refusé"),
        (r"D:\a\--key : accès refusé", r"D:\… : accès refusé"),
        (r"D:\a\--token : accès refusé", r"D:\… : accès refusé"),
        ("nas-serial.example.com : absent", "<adresse> : absent"),
    ]);
}

/// « token », « password » n'annoncent rien ailleurs que dans une option : l'erreur se lit.
#[test]
fn hors_d_une_option_un_jeton_n_annonce_rien() {
    for ligne in [
        "token : expiré",
        "password incorrect",
        "le secret : introuvable",
        "app --tokenize zorglub",
        "app --tokens zorglub",
        "app -p zorglub",
        "app --token\nzorglub",
    ] {
        assert_eq!(propre(ligne), ligne);
    }
}

/// Le prix : une option qui parle d'un fichier de clé, ou l'erreur derrière une option, part aussi.
#[test]
fn ce_qu_une_option_emporte_avec_elle() {
    verifier(&[
        ("app --key-file x : introuvable", "app --key-#*"),
        // Derrière un mot annonceur aussi, un nom à un seul tiret est une option.
        ("la clé -key sur 12", "la clé -key #*"),
        // La marque posée derrière l'option fait annoncer « clé » au passage suivant : le nom part aussi.
        ("la clé -xkey sur 12", "la clé -#*"),
        ("la clé-key sur 12", "la clé-key sur 12"),
        ("app --no-password : refusé", "app --no-password : #*"),
        (r"D:\Mon --Série : accès refusé", r"D:\… : #*"),
        // `-qzapwd` est une option : son nom contient `pwd`.
        ("/home/{-qzapwd : panne", "%USERPROFILE% : #*"),
    ]);
}

/// Une erreur de plus de 1 024 signes, sans `:`, derrière un nom qui contient un mot annonceur : en
/// chercher le signe plus loin relirait la ligne à chaque annonceur. Elle se cache.
#[test]
fn une_erreur_trop_longue_pour_etre_relue_se_cache() {
    let ligne = |k: usize| format!(r"D:\Clé : disque {}", "plein ".repeat(k));
    assert!(propre(&ligne(100)).contains("plein"));
    rien_ne_reste(&ligne(200), &["plein"]);
}

/// De ce côté-ci de la limite, l'erreur se lit : 1 024 signes pile ; ou plus, mais au-delà du `;` qui la
/// finit ; ou un signe et un nombre au-delà de ce `;`.
#[test]
fn une_erreur_assez_courte_pour_etre_relue_se_lit() {
    let ligne = |n: usize| format!(r"D:\Clé : {}", "plein ".repeat(300).get(..n).unwrap_or_default());
    assert!(propre(&ligne(1_024)).contains("plein"));
    assert!(!propre(&ligne(1_025)).contains("plein"));
    let suivie = format!(r"D:\Clé : disque zorglub; {}", "plein ".repeat(300));
    assert!(propre(&suivie).contains("zorglub"));
    let suivie = r"D:\Clé : la copie du disque zorglub est pleine;: 1920";
    assert!(propre(suivie).contains("zorglub"), "{}", propre(suivie));
}

/// Un mot annonceur collé par un signe à la valeur d'un autre en fait partie : la marque se collerait à
/// lui, il n'annoncerait plus rien, et sa valeur se lirait. S'il annonce la ligne d'après, il reste.
#[test]
fn une_marque_ne_se_colle_pas_au_mot_annonceur_suivant() {
    verifier(&[
        ("n°<serial'S/N \"serial de zorglub fin", "n°#*"),
        ("serial: AB12\"serial CD34", "serial: #*"),
        ("serial: AB12\"serial\nzorglub", "serial: #*\"serial\n#*"),
    ]);
    for mot in ["clé", "clé de produit", "key", "numéro", "n°"] {
        for suite in [
            r#""serial", "SECRET""#,
            r#""SN", "SECRET""#,
            "'serial', 'SECRET'",
            r#"("serial", "SECRET")"#,
            r#"["serial", "SECRET"]"#,
            r#""serial": "", "SECRET""#,
            r#""--serial", "SECRET""#,
            r#"{"key":"--token","value":"SECRET"}"#,
        ] {
            let ligne = format!("erreur {mot} {}", suite.replace("SECRET", "4C530001234"));
            rien_ne_reste(&ligne, &["4C530001234"]);
        }
    }
    rien_ne_reste("erreur clé \"serial\" (usb) 4C530001234", &["4C530001234"]);
}

/// Derrière un nom entre guillemets, la virgule d'une liste vaut un signe, pour tout mot qui annonce
/// toujours, en option ou non. Sans guillemet, elle sépare une énumération.
#[test]
fn la_virgule_d_une_liste_annonce_la_valeur_qui_suit() {
    for tiret in ["", "-", "--"] {
        for mot in ["serial", "sn", "ser-no.", "serial-number", "série"] {
            for guillemet in ["\"", "'", "`"] {
                for virgule in [",", ", ", " , ", ",\n    ", ", None, "] {
                    for secret in ["zorglub", "4C53001"] {
                        let nom = format!("{guillemet}{tiret}{mot}{guillemet}");
                        let ligne = format!("app [{nom}{virgule}{guillemet}{secret}{guillemet}]");
                        rien_ne_reste(&ligne, &[secret]);
                    }
                }
            }
        }
    }
    verifier(&[
        (
            r#"["--serial", "zorglub", "--verbose"]"#,
            r##"["--serial", "#*", "--verbose"]"##,
        ),
        ("SN, port 4", "SN, port 4"),
        // Détachée du mot par un blanc, la virgule part avec la valeur.
        ("SN , 4C530001234", "SN #*"),
        ("SN ,(;", "SN #*;"),
    ]);
}

/// Un chiffre collé au mot, un guillemet qui ouvre la valeur d'un second mot : rien ne s'en lit.
#[test]
fn le_secret_colle_ou_derriere_un_second_mot_se_cache() {
    verifier(&[
        ("app --pwd7xyzw12", "app --pwd#*"),
        ("app --token \"ab key:\"vouivre\" fin", "app --token \"#*"),
    ]);
}

/// Le signe, la virgule ou le bout de ligne derrière un nom entre guillemets, un mot de suite
/// (« number », « id ») au bout de sa ligne, une valeur qui s'ouvre et se referme avant la fin.
#[test]
fn une_option_annonce_comme_le_mot_sans_tiret() {
    verifier(&[
        ("\"--api-key\":\nzorglub", "\"--api-key\":\n#*"),
        ("\"--api-key\": \n\"zorglub\"", "\"--api-key\": \n#*"),
        ("'--serial' :\nzorglub", "'--serial' :\n#*"),
        ("\"--token\":\nzorglub", "\"--token\":\n#*"),
        ("\"--token\" : zorglub", "\"--token\" : #*"),
        ("--serial-number\nABCDEF", "--serial-number\n#*"),
        ("--serial id:\nzorglub", "--serial id:\n#*"),
        ("--secret-key:\nzorglub", "--secret-key:\n#*"),
        ("--numero (555) 000-0000", "--numero #*"),
        ("--api-key [usb] 4C530001234", "--api-key #*"),
        ("--key \"ab 12\" 4C530001234", "--key #*"),
        (r#"["--api-key" , "7XYZ1234"]"#, r##"["--api-key#*"##),
        (r#"["--token" , "zorglub"]"#, r##"["--token" , "#*"]"##),
        (
            "[\n    \"--token\",\n    \"zorglub\",\n]",
            "[\n    \"--token\",\n    #*\n]",
        ),
    ]);
}

/// Un mot annonceur dans la valeur ne la coupe pas, sauf celui qui annonce la ligne d'après : derrière
/// un chemin, il serait pris pour un morceau de nom, et la fin du secret se lirait.
#[test]
fn un_mot_annonceur_ne_coupe_pas_le_secret_d_une_option() {
    for devant in NOMS.iter().chain(&["app"]) {
        for option in ["--token", "--password", "--api-key", "--serial"] {
            for valeur in [
                ": https://example.com/x?key: vouivre",
                r": D:\Clé : vouivre",
                r#": "D:\Clé : vouivre""#,
                " zorg-key: vouivre",
                ": nas-serial.example.com : vouivre",
                ": \"zorg serial\" vouivre",
                ": zorg --token:\nvouivre",
            ] {
                rien_ne_reste(&format!("{devant} {option}{valeur}"), &["vouivre"]);
            }
        }
    }
}

/// Les limites que `docs/SECURITE.md` annonce : chacune laisse bien lire le secret. Une forme cachée
/// un jour se retire des deux.
#[test]
fn ce_qui_se_lit_encore_pres_d_une_option() {
    for forme in [
        "-p zorglub",
        "-k zorglub",
        "--tokens zorglub",
        "--bearer zorglub",
        "--credential zorglub",
        "--passwordzorglub",
        "–token zorglub",
        "/token zorglub",
        "args:--token=zorglub",
        "<--token zorglub>",
        "--pass-word zorglub",
        "--api key zorglub",
        "--user:token zorglub",
        "--token/zorglub",
        "--x-token[0]=zorglub",
        "--token,zorglub",
        "[--token, zorglub]",
        "--token\nzorglub",
        "--token \\\nzorglub",
        "--password=ab|$zorglub",
        r#"--password "ab\" zorglub""#,
        "--password=;zorglub",
        "--password=()zorglub",
        r#""--token", () zorglub"#,
        r#""--token", []zorglub"#,
        "--token \\\nzorg4lub zorglub",
        "--token=\\\nzorglub",
        "--token \"\nzorglub",
        "--token `\nzorglub",
        "--password=(ab) zorglub",
        "--password=[ab] zorglub",
        "--serial (usb) : zorglub",
        "--token&zorglub",
        "{--token} zorglub",
        "--token=“” zorglub",
        "--token%20zorglub",
        r#"{"key":"--token","value":"zorglub"}"#,
        r#""--token", {} zorglub"#,
        r"x\n--token zorglub",
        "--token (\nzorglub",
        "--token [\nzorglub",
        "--token {\nzorglub",
        "--token,\nzorglub",
        "--token ;\nzorglub",
        "--token |\nzorglub",
        "--token *\nzorglub",
        "--token &\nzorglub",
        "--token=ab\nzorglub",
    ] {
        let lu = propre(&format!("app {forme}"));
        assert!(lu.contains("zorglub"), "{forme:?} se cache : {lu:?}");
    }
}

/// Une des deux fois où une option laisse lire ce que le même mot sans tiret cache (`docs/DECISIONS.md`,
/// n° 31) : elle prend le groupe donné derrière la virgule d'une liste, et lui seul, dès le premier
/// passage. Le mot ordinaire, lui, pèse toute la suite. Un mot qui annonce toujours fait comme l'option.
#[test]
fn une_option_laisse_lire_ce_qui_suit_son_groupe() {
    verifier(&[
        ("app \"cle\", (4C530001234) : zorglub", "app \"cle#*"),
        (
            "app \"--cle\", (4C530001234) : zorglub",
            "app \"--cle\", (#*) : zorglub",
        ),
        (
            "app \"SN\", (4C530001234) : zorglub",
            "app \"SN\", (#*) : zorglub",
        ),
    ]);
}

/// L'autre fois. Au premier passage, `zorglub` se lit aussi sans tiret : c'est la marque d'un autre mot
/// (`--serial x`) qui fait annoncer, au second, `cle`, ou `number` seul au bout de sa ligne. L'option, elle,
/// a déjà pris sa valeur, `number` compris. Sans cet autre mot, les deux lignes se lisent.
#[test]
fn une_option_a_deja_sa_valeur_quand_une_marque_fait_annoncer_le_mot() {
    verifier(&[
        ("app cle number\nzorglub --serial x", "app cle number\n#*"),
        (
            "app --cle number\nzorglub --serial x",
            "app --cle #*\nzorglub --serial #*",
        ),
        // C'est `number` qui annonce, pas `cle` : sans lui, ou derrière une autre option, rien ne change.
        ("app number\nzorglub --serial x", "app number\n#*"),
        (
            "app --token number\nzorglub --serial x",
            "app --token #*\nzorglub --serial #*",
        ),
        ("app cle number\nzorglub", "app cle number\nzorglub"),
        ("app --cle number\nzorglub", "app --cle #*\nzorglub"),
        ("app cle )\nzorglub --serial x", "app cle )\n#*"),
        (
            "app --cle )\nzorglub --serial x",
            "app --cle #*\nzorglub --serial #*",
        ),
        // La même, sur une seule ligne, derrière une valeur entre guillemets.
        ("app cle \"ab\" zorglubserial--token", "app cle #*"),
        (
            "app --cle \"ab\" zorglubserial--token",
            "app --cle \"#*\" zorglubserial--#*",
        ),
        ("cle\"--api-key\n-zorglub-number--token", "cle\"--api-key\n#*"),
        (
            "--cle\"--api-key\n-zorglub-number--token",
            "--cle\"#*\n-zorglub-number--#*",
        ),
        ("app cle \"ab\" zorglub", "app cle \"ab\" zorglub"),
        ("app --cle \"ab\" zorglub", "app --cle \"#*\" zorglub"),
    ]);
}
