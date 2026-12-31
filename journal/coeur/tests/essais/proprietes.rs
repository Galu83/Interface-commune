//! Des messages tirés au hasard : rien de ce qui devait disparaître ne survit, nettoyer deux
//! fois ne change plus rien (hors de `ce_qui_change_encore_au_second_nettoyage`, `numeros.rs`), aucun
//! message ne fait planter.

use std::collections::BTreeSet;

use journal_commun_coeur::nettoyage::{ANNONCEURS, Annonceur, Colle, MESSAGE_MAX, plantage, sans_citations};
use journal_commun_coeur::rapport::Windows;
use journal_commun_coeur::{Rapport, Sel, borner, nettoyer};
use proptest::prelude::*;

use super::{caches, propre, sans_codes, sel};

/// Pour chaque règle du nettoyage (`src/nettoyage.rs`), son module, et des morceaux du générateur
/// qui, mis bout à bout, la font jouer. Une règle neuve sans sa ligne ici n'est pas tirée au
/// hasard : `chaque_regle_est_tiree` le dit.
const DECLENCHEURS: [(&str, &[&str]); 6] = [
    ("appareils", &[r"\\?\", "hid", "#", "vid_1b1c"]),
    ("reseau", &[r"\\", "serveur", r"\", "partage"]),
    ("chemins", &[r"C:\", "users", r"\", "autre"]),
    ("adresses", &["192.0.2.1"]),
    ("numeros", &["serial", "=", "a1b2c3"]),
    ("noms", &["Exemple"]),
];

/// D'autres morceaux, que les règles reconnaissent en partie.
const MOTS: [&str; 48] = [
    "exemple",
    "POSTE",
    "poste-invente",
    "helene",
    "exempl~1",
    "nom",
    "adresse",
    "a",
    "x",
    "n",
    "0",
    "12",
    "f0",
    "abcd",
    "0123456789ab",
    "com",
    "local",
    "www.",
    "http",
    "home",
    "/home/",
    "/tmp/",
    "/run/media/",
    "/dev/disk/",
    "/etc/NetworkManager/",
    "~/",
    r"\/tmp\/",
    "file:///",
    "var",
    "opt",
    "dev",
    "disk",
    " : ",
    "device",
    "unc",
    "usb",
    "pid_0a51",
    "série",
    "sn",
    "s/n",
    "number",
    "s-1",
    "-5",
    "fe80::1",
    "02:00:00:aa:bb:cc",
    "?",
    "\u{FFFD}",
    "\u{FE0F}",
];

/// De quoi composer des messages pièges : des morceaux que les règles reconnaissent, en entier ou
/// en partie, collés de toutes les façons.
fn piege() -> impl Strategy<Value = String> {
    let signes = prop::sample::select(vec![
        r"\\", r"\", "/", "//", "?", ".", "…", ":", "::", "://", "@", "#", "%", "<", ">", "-", "_", "'",
        "\"", "`", " ", "\n", "\t", ",", ";", "=", "~", "(", ")", "é", "e\u{301}", "\u{200B}", "\u{7}", "😀",
        "İ", "ß",
    ]);
    let declencheurs = DECLENCHEURS
        .iter()
        .flat_map(|(_, morceaux)| morceaux.iter().copied());
    let mots = prop::sample::select(declencheurs.chain(MOTS).collect::<Vec<_>>());
    let marques = prop::sample::select(vec![
        "<adresse>",
        "<réseau>",
        "<nom#",
        "<nom#a1b2c3>",
        "#a1b2c3",
        "#numéro-",
        "#numéro-a1b2c3",
        "%USERPROFILE%",
        "%LOCALAPPDATA%",
        r"\…",
        r"C:\…",
        r"C:\",
        "C:/",
        r"\\?\",
        r"\??\",
        r"C:\Users\",
        r"C:\Users\exemple",
        "(os error 5)",
        "%X%",
    ]);
    prop::collection::vec(prop_oneof![signes, mots, marques], 0..14).prop_map(|m| m.concat())
}

/// Le morceau tiré derrière un blanc est-il le nom d'une option qui annonce un secret (`-key`, `-x-cle`) ?
/// Ces trois mots sont les seuls que le tirage peut écrire : il n'a ni « i », ni « n », ni « s ».
fn le_nom_d_une_option(entre: &str, morceau: &str) -> bool {
    let nom = morceau.to_lowercase();
    entre.ends_with(char::is_whitespace)
        && nom.starts_with('-')
        && ["key", "cle", "pwd"].iter().any(|mot| nom.contains(mot))
}

/// Les blancs d'Unicode qui ne finissent pas la ligne (la tabulation d'abord).
const BLANCS: [char; 17] = [
    '\t', ' ', '\u{a0}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}',
    '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{202f}', '\u{205f}', '\u{3000}',
];

/// Une suite de blancs mêlés, de la longueur demandée.
fn blancs(combien: std::ops::Range<usize>) -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(BLANCS.to_vec()), combien).prop_map(String::from_iter)
}

/// Une lettre ou un chiffre d'une valeur annoncée. Sans `c`, `i`, `k`, `n`, `s` : ils
/// écriraient un autre mot annonceur (« sn », « clé »…) ou un mot qui le prolonge (« id »), dont
/// le champ serait à lui.
const LETTRE_DE_VALEUR: &str = "[0-9ABD-HJLMO-RT-Zabd-hjlmo-rt-zéàüΩж]";

/// Les signes d'une valeur annoncée : tous, sauf ceux qui finissent le champ (`;`, `|`, la fin de
/// la ligne), ceux des chemins (`\`, `/`), `@` (un courriel) et `(` (une enveloppe de Rust).
const SIGNES_DE_VALEUR: &str = "-_+*#,.:=!?)[]{}<>'%&~^°€$\"«»–—…";

/// Une valeur tirée au hasard : lettres, chiffres, blancs de la ligne et signes mêlés ; une lettre
/// ou un chiffre au début et à la fin (les blancs et les signes d'avant la valeur restent).
fn valeur_au_hasard() -> impl Strategy<Value = String> {
    let signe = prop::sample::select(SIGNES_DE_VALEUR.chars().collect::<Vec<_>>()).prop_map(String::from);
    let milieu = prop::collection::vec(prop_oneof![LETTRE_DE_VALEUR, blancs(1..3), signe], 0..24);
    (LETTRE_DE_VALEUR, milieu, LETTRE_DE_VALEUR).prop_map(|(a, m, b)| format!("{a}{}{b}", m.concat()))
}

/// Les signes autour du nom d'un dossier d'Unix : tous, sauf un blanc (derrière un `:`, il finit la
/// phrase).
const SIGNES_D_UN_NOM: &str = "[-_.,;:!?#%&@$+=~^°'\"`«»<>|()\\[\\]{}\\\\]{0,3}";

/// Ce qui n'est ni une lettre, ni un chiffre, ni un accent.
const PAS_UNE_LETTRE: &str = "[^\\p{L}\\p{N}\\p{M}]{0,6}";

/// Chaque règle du nettoyage a ses déclencheurs, et ils la font jouer : une règle neuve oubliée
/// dans le générateur ne serait jamais tirée au hasard.
#[test]
fn chaque_regle_est_tiree() {
    let dossier = std::env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let source = std::fs::read_to_string(std::path::Path::new(&dossier).join("src/nettoyage.rs")).unwrap();
    // Chaque règle est la fonction `ici` de son module.
    let regles: BTreeSet<&str> = source
        .match_indices("::ici(")
        .map(|(n, _)| source[..n].rsplit(|x: char| !x.is_alphanumeric()).next().unwrap())
        .collect();
    let tirees = DECLENCHEURS.iter().map(|(regle, _)| *regle).collect();
    assert_eq!(regles, tirees, "les règles du nettoyage et celles du générateur");
    for (regle, morceaux) in DECLENCHEURS {
        let texte = morceaux.concat();
        assert_ne!(
            propre(&texte),
            texte,
            "les déclencheurs de « {regle} » ne la font pas jouer"
        );
    }
}

/// Les tirages par propriété : `PROPTEST_CASES` en demande davantage (jamais moins de 2 048), et
/// les tirages écartés suivent (un sur huit au plus).
pub fn tirages() -> ProptestConfig {
    let defaut = ProptestConfig::default();
    let cases = defaut.cases.max(2048);
    ProptestConfig {
        cases,
        max_global_rejects: defaut.max_global_rejects.max(cases / 8),
        ..defaut
    }
}

proptest! {
    #![proptest_config(tirages())]

    /// Nettoyer deux fois ne change plus rien, même un message fait de morceaux pièges.
    #[test]
    fn nettoyer_deux_fois_ne_change_rien(texte in piege()) {
        let une = propre(&texte);
        let deux = propre(&une);
        // La seule exception admise ici (`ce_qui_change_encore_au_second_nettoyage`) : derrière « S/N:\ »,
        // l'empreinte change une fois, et elle seule. Quelques lignes sur un million changent autrement, en
        // cachant davantage (`docs/SECURITE.md`) : si le hasard en tire une, l'essai échoue sur un code juste.
        if deux != une && sans_codes(&une).to_lowercase().contains(r"s/n:\#*") {
            prop_assert_eq!(sans_codes(&deux), sans_codes(&une));
            prop_assert_eq!(propre(&deux), deux);
        } else {
            prop_assert_eq!(deux, une);
        }
    }

    /// Aucun message ne fait planter, et le message reste borné.
    #[test]
    fn aucun_message_ne_fait_planter(texte in "(?s).{0,120}") {
        let une = propre(&texte);
        prop_assert_eq!(propre(&une), une.clone());
        let _ = sans_citations(&texte);
        let _ = plantage(&texte, 1, &texte);
        prop_assert!(une.chars().count() <= MESSAGE_MAX);
    }

    /// Les noms à cacher ne survivent pas, quoi qui les entoure (hors d'un mot plus long).
    #[test]
    fn un_nom_ne_survit_pas(
        avant in PAS_UNE_LETTRE,
        apres in PAS_UNE_LETTRE,
        nom in prop::sample::select(vec![
            "Exemple", "EXEMPLE", "Poste-Invente", "Helene Inventee", "HÉLÈNE_INVENTÉE",
        ]),
        autour in piege(),
    ) {
        // Les lettres les plus récentes ne sont pas encore connues du tirage.
        prop_assume!(!avant.contains(char::is_alphanumeric) && !apres.contains(char::is_alphanumeric));
        for texte in [format!("{avant}{nom}{apres}"), format!("{autour} {nom} ")] {
            // Le piège peut lui-même finir par un nom collé à un mot : seul celui-ci compte.
            let lu = propre(&texte);
            let reste = propre(&format!("{autour} ")).matches(nom).count();
            prop_assert!(lu.matches(nom).count() <= reste, "{:?} → {:?}", texte, lu);
        }
    }

    /// Le nom d'un dossier ou d'un fichier ne survit sous aucune des écritures tirées ici.
    #[test]
    fn un_chemin_ne_survit_pas(
        debut in prop::sample::select(vec![
            r"C:\", "d:/", r"C:\\", r"\\?\C:\", r"C:\Users\exemple\", "c:/users/EXEMPLE/", concat!(r"D:\Users", r"\autre\"),
            r"\\serveur\partage\", r"\\?\UNC\serveur\p\", r"%APPDATA%\", concat!("/home", "/autre/"),
            r"D:\Comptes\Helene Inventee\", concat!("/home", "/_autre/"), "/tmp/", "/srv/[autre]/", "~/", "/run/media/autre/",
            "/dev/disk/by-label/", "/etc/NetworkManager/system-connections/",
        ]),
        secret in "qz[a-z]{4,10}( qz[a-z]{3,6}){0,2}",
        avant in prop::sample::select(vec!["", "lu ", "« ", "\"", "(", "=", ": ", "[x] ", "'", "\n"]),
        apres in prop::sample::select(vec![
            "", " : lu", "\"", " »", "\nfin", ":12:5", " (os error 5)", "|", ".txt", "\\",
        ]),
    ) {
        let texte = format!("{avant}{debut}{secret}{apres}");
        let lu = propre(&texte);
        let bas = lu.to_lowercase();
        let parti = ["qz", "autre", "serveur", "exemple", "helene"].iter().all(|s| !bas.contains(s));
        prop_assert!(parti, "{:?} → {:?}", texte, lu);
    }

    /// Sous une racine d'Unix, un nom de dossier peut contenir n'importe quel signe : rien n'en reste,
    /// et la panne écrite derrière ` : ` se lit.
    #[test]
    fn un_chemin_d_unix_aux_noms_libres_ne_survit_pas(
        racine in prop::sample::select(vec![
            "/home/", "/Users/", "/c/Users/", "~/", "/mnt/", "/media/", "/Volumes/", "/root/", "/run/media/",
            "/tmp/", "/srv/", "/opt/", "/var/", "/private/", "/dev/disk/by-label/", "/dev/mapper/", "/dev/serial/",
            "/dev/v4l/", "/dev/snd/by-id/", "/dev/input/by-id/", "/etc/NetworkManager/", "/dev//disk/", "/tmp//",
        ]),
        dossiers in prop::collection::vec((SIGNES_D_UN_NOM, "qz[abd-hjlmo-rt-vx-z]{4,8}", SIGNES_D_UN_NOM), 0..4),
        // Sans `c`, `i`, `k`, `n`, `s`, `w` : ni mot annonceur (« key : »), ni option (`-pwd : `), dont la
        // panne serait la valeur.
        dernier in ("[-_.({\\[\"<>|»:]{0,2}", "qz[abd-hjlmo-rt-vx-z]{4,8}( qz[abd-hjlmo-rt-vx-z]{3,6})?"),
        avant in prop::sample::select(vec!["", "lu ", "« ", "\"", "(", "=", ": ", "[x] ", "'", "\n"]),
        panne in prop::sample::select(vec!["", "\"", " : panne", "\" : panne", " (os error 5)", ":12:5 : panne"]),
    ) {
        let dossiers: String = dossiers.iter().map(|(a, nom, b)| format!("{a}{nom}{b}/")).collect();
        let texte = format!("{avant}{racine}{dossiers}{}{}{panne}", dernier.0, dernier.1);
        let lu = propre(&texte);
        prop_assert!(!lu.to_lowercase().contains("qz"), "{:?} → {:?}", texte, lu);
        let visible = panne.find([' ']).map_or("", |n| &panne[n..]);
        prop_assert!(lu.ends_with(visible), "{:?} → {:?}", texte, lu);
        prop_assert_eq!(propre(&lu), lu);
    }

    /// Une adresse tirée ici ne survit pas.
    #[test]
    fn une_adresse_ne_survit_pas(
        (a, b, c, d) in (1u8..=255, 100u8..=255, 100u8..=255, 1u8..=255),
        octets in prop::array::uniform6(0x10u8..=0xFF),
        signe in prop::sample::select(vec![":", "-"]),
        hexa in "[0-9a-fA-F]{12,40}",
        groupes in prop::array::uniform8(0x1000u16..=0xFFFF),
        avant in prop::sample::select(vec!["", "vu ", "(", "=", "[", "\"", "\n", "« "]),
        apres in prop::sample::select(vec!["", " vu", ")", ", ", "]", "\"", ".", " : x", "\n", " »"]),
    ) {
        let materielle = octets.map(|o| format!("{o:02X}")).join(signe);
        let ipv6 = groupes.map(|g| format!("{g:x}")).join(":");
        let courte = format!("{:x}:{:x}::{:x}", groupes[0], groupes[1], groupes[2]);
        for secret in [
            format!("{a}.{b}.{c}.{d}"),
            materielle,
            hexa,
            ipv6,
            courte,
            format!("nom{a}@example.com"),
            format!("https://exemple{a}.example/{b}"),
            format!("S-1-5-21-{b}{c}-{d}"),
        ] {
            let texte = format!("{avant}{secret}{apres}");
            let lu = propre(&texte);
            prop_assert!(!lu.contains(&secret), "{:?} → {:?}", texte, lu);
        }
    }

    /// Un numéro de série annoncé ne survit pas.
    #[test]
    fn un_numero_de_serie_ne_survit_pas(
        cle in prop::sample::select(vec![
            "série", "SÉRIE", "serie", "serial", "Serial Number", "serial_number", "serialNumber", "SN", "S/N",
            "numéro de série",
        ]),
        signe in prop::sample::select(vec![": ", " : ", "=", ":", " = ", ":\"", "='", "\":\""]),
        numero in "[G-Z]{2}[0-9]{3}[G-Z0-9]{0,8}",
    ) {
        let texte = format!("{cle}{signe}{numero}, vu");
        let lu = propre(&texte);
        prop_assert!(!lu.contains(&numero) && lu.contains('#'), "{:?} → {:?}", texte, lu);
    }

    /// Un numéro de série coupé par un signe collé ne laisse pas sa fin lisible.
    #[test]
    fn un_numero_coupe_par_un_signe_ne_survit_pas(
        // Pas de « SN » devant les chiffres : ce serait un annonceur, qui prend la valeur pour lui
        // (`série : SN#…`, comme `série : S/N : #…`).
        numero in "[G-RT-Z][G-Z][0-9]{3}",
        signe in prop::sample::select(vec![",", ";", "|", ")", "]", "'", "\"", "<", ">", "»", "«", "`"]),
        fin in "[0-9]{1,4}[G-Z]{0,3}",
    ) {
        let texte = format!("série : {numero}{signe}{fin} vu");
        let lu = propre(&texte);
        prop_assert_eq!(sans_codes(&lu), "série : #*", "{:?} → {:?}", texte, lu);
    }

    /// Après un mot annonceur, une valeur tirée au hasard (lettres, chiffres, blancs de la ligne,
    /// signes) ne laisse survivre aucun de ses caractères : à sa place, une seule empreinte (ou la
    /// marque d'une autre règle, quand elle est toute la valeur ; `<adresse>` emporte alors parfois le
    /// mot annonceur, `Serno.-d.LU`, ou sa fin, `s n.-à.eU D`). Ce qui suit la fin du champ
    /// reste intact ; une valeur sur la ligne suivante part jusqu'au bout de sa ligne. Les formes
    /// tirées : `annonces()`, faites d'après `ANNONCEURS`.
    #[test]
    fn un_champ_annonce_ne_survit_pas(
        (annonce, garde, ordinaire, ferme) in prop::sample::select(annonces()),
        numero in "[0-9][0-9ABD-HJLMO-RT-Z-]{3,8}",
        entre in blancs(1..3),
        valeur in valeur_au_hasard(),
        fin in prop::sample::select(vec!["\n", "\r\n", "\u{2028}", " ;", ";", " |", "|", "\t;"]),
    ) {
        let valeur = if ordinaire { format!("{numero}{entre}{valeur}") } else { valeur };
        let texte = format!("{annonce}{valeur}{ferme}{fin} suite intacte");
        let lu = propre(&texte);
        let reste = sans_codes(&lu);
        // Sur la ligne suivante, `;` et `|` ne finissent pas le champ : toute la ligne part.
        let toute_la_ligne = annonce.ends_with('\n') && !fin.starts_with(['\n', '\r', '\u{2028}']);
        let suite = if toute_la_ligne { String::new() } else { format!("{fin} suite intacte") };
        // Devant `<adresse>`, le mot annonceur ou son début : rien d'autre ne se lit.
        let une_adresse = reste
            .strip_suffix(&format!("<adresse>{suite}"))
            .is_some_and(|devant| garde.starts_with(devant));
        prop_assert!(
            une_adresse || reste == format!("{garde}#*{suite}"),
            "{:?} → {:?}",
            texte,
            lu
        );
    }

    /// « clé », « key », « numéro », « number » et les autres mots qui n'annoncent qu'avec un
    /// signe, suivis d'un blanc et de morceaux qui ne ressemblent pas à un numéro (sans chiffre,
    /// ou moins de `MORCEAU_MIN` signes, et moins de `CHIFFRES_MIN` chiffres en tout), sans signe
    /// derrière eux, n'annoncent rien : la phrase reste telle quelle (les mots viennent
    /// d'`ANNONCEURS`), sauf si le morceau est lui-même une option (`-key`), dont la suite part.
    /// Un point, un tiret ou un souligné derrière le mot valent un blanc. Tout
    /// annonceur suivi d'un chiffre collé dont les morceaux ne ressemblent pas à un numéro
    /// (« n°2 », « serial0 », « key1 ») n'annonce rien non plus, sauf un mot qui finit par un
    /// point (« S.N. ») : son point vaut un point derrière lui. De même pour les phrases de
    /// `LISIBLES`.
    #[test]
    fn un_mot_ordinaire_laisse_la_phrase(
        mot in prop::sample::select(mots_ordinaires()),
        annonceur in prop::sample::select(annonceurs_ecrits()),
        court in "[0-9][A-B-]{0,2}",
        entre in prop_oneof![blancs(1..3), prop::sample::select(vec!["-", "_", ". "]).prop_map(String::from)],
        morceau in prop_oneof!["[a-hj-mo-rt-zA-HJ-MO-RT-Z-]{1,10}", "[0-9][A-B-]{0,2}", "[A-B-]{0,2}[0-9]"],
        apres in prop::sample::select(vec![
            "", " reste là", " ; fin", ", 1 sur 2", " sur 12", " 3.0", " de voûte", "\nUSB 3.0",
        ]),
        lisible in prop::sample::select(LISIBLES.to_vec()),
        suite in prop::sample::select(vec!["", " reste là", " ; fin", "\nfin"]),
    ) {
        let texte = format!("la {mot}{entre}{morceau}{apres}");
        let lu = propre(&texte);
        if le_nom_d_une_option(&entre, &morceau) {
            // Ce qui suit une option part, et parfois le nom de l'option avec (`la clé -xkey sur 12`,
            // `ce_qu_une_option_emporte_avec_elle`) : le mot, lui, se lit.
            let debut = format!("la {mot}{entre}");
            prop_assert!(lu.starts_with(&debut), "{:?} → {:?}", texte, lu);
        } else {
            prop_assert_eq!(lu, texte);
        }
        let colle = format!("la {annonceur}{court}{apres}");
        prop_assert_eq!(propre(&colle), colle.clone());
        let phrase = format!("{lisible}{suite}");
        prop_assert_eq!(propre(&phrase), phrase);
    }

    /// Un nom écrit avec plusieurs blancs ou tirets entre ses mots, de toutes sortes, ne survit
    /// pas.
    #[test]
    fn un_nom_aux_blancs_doubles_ne_survit_pas(
        entre in blancs(1..4),
        tiret in prop::sample::select(vec!["", "-", "_", "."]),
        apres in blancs(0..3),
        avant in prop::sample::select(vec!["", "vu ", "(", "« ", "\""]),
    ) {
        let texte = format!("{avant}Hélène{entre}{tiret}{apres}Inventée vu");
        let lu = propre(&texte);
        prop_assert_eq!(sans_codes(&lu), format!("{avant}<nom#*> vu"), "{:?} → {:?}", texte, lu);
    }

    /// Un chemin dont un nom de dossier contient un autre blanc que l'espace ne survit pas.
    #[test]
    fn un_chemin_aux_blancs_d_unicode_ne_survit_pas(
        // Pas la tabulation : elle ne peut pas être dans un nom de fichier, et finit le chemin.
        blanc in prop::sample::select(BLANCS[1..].to_vec()),
        debut in prop::sample::select(vec![r"Documents\", r"HKCU\Software\", r"~\"]),
        secret in "qz[a-z]{3,8}",
    ) {
        let texte = format!("vu {debut}Mon{blanc}{secret}\\fichier.txt");
        let lu = propre(&texte);
        prop_assert!(!lu.contains(&secret) && !lu.contains("fichier"), "{:?} → {:?}", texte, lu);
    }

    /// Une adresse matérielle dont les paires sont séparées par des blancs de toutes sortes ne
    /// survit pas.
    #[test]
    fn une_adresse_materielle_aux_blancs_d_unicode_ne_survit_pas(
        octets in prop::array::uniform6(0xA0u8..=0xFF),
        entre in prop::collection::vec(blancs(1..3), 5),
    ) {
        let paires = octets.map(|o| format!("{o:02X}"));
        let secret: String = paires[0].clone() + &(1..6).map(|n| format!("{}{}", entre[n - 1], paires[n])).collect::<String>();
        let texte = format!("vu {secret} ici");
        prop_assert_eq!(propre(&texte), "vu <adresse> ici", "{:?}", texte);
    }

    /// Un nom où s'est glissée une lettre illisible, ou qui ne s'affiche pas, ne survit pas.
    #[test]
    fn un_nom_ou_s_est_glisse_un_signe_ne_survit_pas(
        nom in prop::sample::select(vec![
            "Exemple", "EXEMPLE", "Poste-Invente", "Helene Inventee", "HÉLÈNE_INVENTÉE", "Casque de Zoé",
        ]),
        signe in prop::sample::select(vec![
            '\u{FFFD}', '?', '\u{200B}', '\u{FE0F}', '\u{3164}', '\u{20D0}', '\u{E0100}',
        ]),
        place in any::<prop::sample::Index>(),
        avant in prop::sample::select(vec!["", "vu ", "(", "« ", "\""]),
        apres in prop::sample::select(vec!["", " vu", ")", " »", "\"", ", "]),
    ) {
        let lettres: Vec<char> = nom.chars().collect();
        let n = 1 + place.index(lettres.len() - 1);
        let glisse: String = lettres[..n].iter().chain([&signe]).chain(&lettres[n..]).collect();
        let texte = format!("{avant}{glisse}{apres}");
        let lu = propre(&texte);
        prop_assert_eq!(sans_codes(&lu), format!("{avant}<nom#*>{apres}"), "{:?} → {:?}", texte, lu);
    }

    /// Un nom dont la moitié des lettres au plus sont illisibles, chacune écrite d'un signe ou de
    /// deux, où qu'elles soient et même toutes de suite, ne survit pas.
    #[test]
    fn un_nom_a_moitie_illisible_ne_survit_pas(
        nom in prop::sample::select(vec!["Exemple", "Poste-Invente", "Hélène Inventée", "Casque de Zoé"]),
        debut in any::<prop::sample::Index>(),
        suivies in any::<bool>(),
        tirage in prop::collection::vec((any::<u16>(), prop::sample::select(vec!["?", "??", "Ã", "Ã?"])), 16),
        avant in prop::sample::select(vec!["", "vu ", "(", "« ", "\""]),
    ) {
        let lettres: Vec<char> = nom.chars().collect();
        let mut places: Vec<usize> = (0..lettres.len()).filter(|n| lettres[*n].is_alphanumeric()).collect();
        let permis = places.len() / 2;
        if suivies {
            let premiere = debut.index(places.len());
            places.rotate_left(premiere);
        } else {
            places.sort_by_key(|n| tirage[*n].0);
        }
        places.truncate(permis);
        let ecrit: String = lettres.iter().enumerate().map(|(n, x)| {
            if places.contains(&n) { tirage[n].1.to_string() } else { x.to_string() }
        }).collect();
        let texte = format!("{avant}{ecrit} vu");
        let lu = propre(&texte);
        // Un signe illisible peut rester au bout : il ne dit rien du nom.
        let sans_signes = sans_codes(&lu).replace(['?', 'Ã'], "");
        prop_assert_eq!(sans_signes, format!("{avant}<nom#*> vu"), "{:?} → {:?}", texte, lu);
    }

    /// `\\?\UNC` seul, sans serveur derrière, reste tel quel : rien de privé, ni un appareil.
    #[test]
    fn un_prefixe_reseau_seul_reste(
        prefixe in prop::sample::select(vec![r"\\?\", r"\\.\", r"\??\", r"\\\\?\\"]),
        unc in prop::sample::select(vec!["UNC", "unc", "Unc"]),
        avant in prop::sample::select(vec!["", "lu ", "(", "\"", "« "]),
        apres in prop::sample::select(vec!["", " vu", ",", ")", "\"", ";", "\n", " »"]),
    ) {
        let texte = format!("{avant}{prefixe}{unc}{apres}");
        prop_assert_eq!(propre(&texte), texte);
    }

    /// Le sel change les codes, jamais le reste : les codes ramenés à `#*`, les deux textes sont
    /// les mêmes.
    #[test]
    fn le_sel_ne_change_que_les_codes(texte in piege(), octets in any::<[u8; 16]>()) {
        let autre = nettoyer(&texte, &caches(), &Sel::new(octets));
        prop_assert_eq!(sans_codes(autre.texte()), sans_codes(&propre(&texte)));
    }
}

proptest! {
    /// Aucun texte ne fait planter le rapport, ni la coupe d'un texte trop long.
    #[test]
    fn aucun_texte_ne_fait_planter_le_rapport(texte in piege(), autre in "(?s).{0,60}", fois in 0usize..3000) {
        let _ = borner(&texte.repeat(fois));
        let lignes = vec![format!("2031-02-03 04:05:06,007 [INFO] essai : {autre}"), texte];
        let rapport = Rapport {
            logiciel: "Invente",
            version: "1.0.0",
            windows: Windows::Autre,
            description: &autre,
            lignes: Some(&lignes),
        };
        let _ = rapport.texte(&caches(), &sel());
    }
}

/// Une forme d'annonce : ce qui annonce, ce qui en reste, et s'il faut un numéro devant la valeur
/// (un mot qui n'annonce qu'avec un signe, sans signe : son premier morceau doit ressembler à un
/// numéro ; un chiffre collé ou un point, derrière tout annonceur : de même), puis ce qui ferme
/// la valeur derrière elle, caché avec elle (une balise : `</numero>`).
type Annonce = (String, String, bool, String);

/// Les signes qui annoncent une valeur, avec les blancs autour.
const SIGNES_D_ANNONCE: [&str; 7] = [": ", " : ", "=", " -> ", "\u{a0}: ", "\t:\t", " → "];

/// Ce qui ferme un mot annonceur, avec ce qui l'ouvre : guillemets et parenthèses.
const ENTOURES: [(&str, &str); 7] = [
    ("«", "» : "),
    ("“", "”: "),
    ("‘", "’: "),
    ("‹", "› : "),
    ("\"", "\": "),
    ("(", ") "),
    ("[", "] "),
];

/// Le mot, chaque mot avec sa capitale (« Service Tag », « S/N »).
fn capitales(mot: &str) -> String {
    let mut avant = ' ';
    mot.chars()
        .map(|x| {
            let neuf = if avant.is_alphanumeric() {
                x.to_string()
            } else {
                x.to_uppercase().to_string()
            };
            avant = x;
            neuf
        })
        .collect()
}

/// Les écritures d'un mot de la table : en minuscules, en majuscules, chaque mot avec sa
/// capitale ; un blanc du mot écrit d'une espace, d'un souligné, d'un tiret, d'un point, ou de
/// rien (« service tag », « SERVICE_TAG », « Service-Tag », « ServiceTag »).
fn ecritures(mot: &str) -> Vec<String> {
    let mut toutes: Vec<String> = Vec::new();
    for jointure in [" ", "_", "-", ".", ""] {
        let joint = mot.replace(' ', jointure);
        for ecrit in [joint.to_uppercase(), capitales(&joint), joint] {
            if !toutes.contains(&ecrit) {
                toutes.push(ecrit);
            }
        }
    }
    toutes
}

/// Ce qui ouvre une valeur, collé derrière un mot ordinaire de la table : vaut un blanc. `>` (une
/// balise) et `\` (un guillemet échappé) aussi.
const OUVERTURES: [&str; 15] = [
    "(", "[", "{", "<", "\"", "'", "`", "«", "“", "‘", "‹", "„", "‚", ">", "\\",
];

/// Ce qui ouvre une valeur sans que `valeur` le passe : collé derrière un annonceur qui annonce
/// toujours, il part avec elle (`serial<7XYZ1234>`).
const OUVERTURES_GARDEES: [&str; 4] = ["{", "<", "„", "‚"];

/// Le mot de l'annonceur a-t-il un signe (« s/n », « n° », « s n. ») ? Une lettre collée derrière
/// lui se pèse alors comme un chiffre collé.
fn ecrit_avec_un_signe(annonceur: &Annonceur) -> bool {
    annonceur
        .mot
        .chars()
        .any(|x| !x.is_ascii_alphabetic() && x != ' ')
}

/// Les formes d'annonce d'un annonceur de la table, d'après sa forme : seul et suivi d'un signe,
/// d'un blanc, d'un point ou d'un tiret ; suivi de mots puis d'un signe ; entre guillemets ou
/// parenthèses ; fermé et suivi d'un chiffre collé ; seul au bout de sa ligne ; suivi d'un
/// chiffre collé ; d'une ouverture collée ; d'une lettre collée, s'il est écrit avec un signe ;
/// dans une balise (`<numero>…</numero>`) ; collé derrière un mot s'il le permet.
fn formes(annonceur: &Annonceur) -> Vec<Annonce> {
    let mut formes: Vec<Annonce> = Vec::new();
    let mut balises: Vec<Annonce> = Vec::new();
    let mut ajouter = |annonce: String, garde: Option<String>, numero: bool| {
        let garde = garde.unwrap_or_else(|| annonce.clone());
        formes.push((annonce, garde, numero, String::new()));
    };
    for e in ecritures(annonceur.mot) {
        // Une balise : un mot ordinaire pèse sa valeur derrière `>`, qui part avec elle ; un
        // annonceur qui annonce toujours la cache, `>` passé. La balise qui ferme part aussi.
        let garde = if annonceur.signe {
            format!("<{e}")
        } else {
            format!("<{e}>")
        };
        balises.push((format!("<{e}>"), garde, annonceur.signe, format!("</{e}>")));
        for signe in SIGNES_D_ANNONCE {
            ajouter(format!("{e}{signe}"), None, false);
        }
        for blanc in [" ", "\u{a0}", "  \t", "-", "_"] {
            ajouter(format!("{e}{blanc}"), None, annonceur.signe);
        }
        // Derrière un point comme derrière un blanc : un mot ordinaire pèse sa valeur.
        ajouter(format!("{e}. "), None, annonceur.signe);
        ajouter(format!("{e} de la carte : "), Some(format!("{e} ")), false);
        for (ouvre, ferme) in ENTOURES {
            let sans_signe = !ferme.contains(':');
            ajouter(format!("{ouvre}{e}{ferme}"), None, annonceur.signe && sans_signe);
            // Fermé, puis un chiffre collé (`[SN]7XYZ1234`) ; un guillemet droit ouvre aussi.
            if let Some(fermant) = ferme.chars().next().filter(|x| *x != '"') {
                ajouter(format!("{ouvre}{e}{fermant}"), None, true);
            }
        }
        if annonceur.signe {
            for ouvre in OUVERTURES {
                ajouter(format!("{e}{ouvre}"), Some(e.clone()), true);
            }
        } else {
            for ouvre in OUVERTURES_GARDEES {
                ajouter(format!("{e}{ouvre}"), Some(e.clone()), false);
            }
        }
        if ecrit_avec_un_signe(annonceur) {
            ajouter(format!("{e}A"), Some(e.clone()), true);
        }
        ajouter(format!("{e}\r\n"), None, annonceur.signe);
        ajouter(format!("{e} :\n"), None, false);
        ajouter(e.clone(), None, true);
    }
    let colle = capitales(annonceur.mot).replace(' ', "");
    match annonceur.colle {
        Colle::Toujours => {
            ajouter(format!("device{colle} "), None, false);
            ajouter(format!("device{colle}Number: "), None, false);
        }
        Colle::AvecUnSigne => ajouter(format!("device{colle}="), None, false),
        Colle::Jamais => {}
    }
    formes.extend(balises);
    formes
}

/// Des écritures que la table ne donne pas d'elle-même : des accents, des mots échappés ou mal
/// lus, des annonceurs à la suite, « is », une valeur après plusieurs lignes vides. Les mots
/// annonceurs, eux, viennent tous d'`ANNONCEURS`.
const AUTRES_ECRITURES: [(&str, &str, bool); 14] = [
    ("série : ", "série : ", false),
    ("Numéro\u{a0}: ", "Numéro\u{a0}: ", false),
    ("CLÉ ", "CLÉ ", true),
    ("numéro de série : ", "numéro de série : ", false),
    ("série n° ", "série n° ", false),
    ("serial number: ", "serial number: ", false),
    ("clé de produit : ", "clé ", false),
    ("product key is ", "product key ", true),
    ("S/N  \r\n \r\n", "S/N  \r\n \r\n", false),
    ("SÃ©rie : ", "SÃ©rie : ", false),
    ("s%C3%A9rie=", "s%C3%A9rie=", false),
    (r"s\u00e9rie : ", r"s\u00e9rie : ", false),
    ("num?ro : ", "num?ro : ", false),
    ("cl\u{FFFD} : ", "cl\u{FFFD} : ", false),
];

/// Les formes d'annonce que tire `un_champ_annonce_ne_survit_pas` : celles de chaque annonceur
/// d'`ANNONCEURS` (un annonceur ajouté à la table est tiré sans rien de plus), puis les
/// `AUTRES_ECRITURES`.
fn annonces() -> Vec<Annonce> {
    let autres = AUTRES_ECRITURES.map(|(a, g, n)| (a.to_string(), g.to_string(), n, String::new()));
    ANNONCEURS.iter().flat_map(formes).chain(autres).collect()
}

/// Les mots de la table qui sont aussi des mots ordinaires, sous toutes leurs écritures, et
/// quelques-uns avec leurs accents.
fn mots_ordinaires() -> Vec<String> {
    let table = ANNONCEURS
        .iter()
        .filter(|a| a.signe)
        .flat_map(|a| ecritures(a.mot));
    table
        .chain(["clé", "CLÉ", "numéro", "Numéro"].map(String::from))
        .collect()
}

/// Tous les mots de la table, sous toutes leurs écritures : un chiffre collé derrière chacun se
/// pèse. Sauf un mot qui finit par un point (« S.N. », « Ser. No. », « SN. ») : son point vaut un
/// point juste derrière l'annonceur, qui annonce toujours, et ce qui est collé derrière lui est
/// caché, comme derrière un blanc.
fn annonceurs_ecrits() -> Vec<String> {
    ANNONCEURS
        .iter()
        .filter(|a| !a.mot.ends_with('.'))
        .flat_map(|a| ecritures(a.mot))
        .collect()
}

/// Chaque annonceur de la table a ses formes, et chacune annonce : une valeur derrière elle part,
/// ce qui la précède reste. Un annonceur ajouté à la table y est sans rien de plus.
#[test]
fn chaque_annonceur_a_ses_formes() {
    for annonceur in &ANNONCEURS {
        let formes = formes(annonceur);
        assert!(formes.len() >= SIGNES_D_ANNONCE.len(), "{annonceur:?}");
        for (annonce, garde, _, ferme) in formes {
            let texte = format!("{annonce}7ABD-1234{ferme} fin");
            assert_eq!(sans_codes(&propre(&texte)), format!("{garde}#*"), "{texte:?}");
        }
    }
}

/// Des phrases où « clé », « numéro »… sont des mots ordinaires : elles restent lisibles.
const LISIBLES: [&str; 20] = [
    "la clé USB 3.0",
    "le numéro 3 sur 12",
    "numéro 2",
    "clé de voûte",
    "la clé de la porte du fond : 3",
    "product key is missing",
    "le tag : v1.2.3",
    "la clé\nUSB 3.0",
    "n°2",
    "page n°3 sur 12",
    "serial0",
    "key1",
    "la clé-de-voûte",
    "le numéro. Puis 3 essais",
    "N°ABC",
    "S/NABC",
    "SNABC123",
    "n°(3)",
    "[SN]7",
    "(série)suite",
];
