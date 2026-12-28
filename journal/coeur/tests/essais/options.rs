//! Un secret donné à une option (`--api-key`, `--token`, `--password`) se cache toujours : avec ou
//! sans chiffre, avec `:`, `=` ou un blanc, même derrière un nom déjà caché.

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
        // Un mot qui annonce toujours le fait aussi en option.
        ("app --serial\nzorglub", "app --serial\n#*"),
        ("app -key()4C530001234", "app -key#*"),
        // Deux options : chacune garde son nom.
        (
            "app --password zorglub --api-key vouivre",
            "app --password #*-key #*",
        ),
        // Une liste d'arguments, comme Rust l'écrit.
        (
            r#"["--api-key", "zorglub", "--verbose"]"#,
            r##"["--api-key", "#*", "--verbose"]"##,
        ),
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
        // Deux secrets, chacun derrière son nom.
        (
            r"/tmp/x --api-key: zorgvouivresecret C:\y.txt --api-key: zorgvouautre",
            "<chemin>: #*: #*",
        ),
    ]);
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
        ("app --no-password : refusé", "app --no-password : #*"),
        (r"D:\Mon --Série : accès refusé", r"D:\… : #*"),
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

/// Une valeur qui finit contre le mot annonceur suivant garde le signe qui les sépare : la marque
/// collée à ce mot, il n'annonçait plus rien, et la ligne changeait encore au second nettoyage.
#[test]
fn une_marque_ne_se_colle_pas_au_mot_annonceur_suivant() {
    verifier(&[
        (
            "n°<serial'S/N \"serial de zorglub fin",
            "n°<serial'S/N \"serial #*",
        ),
        ("serial: AB12\"serial CD34", "serial: #*\"serial #*"),
    ]);
}
