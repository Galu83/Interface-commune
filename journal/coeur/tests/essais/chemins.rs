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
    ]);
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
            "fichier /home/autre/.config/x : lu",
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
        // Un seul séparateur, rien d'un chemin, une marque.
        (r"oui\non, a\b", r"oui\non, a\b"),
        (r#"{\"x\":\"y\"}"#, r#"{\"x\":\"y\"}"#),
        (r"lu \Device\…", r"lu \Device\…"),
        (r"lu %X%\…", r"lu %X%\…"),
        (r"lu \u00e9t\u00e9 \xe9t\xe9", r"lu \u00e9t\u00e9 \xe9t\xe9"),
        ("~ 3 s, ~3 s, a ~ b, /mnt", "~ 3 s, ~3 s, a ~ b, /mnt"),
    ]);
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
