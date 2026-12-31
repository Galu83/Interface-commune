//! Les appareils Windows, les chemins réseau, les dossiers du profil et tout autre chemin.

use super::{propre, rien_ne_reste, sans_codes, verifier};

#[test]
fn un_identifiant_d_appareil_perd_son_exemplaire() {
    verifier(&[
        (
            r"\\?\hid#vid_046d&pid_c52b&mi_02#8&2e8f1a3&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030} ouvert",
            "046D:C52B#* ouvert",
        ),
        (
            r"endpoint corsair:\\?\hid#vid_046d&pid_c52b&mi_02#8&2e8f1a3&0 : arrêté",
            "endpoint corsair:046D:C52B#* : arrêté",
        ),
        (r"\\\\?\\HID#VID_046D&PID_C52B#8&2e8f1a3 lu", "046D:C52B#* lu"),
        (r"//?/hid#vid_046d&pid_c52b#8&2e8f1a3, lu", "046D:C52B#*, lu"),
        (
            r"nœud HID\VID_1B1C&PID_1B2D&MI_00\7&1abc&0&0000 : erreur",
            "nœud 1B1C:1B2D#* : erreur",
        ),
        (r"« USB\VID_1B1C&PID_1B2D\SERIE0001 »", "« 1B1C:1B2D#* »"),
        (
            r"pilote BTHENUM\{0000110B}_LOCALMFG&0002\7&1234ABC&0&020000AABBCC_C00000000 vu",
            "pilote #* vu",
        ),
        ("BthLEDevice#{0000180f}_020000aabbcc#8&1 vue", "#* vue"),
        (
            r#"(SWD\MMDEVAPI\{0.0.0}.{020000AABBCC}) et "usb#vid_1b1c&pid_0a51#x""#,
            r#"(#*) et "1B1C:0A51#*""#,
        ),
        (r"\\.\pipe\canal-inventé ouvert", "#*"),
        (r"écran DISPLAY\INV40A1\5&1ab2&0&UID4353 vu", "écran #* vu"),
        (
            r"écran MONITOR\INV40A1\{4d36e96e-e325-11ce-bfc1-08002be10318}\0001, vu",
            "écran #*, vu",
        ),
        (r"ACPI\PNP0A08\INVENTE-0 et ROOT\INVENTE\0000", "#* et #*"),
        // Le nom d'un écran, le même sur tous les PC.
        (r"écran \\.\DISPLAY1 branché", r"écran \\.\DISPLAY1 branché"),
        (r#""\\\\.\\DISPLAY12" vu"#, r#""\\\\.\\DISPLAY12" vu"#),
        (r"\\.\DISPLAY2\Monitor0 : vu", r"\\.\DISPLAY2\Monitor0 : vu"),
        (r"\\.\DISPLAYsecret", "#*"),
        // `\\.\` au milieu d'un chemin cité : un dossier, pas un appareil.
        (r"C:\\.\\Dossier\\x.txt", r"C:\…"),
        // Après le préfixe : rien, un écran sans numéro, un appareil sans famille.
        (r"préfixe \\?\ seul", r"préfixe \\?\ seul"),
        (r"\\.\DISPLAY seul", "#* seul"),
        (
            r"\\.\COM3 ouvert, \\?\HID\VID_1B1C&PID_1B2D\7&1abc lu",
            "#* ouvert, 1B1C:1B2D#* lu",
        ),
        // Une famille au bout d'un autre mot n'en est pas une ; « usb#123 » est une prise.
        (r"chroot\usr\x", "<chemin>"),
        ("prise usb#123 libre", "prise usb#123 libre"),
        // Un fabricant qui n'a pas ses quatre chiffres n'est pas dit.
        (r"HID\VID_12&PID_1B2D\7&1abc", "#*"),
        (r"\\?\Volume{1234}\Dossier privé\x : lu", "#* : lu"),
    ]);
    // Le même appareil garde son code, cité ou non ; un autre en a un autre.
    let code = |t: &str| propre(t);
    assert_eq!(
        code(r"HID\VID_1B1C&PID_1B2D\7&1abc"),
        code(r"hid\\vid_1b1c&pid_1b2d\\7&1ABC")
    );
    assert_ne!(
        code(r"HID\VID_1B1C&PID_1B2D\7&1abc"),
        code(r"HID\VID_1B1C&PID_1B2D\7&1abd")
    );
    assert_ne!(
        code(r"HID\VID_1B1C&PID_1B2D\7&1abc"),
        code(r"HID\VID_1B1C&PID_1B2D\8&1abc")
    );
}

#[test]
fn un_chemin_reseau_disparait() {
    verifier(&[
        (
            r"dossier \\nas-inventé\partage\Photos de vacances\x.txt : absent",
            "dossier <réseau> : absent",
        ),
        (r"\\nas-inventé injoignable", "<réseau> injoignable"),
        (r"« \\192.0.2.7\c$ »", "« <réseau> »"),
        ("//nas-inventé/partage/x", "<réseau>"),
        ("(//nas-inventé/partage)", "(<réseau>"),
        (
            r#""\\\\nas-inventé\\partage\\a b" refusé"#,
            r#""<réseau>" refusé"#,
        ),
        (r"\\?\UNC\nas-inventé\partage\x : lu", "<réseau> : lu"),
        (r"\\wsl$\Ubuntu\home\exemple : lu", "<réseau> : lu"),
        (r"lu=\\nas-inventé\a puis", "lu=<réseau>"),
        // Sans partage derrière le serveur, la phrase reste ; `//mot/` seul n'en est pas un.
        (r"\\nas-inventé\ injoignable", r"<réseau>\ injoignable"),
        ("voir //mot/ ici", "voir //mot/ ici"),
        // Derrière un chiffre ou un mot collé, `:\\` n'est pas celui d'un lecteur.
        (r"lu 1:\\nas\partage", "lu 1:<réseau>"),
        (r"xC:\\nas\partage", "xC:<réseau>"),
    ]);
}

/// Un signe collé entre un mot et un chemin réseau ne laisse pas passer le chemin, ni plusieurs
/// points, ni un point derrière un signe qui ferme. Les séparateurs, eux, sont un chemin.
#[test]
fn un_signe_colle_ne_cache_pas_un_chemin_reseau() {
    let signes = (' '..='~').filter(|s| !s.is_alphanumeric() && !matches!(s, '/' | '\\'));
    let seuls = signes.chain(['»', '’', '–', '¿', '…']).map(|s| format!("mot{s}"));
    let suites = [
        "/?",
        "mot\\?",
        "mot …",
        "\\…",
        "mot..",
        "mot...",
        "mot ...",
        "...",
        "mot….",
        "(fin).",
        "« fin ».",
        "\"fin\".",
        "fin !…",
        "50 %",
        "50%",
        "%",
        "%%",
        "50% à 60%",
        "mot?.",
        "mot ??",
    ];
    for devant in seuls.chain(suites.map(String::from)) {
        for chemin in [
            r"\\nas-inventé\commun\x.txt",
            r"\\\\nas-inventé\\commun\\x.txt",
            "//nas-inventé/commun/x.txt",
            r"\\nas-inventé",
        ] {
            let lu = propre(&format!("{devant}{chemin}"));
            for prive in ["nas", "commun", "x.txt"] {
                assert!(!lu.contains(prive), "{devant:?} devant {chemin} : {lu}");
            }
        }
    }
    verifier(&[
        (r"mot?\\nas-inventé\partage", "mot?<réseau>"),
        (r"mot ??\\nas-inventé", "mot ??<réseau>"),
        (r"connexion...\\nas-inventé", "connexion...<réseau>"),
        (r"connexion…\\nas-inventé", "connexion…<réseau>"),
        (r"(fin).\\nas-inventé", "(fin).<réseau>"),
        (r"50%\\nas-inventé", "50%<réseau>"),
        // Le préfixe ne peut annoncer qu'un chemin réseau, même collé à un mot.
        (r"mot\\?\UNC\nas-inventé\x", "mot<réseau>"),
        (r"..\\?\UNC\nas-inventé\x", "..<réseau>"),
        // Les points d'un dossier non plus ne retiennent pas ce qui suit.
        (r"..\\dossier", "..<réseau>"),
        (r"lu .\\dossier", "lu .<réseau>"),
        // Une variable garde son nom, sa suite part.
        (r"lu %INVENTE%\dossier", r"lu %INVENTE%\…"),
        (r"lu %INVENTE%\\dossier", "lu %INVENTE%<réseau>"),
        // Les deux `?` du préfixe `\??\` retiennent le chemin, même loin dans la ligne.
        (r"voir \??\\UNC", r"voir \??\\UNC"),
        (r"voir C:\??\\x", r"voir C:\…"),
    ]);
    // Le plus long nom de variable que les règles lisent : 64 signes.
    let variable = format!("lu %{}%", "NOM_".repeat(16));
    assert_eq!(propre(&format!(r"{variable}\dossier")), format!(r"{variable}\…"));
}

/// Où s'arrête un chemin relatif, et ce qui le continue : un préfixe collé derrière ses séparateurs,
/// un dossier d'Unix, rien d'autre.
#[test]
fn un_chemin_relatif_s_arrete_ou_il_faut() {
    verifier(&[
        (r"lu a\b\??\x, vu", "lu <chemin>"),
        // Pas un préfixe : un seul séparateur devant un seul `?`, ou rien derrière.
        (r"lu a\b\?\x, vu", r"lu a\b\?\x, vu"),
        (r"lu a\b\\?x, vu", r"lu a\b\\?x, vu"),
        // `mnt` n'est une racine d'Unix que derrière un `/`.
        (r"HKCU\mnt\x puis lu", r"HKCU\<chemin> puis lu"),
        // Le `:` d'une phrase n'est pas celui d'un port.
        (r"\\nas-inventé: absent", "<réseau>: absent"),
    ]);
}

/// Ce qu'une règle retire n'en coupe jamais une autre : chaque forme d'ici laissait lire sa fin, ou
/// son début.
#[test]
fn une_donnee_n_est_jamais_coupee() {
    verifier(&[
        // Derrière `\\`, un nom à blancs, un nom connu, un lecteur, une adresse.
        (r#"lu "...\\Mon Dossier Zorglub\\plan.txt""#, "lu \"<chemin>\""),
        (r"lu \\Mon Dossier Zorglub\\plan.txt", "lu <réseau>"),
        (r"…\\Hélène Inventée, vu", "…<réseau>, vu"),
        (r"mot...\\C:\Zorglub\plan.txt : lu", r"mot...\\C:\… : lu"),
        (r"50%\\00:1A:2B:3C:4D:5E, vu", "50%<réseau>, vu"),
        (r"\\série : AB12 3456", "<réseau> : #*"),
        // Un port, une adresse IPv6, un souligné.
        (r"\\nas-inventé:8080\commun\x : lu", "<réseau> : lu"),
        (r"\\[2001:db8::77]\commun : lu", "<réseau> : lu"),
        (r"\\_nas\commun", "<réseau>"),
        (r"\\[], \\[x, \\__", r"\\[], \\[x, \\__"),
        // Le préfixe d'un appareil, puis un nom à blancs.
        (r"\\.\Zorglub Privé\x : lu", "#* : lu"),
        // Un chemin commencé au milieu d'un nom ou d'une adresse.
        (r"lu Hélène Inventée\a\b.txt, vu", "lu <nom#*>, vu"),
        (r"lu Hélène Inventée\\?\C:\a", r"lu <nom#*>C:\…"),
        (r"02:00:5E:AA:BB:CC\a\b, vu", "<adresse>, vu"),
        // Un chemin relatif entre apostrophes, derrière un tiret ou un séparateur seul.
        (r"lu 'Documents\Mes lettres\x.txt", "lu <chemin>"),
        (r"lu -Documents\Privé\x", "lu <chemin>"),
        (r"lu \Documents\Privé\x", "lu <chemin>"),
        (r"un \d ou \w, \d+ \w+", r"un \d ou \w, \d+ \w+"),
        // Le numéro qu'annonce un mot parti avec un chemin ; l'erreur derrière un dossier reste.
        (r"D:\x.txt, série : AB12 3456", r"D:\… : #*"),
        (r"D:\Série : AB12 3456", r"D:\… : #*"),
        (r"D:\Série : absent (os error 5)", r"D:\… : absent (os error 5)"),
        (r"D:\Clés\série.txt : absent", r"D:\… : absent"),
        (r"\\nas\Série : absent", "<réseau> : absent"),
        ("nas-serial.example.com : absent", "<adresse> : absent"),
        (r"D:\x.txt, série : ABCDEF", r"D:\… : #*"),
        (r"D:\x.txt (série : ABCDEF", r"D:\… : #*"),
        // Un port dans un chemin ; une adresse au bout d'un chemin qui porte déjà une marque.
        (r"D:\x vers \\nas:8080\commun : lu", r"D:\… : lu"),
        (r"a\#numéro-a1b2c3\b\00:1A:2B:3C:4D:5E", "<chemin>"),
        (r"mot\//nas:8080/commun puis", "<chemin> puis"),
        // La marque qui remplace une donnée ne finit pas le numéro annoncé devant elle.
        (r"série : AB12;fin\\a\b et c\d", "série : #*"),
        // Un nom de variable qui contient une adresse ; un nom collé à une adresse.
        (r"a%02-00-5e-aa-bb-cc50%\x", r"a%<adresse>50%\…"),
        (r"Hélène Inventée02-00-5e-aa-bb-cc", "<nom#*><adresse>"),
        // Ce qui commence juste derrière n'est pas coupé : il garde sa marque.
        (r"\\[2001:db8::7]Exemple", "<réseau><nom#*>"),
    ]);
}

/// `\\?\UNC` seul, sans serveur derrière, ne dit rien de privé : ni chemin réseau, ni appareil.
#[test]
fn un_prefixe_reseau_seul_reste() {
    for dit in [
        r"\\?\UNC",
        r"lu \\?\UNC, vu",
        r"(\\.\unc)",
        r"\??\UNC vu",
        r"\\\\?\\UNC",
    ] {
        assert_eq!(propre(dit), dit);
    }
    // Un appareil qui commence pareil, lui, devient son empreinte.
    verifier(&[(r"\\?\UNCX vu", "#* vu"), (r"\\?\UNC_x2", "#*")]);
}

#[test]
fn un_dossier_du_profil_ne_garde_que_son_nom_commun() {
    verifier(&[
        (
            r"écrit dans C:\Users\exemple\AppData\Local\Invente\log.txt",
            r"écrit dans %LOCALAPPDATA%\…",
        ),
        (
            r"C:\Users\exemple\AppData\Local\Temp\a.tmp : absent",
            r"%TEMP%\… : absent",
        ),
        (r"c:/users/EXEMPLE/appdata/roaming/x/y.json", r"%APPDATA%\…"),
        (
            r#"{"f":"C:\\Users\\exemple\\a b.txt"}"#,
            r#"{"f":"%USERPROFILE%\…"}"#,
        ),
        (r"C:\Users\exemple est absent", "%USERPROFILE% est absent"),
        (r"« C:\Users\exemple » vide", "« %USERPROFILE% » vide"),
        (r"\\?\C:\Users\exemple\x : lu", r"%USERPROFILE%\… : lu"),
        (r"\??\C:\Users\exemple\x", r"%USERPROFILE%\…"),
        // Sous un compte, des accents, une espace.
        (r"d:\comptes\HELENE INVENTEE\x", r"%USERPROFILE%\…"),
        (
            "D:\\Comptes\\He\u{301}le\u{300}ne Invente\u{301}e\\x",
            r"%USERPROFILE%\…",
        ),
        // Le profil de quelqu'un d'autre, son nom court, ceux d'Unix. Les `concat!` : le contrôle de
        // la règle n° 1 prendrait ces chemins inventés pour de vrais profils.
        (
            concat!(r"lu D:\Users", r"\Autre Nom\OneDrive\x.toml (code 2)"),
            r"lu %USERPROFILE%\…",
        ),
        (
            concat!(r"C:\Users", r"\EXEMPL~1\AppData\Local\x : lu"),
            r"%USERPROFILE%\… : lu",
        ),
        (concat!(r"C:\Users", r"\Autre"), "%USERPROFILE%"),
        (
            concat!(r"C:\Users", r"\exemple Deux\x : lu"),
            r"%USERPROFILE%\… : lu",
        ),
        (
            concat!("fichier /home", "/autre/.config/x : lu"),
            r"fichier %USERPROFILE%\… : lu",
        ),
        (concat!("/c/Users", "/autre/x"), r"/c%USERPROFILE%\…"),
        (
            concat!(r"\Device\HarddiskVolume3\Users", r"\autre\x : lu"),
            r"\Device\… : lu",
        ),
        // Plusieurs par ligne, plusieurs lignes, en fin de phrase.
        (
            r#""C:\Users\exemple\a" vers "D:\b\c" : raté"#,
            r#""%USERPROFILE%\…" vers "D:\…" : raté"#,
        ),
        (
            "C:\\Users\\exemple\\a\r\nD:\\b\\c\nfin",
            "%USERPROFILE%\\…\r\nD:\\…\nfin",
        ),
        (r"(C:\Users\exemple\a.txt).", r"(%USERPROFILE%\…"),
        // Rien sous le profil : sa barre reste seule.
        (r#""C:\Users\exemple\""#, r#""%USERPROFILE%\""#),
        // Sans barre devant, ce n'est pas un profil, mais un chemin.
        (concat!(r"dans Users", r"\autre\x"), "dans <chemin>"),
        // Le préfixe de Windows commence par sa barre.
        (r"lu ??\C:\Users\exemple", r"lu ??\%USERPROFILE%"),
        (r"lu \?\C:\Users\exemple", r"lu \?\%USERPROFILE%"),
        (r"lu \\?C:\Users\exemple", r"lu \\?%USERPROFILE%"),
        // Mal lu, séparateurs doublés ou non ; mais pas un séparateur de trop dans le nom.
        (
            r"D:\\Comptes\\H\u00e9l\u00e8ne Invent\u00e9e\\x",
            r"%USERPROFILE%\…",
        ),
        (r"D:\Comptes\H\u00e9l\ène Inventée\x", r"D:\…"),
        // Un séparateur à la place de l'espace du nom : un autre dossier.
        (r"D:\Comptes\Hélène\Inventée\x.txt", r"D:\…"),
    ]);
    // Un nom plus long qui commence pareil n'est pas le profil, mais reste un chemin.
    rien_ne_reste(
        r"D:\Comptes\Hélène Inventéevitch\x",
        &["helene", "hélène", "vitch"],
    );
}

#[test]
fn tout_autre_chemin_ne_garde_que_son_lecteur() {
    verifier(&[
        (
            r"lecture de D:\Mes docs, à moi\été.txt : refusée",
            r"lecture de D:\… : refusée",
        ),
        (
            r#"« D:\a b\c.exe » et "E:/x/y.txt" fin"#,
            r#"« D:\… » et "E:\…" fin"#,
        ),
        (r"D:\\a\\b : lu", r"D:\… : lu"),
        (r"D:\a:flux-caché : lu", r"D:\… : lu"),
        (r"D:\a\b.rs:12:5: raté", r"D:\…:12:5: raté"),
        (r"%TEMP%\Dossier privé\x (os error 5)", r"%TEMP%\… (os error 5)"),
        (
            r"%ProgramFiles(x86)%\Logiciel\x : lu",
            r"%ProgramFiles(x86)%\… : lu",
        ),
        (r"\\?\D:\x\y", r"D:\…"),
        (r"D:\a vers E:\b : raté", r"D:\… : raté"),
        (r"texte cité : \nD:\secret\x", r"texte cité : \nD:\…"),
        (r"D:\a;E:\b|fin", r"D:\…|fin"),
        (r"D:\ dossier\x : lu", r"D:\… : lu"),
        ("file:///D:/secret/x.txt", "<adresse>"),
        // Une racine seule ne dit rien ; un dossier qui commence comme `Users` n'est pas un profil.
        (r#"lecteur "D:\" plein"#, r#"lecteur "D:\" plein"#),
        (r"C:\UsersData\x", r"C:\…"),
        // Le nom d'une variable a 64 signes au plus ; `%%` et `%ab` n'en sont pas.
        (
            format!(r"%{}%\x", "ABCDEFGH".repeat(8)).as_str(),
            format!(r"%{}%\…", "ABCDEFGH".repeat(8)).as_str(),
        ),
        (
            format!(r"%{}X%\x", "ABCDEFGH".repeat(8)).as_str(),
            format!(r"%{}X%\x", "ABCDEFGH".repeat(8)).as_str(),
        ),
        (r"lu %%\x et %ab\x", r"lu %%\x et %ab\x"),
    ]);
    // Une marque imitée ne protège pas ce qui la suit.
    rien_ne_reste(r"C:\…\secret.txt %USERPROFILE%\…secret\x", &["secret"]);
}

#[test]
fn un_chemin_sans_lecteur_disparait_aussi() {
    verifier(&[
        (r"lu Documents\Privé\lettre.pdf, vide", "lu <chemin>, vide"),
        (r"..\Privé\lettre.pdf : absent", "<chemin> : absent"),
        (r#""Documents\\Privé\\lettre.pdf""#, r#""<chemin>""#),
        (r"(Documents\Impôts privés\x\y z.txt)", "(<chemin>"),
        (r"lu=a\b\c;", "lu=<chemin>;"),
        (r"~\Privé", "<chemin>"),
        ("lu ~/privé/lettre.pdf : vide", "lu <chemin> : vide"),
        ("/mnt/c/privé/x : lu", "<chemin> : lu"),
        ("lu (/mnt/d)", "lu (<chemin>"),
        // Le dernier nom s'arrête à son premier blanc (écrit dans `docs/SECURITE.md`).
        (r"Documents\a\Mon plan.txt", "<chemin> plan.txt"),
        // Un seul séparateur, rien d'un chemin, une marque.
        (r"oui\non, a\b", r"oui\non, a\b"),
        (r#"{\"x\":\"y\"}"#, r#"{\"x\":\"y\"}"#),
        (r"lu \Device\…", r"lu \Device\…"),
        (r"lu %X%\…", r"lu %X%\…"),
        (r"lu \u00e9t\u00e9 \xe9t\xe9", r"lu \u00e9t\u00e9 \xe9t\xe9"),
        ("~ 3 s, ~3 s, a ~ b, /mnt", "~ 3 s, ~3 s, a ~ b, /mnt"),
        ("dossier ~/ vide, /mnt/ seul", "dossier ~/ vide, /mnt/ seul"),
        // Collé à un mot, ce n'est pas un profil (sauf `/c/…` à la façon d'Unix).
        ("ab/home/autre/x", "ab/home/autre/x"),
        (r"/é\Users\autre\x", "<chemin>"),
        (r"lu /device/", r"lu /device/"),
    ]);
}

/// Les dossiers d'Unix où vivent les fichiers de quelqu'un : une clé USB (`/run/media/<compte>`), un
/// partage du réseau (`gvfs`, avec son serveur), un fichier provisoire, un serveur, un logiciel posé à
/// part, le dossier personnel de certains systèmes (`/var/home`).
#[test]
fn un_chemin_d_unix_disparait_sous_chaque_racine() {
    verifier(&[
        ("lu /run/media/zorglub/Vouivre/secret.txt", "lu <chemin>"),
        (
            "/run/user/1000/gvfs/smb-share:server=nas-zorglub,share=commun/Mes photos/x.jpg : absent",
            "<chemin> : absent",
        ),
        (
            "lu /run/user/1000/gvfs/sftp:host=nas-zorglub,user=vouivre/x (os error 5)",
            "lu <chemin> (os error 5)",
        ),
        ("lu \"/tmp/zorglub/lettre.txt\", vide", "lu \"<chemin>\", vide"),
        ("/srv/commun/Vouivre/x : lu", "<chemin> : lu"),
        ("(/opt/zorglub/plan.txt)", "(<chemin>"),
        (
            concat!("/var/home", "/zorglub/x: No such file"),
            "<chemin>: No such file",
        ),
        ("/media/zorglub/Vouivre : lu", "<chemin> : lu"),
        ("/root/zorglub : lu", "<chemin> : lu"),
        ("/Volumes/Vouivre/x : lu", "<chemin> : lu"),
        // Les mêmes dossiers, à leur vraie place sur un Mac.
        ("/private/var/folders/zq/zorglub/T/x : lu", "<chemin> : lu"),
        // Entre apostrophes, derrière un signe : la racine commence quand même un chemin.
        ("lu '/run/media/zorglub/x': absent", "lu '<chemin>: absent"),
        ("--dossier=/tmp/zorglub", "--dossier=<chemin>"),
        ("lu ./tmp/zorglub", "lu .<chemin>"),
    ]);
}

/// Un nom d'Unix peut contenir `:`, un guillemet, `<`, `>` ou `|` (audit n° 16, A16-1) : le chemin ne
/// s'arrête qu'à un `:` suivi d'un blanc, ou à un signe derrière lequel aucun `/` ne suit.
#[test]
fn un_chemin_d_unix_aux_signes_dans_un_nom_disparait() {
    verifier(&[
        (
            "/run/user/1000/gvfs/mtp:host=[usb:001,007]/Zorglub/x.jpg : absent",
            "<chemin> : absent",
        ),
        ("/run/media/zorglub/Capture 10:30:00 Vouivre.png", "<chemin>"),
        (
            "/run/user/1000/gvfs/sftp:host=nas-zorglub:2222,user=vouivre/x",
            "<chemin>",
        ),
        ("\"/tmp/Disque \\\"Zorglub\\\"/x\"", "\"<chemin>\""),
        ("/tmp/a | Zorglub/x", "<chemin>"),
        ("/tmp/a <Zorglub>/x : lu", "<chemin> : lu"),
        ("/tmp/<Zorglub>", "<chemin>>"),
        ("/tmp/<<Zorglub/x\" lu", "<chemin>\" lu"),
        (
            concat!("/home", "/zorglub/Capture 10:30:00 Vouivre.png"),
            r"%USERPROFILE%\…",
        ),
        (
            concat!("/Users", "/zorglub/a \"Vouivre\"/x : lu"),
            r"%USERPROFILE%\… : lu",
        ),
        ("~/Capture 10:30:00 Vouivre.png", "<chemin>"),
        // Un chemin d'Unix commencé au milieu d'un autre, derrière un signe.
        (r"a\b'/tmp/Capture 10:30:00 Vouivre.png", "<chemin>"),
        (r"a\b'~/Capture 10:30:00 Vouivre.png", "<chemin>"),
        // La panne reste.
        (
            "/tmp/x : Connection refused (os error 111)",
            "<chemin> : Connection refused (os error 111)",
        ),
        ("/tmp/zorglub: I/O error", "<chemin>: I/O error"),
        ("/tmp/zorglub:", "<chemin>:"),
        ("\"/tmp/zorglub\" : I/O error", "\"<chemin>\" : I/O error"),
        ("dossier \"/tmp/\" plein", "dossier \"<chemin>\" plein"),
    ]);
}

/// Le JSON de certains programmes écrit `\/` pour `/` : le même chemin. La règle du réseau, qui y voit
/// un serveur, peut y mettre sa marque.
#[test]
fn un_chemin_d_unix_aux_barres_echappees_disparait() {
    verifier(&[
        (
            r#"{"chemin":"\/tmp\/a <Zorglub>\/x"}"#,
            r#"{"chemin":"<réseau>"}"#,
        ),
        (r"\/tmp\/@zorglub : absent", "<réseau> : absent"),
        (r#"\/media\/zorglub\/Disque \"Vouivre\"\/x : lu"#, "<réseau> : lu"),
        (
            concat!(r"\/Users", r"\/zorglub\/Capture 10:30:00 Vouivre.png"),
            "<réseau>",
        ),
        (r"\/dev\/disk\/by-label\/Zorglub : absent", "<réseau> : absent"),
        (r"~\/Capture 10:30:00 Vouivre.png : lu", "<chemin> : lu"),
        (r"~\/@zorglub", "<chemin>"),
        (r"a\b'\/tmp\/Capture 10:30:00 Vouivre.png", "<chemin>"),
        (
            r"file:\/\/\/data\/Mon Disque\/Capture 10:30:00 Vouivre.png",
            "<adresse>",
        ),
        (r"file:\/\/\/@zorglub\/x : absent", "<adresse> : absent"),
        // Un lecteur, un serveur et un site gardent leurs règles.
        (r"file:\/\/\/C:\/a\/x.rs:12 panne", r"file:\/\/\/C:\…:12 panne"),
        (r"https:\/\/exemple.example\/a panne", "https:<réseau>"),
    ]);
}

/// Un mot qui annonce un numéro, pris dans un chemin d'Unix : rien ne dit s'il est un nom ou la phrase
/// que ce chemin a avalée. Ce qui le suit part, l'erreur aussi.
#[test]
fn derriere_un_chemin_d_unix_un_annonceur_cache_ce_qui_le_suit() {
    verifier(&[
        // L'écriture d'un lecteur dans un terminal d'Unix.
        (
            "/c/Users/exemple/x --api-key: zorgvouivresecret",
            r"/c%USERPROFILE%\…: #*",
        ),
        // Un signe ou un `«` a pu finir le nom, même si un dossier le suit.
        (
            concat!("/home", "/zorglub/a|b/key: zorgvouivresecret"),
            r"%USERPROFILE%\…: #*",
        ),
        ("https://h/a|b/key: zorgvouivresecret", "<adresse>: #*"),
        ("file:///data/a«b/key: zorgvouivresecret", "<adresse>: #*"),
        ("/media/zorglub/Clé : disque plein", "<chemin> : #*"),
        ("/tmp/x-key: permission denied", "<chemin>: #*"),
        ("~/key : refus", "<chemin> : #*"),
        ("/tmp/Série : ABC", "<chemin> : #*"),
        (
            "/media/x/Clé : valeur lue pour ce disque 4C530001234",
            "<chemin> : #*",
        ),
        (
            "/var/lib/x/product.key : contenu du fichier lu ABCD1-FGHI2-KLMN3",
            "<chemin> : #*",
        ),
        ("/tmp/x --api-key: zorgvouivresecret", "<chemin>: #*"),
        (r#"/tmp/x/{"key": "zorgvouivresecret"}"#, r##"<chemin>": "#*"}"##),
        ("/tmp/x 'serial': 'ZORGVOU'", "<chemin>: '#*'"),
        ("/tmp/x [serial : ZORGVOU", "<chemin> : #*"),
        (r"Documents\x\Clé : disque plein", "<chemin> : #*"),
    ]);
}

/// La même chose sous le profil, derrière une adresse, un serveur ou un lecteur : la phrase se cache,
/// et l'erreur derrière le nom lui-même se lit.
#[test]
fn derriere_un_dossier_d_unix_sous_un_autre_nom_le_secret_part() {
    verifier(&[
        ("file:///data/x --api-key: zorgvouivresecret", "<adresse>: #*"),
        (
            r#"file:///data/x/{"key": "zorgvouivresecret"}"#,
            r##"<adresse>": "#*"}"##,
        ),
        (
            concat!("/home", r#"/zorglub/x/{"key": "zorgvouivresecret"}"#),
            r##"%USERPROFILE%\…": "#*"}"##,
        ),
        (
            concat!("/home", "/_zorglub/x --api-key: zorgvouivresecret"),
            r"%USERPROFILE%\…: #*",
        ),
        (
            concat!("/home", "/zorglub/x --api-key: zorgvouivresecret"),
            r"%USERPROFILE%\…: #*",
        ),
        (
            concat!("/home", "/_zorglub/x puis y/api-key: zorgvouivresecret"),
            r"%USERPROFILE%\…: #*",
        ),
        (
            concat!("/home", "/_zorglub/x;fin,api-key: zorgvouivresecret"),
            r"%USERPROFILE%\…: #*",
        ),
        (
            "//run/user/1000/gvfs/mtp:host=[usb:001,007]/x --api-key: zorgvouivresecret",
            "<réseau>: #*",
        ),
        (r"\/mnt\/_zorglub\/x --api-key: zorgvouivresecret", "<réseau>: #*"),
        (
            concat!("///Users", "/_zorglub/x --api-key: zorgvouivresecret"),
            r"%USERPROFILE%\…: #*",
        ),
        (
            "http://home/_zorglub/x --api-key: zorgvouivresecret",
            "<adresse>: #*",
        ),
        (
            "https://h/home/_zorglub/x --api-key: zorgvouivresecret",
            "<adresse>: #*",
        ),
        (
            "http://dev/disk/by-label/x --api-key: zorgvouivresecret",
            "<adresse>: #*",
        ),
        (
            concat!("zorglub@nas:/home", "/_zorglub/x --api-key: zorgvouivresecret"),
            "<adresse>:%USERPROFILE%\\…: #*",
        ),
        // Le nom lui-même, sous le profil ou dans une adresse : l'erreur se lit.
        (
            concat!("/home", "/zorglub/Clé : disque plein"),
            r"%USERPROFILE%\… : disque plein",
        ),
        (
            concat!("/home", "/_zorglub/.ssh/id-key : refus"),
            r"%USERPROFILE%\… : refus",
        ),
        (
            concat!("/home", "/_zorglub/Mon Dossier/Clé : disque plein"),
            r"%USERPROFILE%\… : #*",
        ),
        ("file:///data/Clé : disque plein", "<adresse> : disque plein"),
        ("file:///data/usb-serial 1000 : zorgvou", "<adresse>"),
        (
            r"C:\x.txt vers /run/user/1000/gvfs/mtp:host=[usb:001,007]/x --api-key: zorgvouivresecret",
            r"C:\…: #*",
        ),
        ("file:///data/x:serial: a b c zorgvou1234", "<adresse>: #*"),
        (r"file:\/\/\/data:serial: a b c zorgvou1234", "<adresse>: #*"),
        (r"\/tmp\/key : refus", "<réseau> : refus"),
    ]);
}

/// Un chemin de Windows écrit avec des `/`, tout ou en partie, garde ses règles : un `:` suivi d'un
/// chiffre y est un numéro de ligne.
#[test]
fn un_chemin_de_windows_aux_barres_d_unix_garde_ses_regles() {
    verifier(&[
        (r"src\app/run/mod.rs:12:5 erreur", "<chemin>:12:5 erreur"),
        (r"C:\Mes docs/tmp/x:12 panne", r"C:\…:12 panne"),
        ("%APPDATA%/var/x:12:30 panne", r"%APPDATA%\…:12:30 panne"),
        (r"%APPDATA%\a/var/x:12:30 panne", r"%APPDATA%\…:12:30 panne"),
        (r"\Users\zorglub\x:12 panne", r"%USERPROFILE%\…:12 panne"),
        ("//nas/partage/x:12 panne", "<réseau>:12 panne"),
        // Un pourcentage n'est pas une variable.
        ("100%/tmp/x <Zorglub>/y", "100%<chemin>"),
        ("a%, 100%/tmp/x <Zorglub>/y", "a%, 100%<chemin>"),
    ]);
}

/// L'erreur derrière un nom de Windows ou du réseau qui finit par un mot annonceur se lit encore, même
/// écrit avec les barres d'Unix ou sous un partage caché.
#[test]
fn l_erreur_derriere_un_nom_de_windows_aux_barres_d_unix_se_lit() {
    verifier(&[
        (
            "lu C:/Users/exemple/Mon Dossier/Clé : disque plein",
            r"lu %USERPROFILE%\… : disque plein",
        ),
        // Sans lecteur, un profil écrit avec les barres de Windows en reste un.
        (
            r"\Users\exemple\Mon Dossier\Clé : disque plein",
            r"%USERPROFILE%\… : disque plein",
        ),
        (
            "%APPDATA%/Mon Dossier/Clé : disque plein",
            r"%APPDATA%\… : disque plein",
        ),
        (
            "%APPDATA%/var/Mon Dossier/Clé : disque plein",
            r"%APPDATA%\… : disque plein",
        ),
        (
            "//nas/C$/Users/exemple/Mon Dossier/Clé : disque plein",
            "<réseau> : disque plein",
        ),
        (
            "file:///C:/Users/exemple/my%20key : disque plein",
            "<adresse> : disque plein",
        ),
        (
            "file:///c%3A/Users/exemple/my%20key : disque plein",
            "<adresse> : disque plein",
        ),
    ]);
}

/// La plus longue variable reconnue l'est encore devant une racine d'Unix.
#[test]
fn une_longue_variable_devant_une_racine_garde_ses_regles() {
    let nom = "Z".repeat(64);
    assert_eq!(
        propre(&format!("%{nom}%/var/x:12:30 panne")),
        format!(r"%{nom}%\…:12:30 panne")
    );
}

/// Un dossier connu, de Windows ou du réseau, garde ses règles lui aussi.
#[test]
fn un_dossier_connu_de_windows_garde_ses_regles() {
    use journal_commun_coeur::Caches;
    use journal_commun_coeur::nettoyage::DossierDuProfil;
    let mut c = Caches::default();
    c.dossier(r"C:\Comptes\zorglub", DossierDuProfil::Profil);
    c.dossier("//nas/zorglub", DossierDuProfil::Itinerant);
    c.dossier("/foyer/zorglub", DossierDuProfil::Local);
    for (dit, attendu) in [
        (r"C:\Comptes\zorglub\x:12 panne", r"%USERPROFILE%\…:12 panne"),
        ("C:/Comptes/zorglub/x:12 panne", r"%USERPROFILE%\…:12 panne"),
        ("//nas/zorglub/x:12 panne", "<réseau>:12 panne"),
        ("/foyer/zorglub/x:12 Vouivre : lu", r"%LOCALAPPDATA%\… : lu"),
        (r"\/foyer\/zorglub\/x:12 Vouivre : lu", "<réseau> : lu"),
    ] {
        let lu = journal_commun_coeur::nettoyer(dit, &c, &super::sel());
        assert_eq!(lu.texte(), attendu, "{dit:?}");
    }
}

/// L'adresse d'un fichier d'Unix part entière, sous n'importe quel dossier ; celle d'un fichier de
/// Windows ou d'un serveur s'arrête comme une adresse Web.
#[test]
fn l_adresse_d_un_fichier_d_unix_disparait() {
    verifier(&[
        ("file:///data/Mon Disque/x : absent", "<adresse> : absent"),
        ("file:///System/a <Zorglub>/x", "<adresse>"),
        ("file:///@zorglub/Mon Disque/x", "<adresse>"),
        ("trash:///Mon Disque Zorglub, x : absent", "<adresse> : absent"),
        ("\"file:///data/Zorglub\", vide", "\"<adresse>\", vide"),
        ("file:///C:/a/x.rs:12 panne", "<adresse> panne"),
        ("file:///c%3A/a/x.rs panne", "<adresse> panne"),
        ("file:////nas/a/x panne", "<adresse> panne"),
        ("file:/// panne", "<adresse> panne"),
        ("https://exemple.example/a panne", "<adresse> panne"),
    ]);
}

/// Un dossier du profil donné par le logiciel, à la façon d'Unix : sa suite part entière aussi.
#[test]
fn un_profil_d_unix_connu_disparait_entier() {
    use journal_commun_coeur::Caches;
    use journal_commun_coeur::nettoyage::DossierDuProfil;
    let mut c = Caches::default();
    c.dossier("/comptes/zorglub", DossierDuProfil::Profil);
    for (dit, attendu) in [
        (
            "lu /comptes/zorglub/Capture 10:30:00 Vouivre.png : absent",
            r"lu %USERPROFILE%\… : absent",
        ),
        (
            "lu /comptes/zorglub/a \"Vouivre\"/x : absent",
            r"lu %USERPROFILE%\… : absent",
        ),
        ("\"/comptes/zorglub\", vide", "\"%USERPROFILE%\", vide"),
    ] {
        let lu = journal_commun_coeur::nettoyer(dit, &c, &super::sel());
        assert_eq!(lu.texte(), attendu, "{dit:?}");
    }
}

/// Le premier nom sous une racine peut commencer par n'importe quel signe (audit n° 16, A16-2).
#[test]
fn un_chemin_d_unix_au_nom_qui_commence_par_un_signe_disparait() {
    verifier(&[
        ("/tmp/[Zorglub]/x", "<chemin>"),
        ("/srv/(Zorglub)/x : lu", "<chemin> : lu"),
        ("/opt/@zorglub/x", "<chemin>"),
        ("/tmp/#zorglub/x", "<chemin>"),
        ("/tmp/'Zorglub'/x", "<chemin>"),
        (concat!("/home", "/_zorglub/x"), r"%USERPROFILE%\…"),
        ("/home/.ecryptfs/zorglub/x", r"%USERPROFILE%\…"),
        ("/home/[zorglub]", "%USERPROFILE%"),
        ("~/[Zorglub]/x", "<chemin>"),
        ("'~/Zorglub'", "'<chemin>"),
        // Plusieurs signes, dont un de fin, avant la première lettre du dernier nom.
        ("/tmp/(»Zorglub", "<chemin>"),
    ]);
}

/// Sous `/dev` et `/etc`, ce qui porte le nom ou le numéro d'un disque, d'un appareil ou d'un réseau
/// (audit n° 16, A16-3).
#[test]
fn les_noms_des_disques_et_des_reseaux_d_unix_disparaissent() {
    verifier(&[
        ("/dev/disk/by-label/Zorglub : absent", "<chemin> : absent"),
        ("/dev/disk/by-id/usb-Zorglub_ZB12-0:0", "<chemin>"),
        ("/dev//disk/by-label/Zorglub", "<chemin>"),
        ("/dev/mapper/zorglub-home : absent", "<chemin> : absent"),
        ("/dev/serial/by-id/usb-Zorglub_ZB12", "<chemin>"),
        ("/dev/v4l/by-id/usb-Zorglub_ZB12", "<chemin>"),
        ("/dev/snd/by-id/usb-Zorglub_ZB12", "<chemin>"),
        ("/dev/input/by-id/usb-Zorglub_ZB12-kbd refusé", "<chemin>"),
        (
            "/etc/NetworkManager/system-connections/Zorglub.nmconnection : refusé",
            "<chemin> : refusé",
        ),
    ]);
}

/// Écrits avec des `\`, les mêmes dossiers sont ceux d'un chemin de Windows : un `:` et un chiffre y
/// finissent le chemin.
#[test]
fn une_racine_ecrite_a_l_envers_garde_les_regles_de_windows() {
    verifier(&[(r"\tmp\zorglub:12 absent", "<chemin>:12 absent")]);
}

/// Derrière un retour à la ligne écrit en toutes lettres (une erreur citée par Rust), une racine
/// d'Unix commence un chemin, comme `/home`.
#[test]
fn un_chemin_d_unix_derriere_un_retour_cite_disparait() {
    verifier(&[
        (r"absent\n/tmp/zorglub/x", r"absent\n<chemin>"),
        (r"absent\r/tmp/zorglub/x", r"absent\r<chemin>"),
        (r"absent\t/tmp/zorglub/x", r"absent\t<chemin>"),
        (r"absent\r\n/mnt/zorglub/x : lu", r"absent\r\n<chemin> : lu"),
    ]);
}

/// Des barres doublées après la racine, ou plus loin : le même chemin.
#[test]
fn un_chemin_d_unix_aux_barres_doublees_disparait() {
    verifier(&[
        ("lu /tmp//zorglub/x", "lu <chemin>"),
        ("lu /mnt///zorglub : lu", "lu <chemin> : lu"),
        ("/run/media//zorglub/x : lu", "<chemin> : lu"),
        ("/tmp/zorglub//x : lu", "<chemin> : lu"),
    ]);
    assert_eq!(propre("dossier /tmp// vide"), "dossier /tmp// vide");
}

/// Ce qui aide à comprendre une panne, et ne mène à personne, reste : une racine seule, un autre
/// dossier du système, un mot qui commence pareil, une option de Windows, un mot collé devant.
#[test]
fn les_autres_dossiers_d_unix_restent() {
    for ligne in [
        "/run, /tmp/ et /var : pleins",
        "/dev/input/event3 refusé, /dev/uinput absent",
        "/proc/cpuinfo, /sys/class/power_supply/BAT0/capacity",
        "/usr/lib/x86_64-linux-gnu/libinventee.so.1 absent, /etc/os-release lu",
        "/variable/x, /options/y, /runtime/z, /tmpfs/a",
        "schtasks /run /tn, start/run/stop, src/var/x",
        // Une racine derrière un mot, sans `/` devant elle, n'en est pas une.
        "var/run/x.pid absent",
        "mot//tmp/zorglub/x absent",
        "1/2, 10/tmp, /api/v1/run/x, erreur/tmp/zorglub",
        "/dev/disk0s1, /dev/disk plein, /devdisk/x, /dev/input/mice",
        "/etc/hosts, /etcnetworkmanager/x",
    ] {
        assert_eq!(propre(ligne), ligne);
    }
}

/// Une erreur citée sur plusieurs lignes : `\n` n'y sépare pas des dossiers, sauf dans un vrai chemin.
#[test]
fn une_erreur_sur_plusieurs_lignes_reste_entiere() {
    for ligne in [
        r#"Err("fichier absent\nle service est arrêté\nessayer plus tard")"#,
        r"un\r\ndeux\r\ntrois\tquatre\tcinq\0six\0sept",
        r"un\n\ndeux\n\ntrois",
    ] {
        assert_eq!(propre(ligne), ligne);
    }
    verifier(&[
        (r"lu prive\nom\fichier.txt", "lu <chemin>"),
        (r"lu prive\\nom\\truc.txt", "lu <chemin>"),
        (r"lu prive\\nom\truc\reste.txt", "lu <chemin>"),
        (
            r"absent\nle dossier a\b\c est vide",
            r"absent\nle dossier <chemin> est vide",
        ),
        // Un vrai chemin, plus loin dans la phrase.
        (r"lu Mes\nouveaux\documents privés\x.txt", "lu <chemin>"),
    ]);
}

#[test]
fn une_cle_du_registre_garde_sa_ruche() {
    verifier(&[
        (
            r"lu HKCU\Software\Invente\Privé : absent",
            r"lu HKCU\<chemin> : absent",
        ),
        (r"HKLM\\SYSTEM\\Privé", r"HKLM\<chemin>"),
        (
            r"hkey_current_user\Software\Nom Privé\x",
            r"hkey_current_user\<chemin>",
        ),
        (r"HKCU:\Software\Privé", r"HKCU:\<chemin>"),
        (r"HKCU\nom", r"HKCU\<chemin>"),
        (r"HKCU, HKLM\ et HKCUX\a", r"HKCU, HKLM\ et HKCUX\a"),
        // Derrière un séparateur, ce n'est pas une ruche, mais reste un chemin.
        (r"/HKCU\Software\Invente", "<chemin>"),
    ]);
}

#[test]
fn plusieurs_appareils_sur_une_ligne() {
    let lu = propre(r"HID\VID_1B1C&PID_0001\7&aa11 HID\VID_1B1C&PID_0002\7&bb22");
    assert_eq!(sans_codes(&lu), "1B1C:0001#* 1B1C:0002#*");
}

/// Un appareil nommé dans un chemin ne coupe pas ce chemin : sa suite part aussi.
#[test]
fn un_appareil_dans_un_chemin_ne_le_coupe_pas() {
    for dit in [
        r"D:\essai\hid#vid_1b1c#8&2e Dossier Secret\lettre.txt",
        r"\\serveur\partage\usb#vid_1b1c#serie Dossier Secret\lettre.txt",
        "https://exemple.example/usb#vid_1b1c#serie,Secret",
        "D:/essai/0123456789ab Dossier Secret/lettre.txt",
    ] {
        rien_ne_reste(dit, &["secret", "lettre"]);
    }
}

/// Un dossier donné sans lecteur, écrit avec des lettres échappées, est caché aussi.
#[test]
fn un_dossier_sans_lecteur_mal_lu_est_cache() {
    use journal_commun_coeur::Caches;
    use journal_commun_coeur::nettoyage::DossierDuProfil;
    let mut c = Caches::default();
    c.dossier(r"\Données\Privé", DossierDuProfil::Profil);
    let lu = journal_commun_coeur::nettoyer(r"lu \Donn\u00e9es\Priv\u00e9\a.txt", &c, &super::sel());
    assert_eq!(lu.texte(), r"lu %USERPROFILE%\…");
}

/// Un dossier du profil écrit sans ses séparateurs n'est pas ce dossier.
#[test]
fn un_dossier_sans_ses_separateurs_n_est_pas_le_profil() {
    for x in [r"lu C:Usersexemple\x", "lu D:ComptesHélène Inventée"] {
        let lu = propre(x);
        assert!(!lu.contains("%USERPROFILE%"), "{x:?} → {lu:?}");
    }
}

/// Un nom de dossier peut contenir tout blanc de la ligne, pas seulement l'espace : le chemin
/// part entier.
#[test]
fn un_chemin_aux_blancs_d_unicode_disparait() {
    verifier(&[
        ("lu Documents\\Mon\u{a0}dossier\\lettre.pdf", "lu <chemin>"),
        ("lu Documents\\Mon\u{2007}dossier\\lettre.pdf", "lu <chemin>"),
        ("lu HKCU\\Software\\Mon\u{3000}logiciel\\x", "lu HKCU\\<chemin>"),
        ("lu ~\\Mon\u{202f}dossier\\x", "lu <chemin>"),
    ]);
}

/// Une lettre seule et `:` devant une racine d'Unix se lisent comme un lecteur de Windows, dont les
/// règles arrêtent le chemin plus tôt (`docs/SECURITE.md`).
#[test]
fn ce_qui_se_lit_encore_derriere_une_lettre_et_deux_points() {
    verifier(&[
        (
            concat!("-v /data/a:/home", "/zorglub/x 10:30:00 Vouivre"),
            r"-v /data/%USERPROFILE%\…:30:00 Vouivre",
        ),
        ("a:/tmp/x <Zorglub>/y", r"a:\… <Zorglub>/y"),
    ]);
}

/// Ce qui se lit encore d'un chemin de Windows (`docs/SECURITE.md`, « Ce qui n'est pas couvert »).
#[test]
fn ce_qui_se_lit_encore_d_un_chemin_de_windows() {
    verifier(&[
        (r"zorglub\x absent", r"zorglub\x absent"),
        (r"zorglub\notes\travail absent", r"zorglub\notes\travail absent"),
        (r"Documents\x\Mon zorglub.txt", "<chemin> zorglub.txt"),
        (r"Documents\x\Plan,zorglub.txt", "<chemin>,zorglub.txt"),
        (r"HKCU\Software\Zorg,lub", r"HKCU\<chemin>,lub"),
        ("D:\\Zorg\tlub\\x absent", "D:\\…\tlub\\x absent"),
    ]);
}

/// Ce qui se lit encore d'un chemin d'Unix, forme par forme : la liste de `docs/SECURITE.md` (« Ce qui
/// n'est pas couvert ») et de `journal/LISEZ-MOI.md`. Une forme qui change ici se change là-bas.
#[test]
fn ce_qui_se_lit_encore_d_un_chemin_d_unix() {
    verifier(&[
        // Aucune racine connue, ou collée à un mot : le chemin entier se lit.
        ("~zorglub/x absent", "~zorglub/x absent"),
        ("$HOME/Zorglub/x absent", "$HOME/Zorglub/x absent"),
        ("${HOME}/Zorglub/x absent", "${HOME}/Zorglub/x absent"),
        ("$(HOME)/Zorglub/x absent", "$(HOME)/Zorglub/x absent"),
        ("%h/Zorglub/x absent", "%h/Zorglub/x absent"),
        (
            "$XDG_RUNTIME_DIR/Zorglub absent",
            "$XDG_RUNTIME_DIR/Zorglub absent",
        ),
        ("Documents/Zorglub/plan.txt lu", "Documents/Zorglub/plan.txt lu"),
        ("../Zorglub/plan.txt lu", "../Zorglub/plan.txt lu"),
        ("./~/zorglub lu", "./~/zorglub lu"),
        ("/zorglub/x absent", "/zorglub/x absent"),
        ("/etc/zorglub/x absent", "/etc/zorglub/x absent"),
        ("/dev/zorglub absent", "/dev/zorglub absent"),
        (
            concat!("/usr/home", "/zorglub/x absent"),
            concat!("/usr/home", "/zorglub/x absent"),
        ),
        (
            concat!("/System/Volumes/Data/Users", "/zorglub/x absent"),
            concat!("/System/Volumes/Data/Users", "/zorglub/x absent"),
        ),
        // Le nom d'un disque, d'un appareil ou d'un réseau, hors des racines.
        ("/dev/vg-zorglub/racine absent", "/dev/vg-zorglub/racine absent"),
        ("/dev/cu.Zorglub absent", "/dev/cu.Zorglub absent"),
        (
            "/etc/wireguard/zorglub.conf absent",
            "/etc/wireguard/zorglub.conf absent",
        ),
        (
            "/etc/wpa_supplicant/zorglub.conf absent",
            "/etc/wpa_supplicant/zorglub.conf absent",
        ),
        (
            "/etc/cups/ppd/Zorglub.ppd absent",
            "/etc/cups/ppd/Zorglub.ppd absent",
        ),
        // Aucun `/`.
        (
            "run-media-zorglub-Vouivre.mount absent",
            "run-media-zorglub-Vouivre.mount absent",
        ),
        (
            r"dev-disk-by\x2dlabel-Zorglub.device absent",
            r"dev-disk-by\x2dlabel-Zorglub.device absent",
        ),
        (
            "Macintosh HD:Users:zorglub:x absent",
            "Macintosh HD:Users:zorglub:x absent",
        ),
        (
            "mtp:host=Telephone_de_Zorglub absent",
            "mtp:host=Telephone_de_Zorglub absent",
        ),
        (concat!("-I/home", "/zorglub/x"), concat!("-I/home", "/zorglub/x")),
        ("-L/tmp/zorglub/x", "-L/tmp/zorglub/x"),
        (
            concat!("[32m/home", "/zorglub/x"),
            concat!("[32m/home", "/zorglub/x"),
        ),
        ("mot/home/zorglub/x absent", "mot/home/zorglub/x absent"),
        ("mot//tmp/zorglub/x absent", "mot//tmp/zorglub/x absent"),
        (
            concat!("%2Fhome", "%2Fzorglub%2Fx absent"),
            concat!("%2Fhome", "%2Fzorglub%2Fx absent"),
        ),
        ("/tmp/ zorglub/x absent", "/tmp/ zorglub/x absent"),
        ("/home/ zorglub/x absent", "/home/ zorglub/x absent"),
        (r"'~\zorglub' absent", r"'~\zorglub' absent"),
    ]);
}

/// Un nom de plus de 1 024 signes n'est pas relu : la valeur derrière lui se cache.
#[test]
fn derriere_un_nom_trop_long_pour_etre_relu_la_valeur_part() {
    let ligne = |k| format!(r"lu \\nas\{} b\Clé : disque plein", "a".repeat(k));
    let devant = r"\\nas\ b\".len();
    verifier(&[
        (&ligne(1024 - devant), "lu <réseau> : disque plein"),
        (&ligne(1025 - devant), "lu <réseau> : #*"),
    ]);
}

/// Un chemin d'Unix pris dans un chemin sans lecteur garde sa propre fin, même quand son début est trop
/// loin pour être relu (`RELUES`, 1 024 lettres).
#[test]
fn un_chemin_d_unix_trop_long_pour_etre_relu_garde_sa_fin() {
    let ligne = |k| format!(r#"'x\y\z@/tmp/{} "Zorglub"/y : refus"#, "n".repeat(k));
    verifier(&[
        (&ligne(10), "<chemin> : refus"),
        (&ligne(1100), "<chemin> : refus"),
    ]);
}

/// La fin qui se lit encore d'un chemin d'Unix ou de son adresse, forme par forme (la même liste).
#[test]
fn la_fin_qui_se_lit_encore_d_un_chemin_d_unix() {
    verifier(&[
        // Une adresse s'arrête à un blanc.
        (
            "file://localhost/run/media/zorglub/Mon Disque/x absent",
            "<adresse> Disque/x absent",
        ),
        ("file:///run/media/zorglub/Mon Disque/x absent", "<adresse>"),
        // Ce qui finit la phrase, dans un nom.
        ("/tmp/Projet: Zorglub/x absent", "<chemin>: Zorglub/x absent"),
        ("/tmp/a (os error Zorglub)/x", "<chemin> (os error Zorglub)/x"),
        ("/tmp/a\tZorglub/x", "<chemin>\tZorglub/x"),
        // Un signe de fin dans le dernier nom.
        ("/tmp/Disque \"Zorglub\"", "<chemin> \"Zorglub\""),
        ("/tmp/a<Zorglub", "<chemin><Zorglub"),
        ("/tmp/a|Zorglub", "<chemin>|Zorglub"),
        ("/tmp/» Zorglub", "<chemin>» Zorglub"),
        // Les règles de Windows : un `:` et un chiffre, un signe.
        (r"\tmp\a:30 Zorglub", "<chemin>:30 Zorglub"),
        (r"\tmp\a\Mon Zorglub.txt", "<chemin> Zorglub.txt"),
        (r"\tmp\a <Zorglub>\x", r"<chemin> <Zorglub>\x"),
        ("//usr/share/x 10:30:00 Zorglub", "<réseau>:30:00 Zorglub"),
        (r"a\b/tmp/x 10:30:00 Zorglub", "<chemin>:30:00 Zorglub"),
        ("%TEMP%/var/x 10:30:00 Zorglub", r"%TEMP%\…:30:00 Zorglub"),
        // Derrière « S/N » ou « série », seul ce qui est entre parenthèses ou crochets est le numéro.
        ("S/N (usb) : ZORGLUB4C53", "S/N (#*) : ZORGLUB4C53"),
        ("/tmp/x api-key S/N (usb) : ZORGLUB4C53", "<chemin> : ZORGLUB4C53"),
        // Collé à un signe derrière un autre mot annonceur, « S/N » ne coupe pas : tout part.
        (
            concat!("/home", "/_zorglub \"api-key\" (S/N [usb]) : ZORGLUB4C53"),
            r"%USERPROFILE%\…",
        ),
        // « n° » collé à un dossier n'annonce rien.
        (
            concat!(r"/home", r"/_zorglub | n°/x.txt\/Mon Disque: zorgvou12"),
            r"%USERPROFILE%\…: zorgvou12",
        ),
        // Un `:` dans un dossier d'avant ne finit pas le nom : l'annonceur y est encore.
        (
            concat!("/home", "/_zorglub/src/a.rs:12:5/api-key: zorgvouivresecret"),
            r"%USERPROFILE%\…: zorgvouivresecret",
        ),
        (
            concat!("/home", "/_zorglub/x::module/key: zorgvouivresecret"),
            r"%USERPROFILE%\…: zorgvouivresecret",
        ),
        // Ce que le chemin emporte avec lui.
        (
            concat!(
                r#"{"chemin":"/home"#,
                r#"/zorglub/x","erreur":"lecture/écriture refusée"}"#
            ),
            r#"{"chemin":"%USERPROFILE%\…"}"#,
        ),
        (r"C:\Mes docs (a)/tmp/x:12 panne", r"C:\…"),
        ("GET /run/status 404", "GET <chemin>"),
        ("/tmp/x.rs:12:5: panne", "<chemin>: panne"),
        ("/tmp/x.rs:12:5 panne", "<chemin>"),
        ("/tmp/a :panne", "<chemin>"),
    ]);
}

/// L'adresse d'un fichier sous le profil, écrite `\/`, déjà nettoyée : la nettoyer encore ne change
/// rien.
#[test]
fn l_adresse_echappee_d_un_profil_se_nettoie_une_fois() {
    let une = propre(r"file:\/\/\/D:\/Users\/exemple\/x:12 panne");
    assert_eq!(une, r"file:\/\/\/%USERPROFILE%\…:12 panne");
    assert_eq!(propre(&une), une);
}
