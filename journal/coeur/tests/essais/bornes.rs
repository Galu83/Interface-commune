//! Les bornes : un texte trop long, coupé avant le nettoyage à un blanc, après lui n'importe où ;
//! et le temps que prend le nettoyage d'une ligne piège.

use std::time::{Duration, Instant};

use journal_commun_coeur::nettoyage::{ENTREE_MAX, MESSAGE_MAX, plantage, sans_citations};
use journal_commun_coeur::{Caches, Rapport, borner, nettoyer};

use super::{caches, propre, sel};

#[test]
fn un_texte_trop_long_est_coupe_a_un_blanc() {
    assert_eq!(borner("court"), "court");
    // 64 Kio : un long message de 60 000 octets passe entier.
    let long = "mot ".repeat(15_000);
    assert_eq!(borner(&long), long);
    let pile = "a".repeat(ENTREE_MAX);
    assert_eq!(borner(&pile), pile);
    // L'adresse à cheval sur la borne part entière.
    let texte = format!("{} nom.secret@example.com fin", "a".repeat(ENTREE_MAX - 12));
    assert_eq!(borner(&texte), "a".repeat(ENTREE_MAX - 12));
    // Jamais au milieu d'une lettre.
    let texte = format!("é {}", "é".repeat(ENTREE_MAX));
    assert_eq!(borner(&texte), "é");
    // Un mot seul, sans fin : rien n'en reste.
    assert_eq!(borner(&"é".repeat(ENTREE_MAX)), "(texte trop long, non gardé)");
}

#[test]
fn le_message_est_coupe_apres_le_nettoyage() {
    // Coupé avant, ce numéro de série ne ferait plus douze chiffres : il resterait.
    let texte = format!("{}0123456789abcdef", " ".repeat(MESSAGE_MAX - 8));
    let lu = propre(&texte);
    assert!(
        !lu.contains("0123") && lu.chars().count() <= MESSAGE_MAX,
        "{:?}",
        lu.trim()
    );
    let lu = propre(&"é".repeat(MESSAGE_MAX + 1));
    assert_eq!(lu.chars().count(), MESSAGE_MAX);
    assert!(lu.ends_with("é…"));
    assert_eq!(propre(&lu), lu);
}

/// Ce qui, répété sans fin, fait recommencer une règle à chaque lettre.
const PIEGES: &[&str] = &[
    "a",
    "1",
    "f",
    ":",
    "\\",
    "/",
    "@",
    ".",
    "%",
    "?",
    "#",
    "<",
    "é",
    "e\u{301}",
    " ",
    "\n",
    "'",
    "\"",
    "`",
    "%A%",
    "a.",
    "a@",
    "@a",
    "1.",
    "1:",
    "1:1",
    "::",
    "f::",
    "ab:",
    "ab ",
    "ab-",
    "abcd.",
    "://",
    "a://",
    "a:///",
    "file:///b ",
    "file:\\/\\/\\/b ",
    "/tmp/key : ",
    "/tmp/key ",
    "\\/tmp\\/a ",
    "%/tmp/a",
    "%A%/tmp/a",
    "a-",
    r"C:\",
    r"C:\a ",
    "C:",
    r"\\a",
    "//a",
    r"\\?\",
    r"\??\",
    r"hid\",
    "hid#",
    r"usb\a ",
    "hid#vid_",
    "sn ",
    "sn:",
    "sn=\"",
    "\"sn\",(",
    "\"sn\",(a)",
    "\"sn\",(a) : x ",
    "\"sn\",('\\",
    "série",
    "série ",
    "serial number ",
    "série\n",
    "série :\n",
    "série\n\n ",
    "clé\n",
    "clé ",
    "clé de ",
    "clé de x ",
    "numéro 1 ",
    "numéro 12 ",
    "key=",
    "Key:",
    "aKey ",
    "cl? ",
    "SÃ©rie ",
    "n° ",
    "service tag ",
    "S.N. ",
    "00 ",
    "00  ",
    "s-1-",
    "s-1-5",
    "exemple",
    "exemple ",
    "exempl~",
    "exempl~1",
    "poste-",
    "poste invente",
    "helene ",
    r"C:\Users\",
    r"C:\Users\exemple",
    r"C:\Users\exemple ",
    r"\Users\",
    "/home/",
    "/home/\"",
    "~/",
    "~/a\"",
    "/tmp/[",
    "/tmp/a\"",
    "/tmp/a<",
    "/tmp/a:1",
    "/tmp/a: ",
    "/dev/",
    "/dev/disk/",
    r"a\b/tmp/x ",
    "<nom#",
    "#a1b2c3",
    "#numéro-a1b2c3",
    "<adresse>",
    "www.",
    "a.com",
    "10:",
    "10 h ",
    "lundi",
    "10 mai ",
    "mai ",
    "2026-",
    "1/",
    "UTC+",
    "europe/",
    "« ",
    "\\n",
    "\u{200B}",
];

/// Des lignes pièges de 64 Kio : une règle qui relirait toute la suite à chaque lettre prendrait des
/// minutes.
#[test]
fn une_ligne_piege_ne_fait_pas_trainer() {
    for motif in PIEGES {
        let texte = motif.repeat(ENTREE_MAX / motif.len());
        let depart = Instant::now();
        let _ = propre(&texte);
        let _ = sans_citations(&texte);
        let rapport = Rapport {
            logiciel: "Invente",
            version: "1.0.0",
            windows: journal_commun_coeur::rapport::Windows::Onze,
            description: &texte,
            lignes: Some(&[]),
        };
        let _ = rapport.texte(&caches(), &sel());
        let duree = depart.elapsed();
        assert!(duree < Duration::from_secs(20), "{motif:?} : {duree:?}");
    }
}

/// Un vidage d'octets sans lettre (`00 00 00 …`) sur toute la longueur permise : chaque paire
/// n'est plus le départ d'une relecture de toute la suite. Le compte des paires lues, qui prouve
/// que le travail croît comme la ligne, est dans `src/nettoyage/adresses.rs` ; ceci n'est qu'un
/// filet.
#[test]
fn un_vidage_d_octets_ne_traine_pas() {
    for motif in ["00 ", "00\t", "12  "] {
        let texte = |taille: usize| motif.repeat(taille / motif.len());
        // Rien n'y est caché : ce n'est pas une adresse.
        let lu = propre(&texte(ENTREE_MAX));
        assert!(!lu.contains(['<', '#']), "{motif:?}");
        croit_comme_la_ligne(motif, &texte(ENTREE_MAX), &texte(ENTREE_MAX / 4));
    }
}

/// Un début qui ne se lit qu'une fois, puis un signe répété jusqu'au bout : la fin d'un chemin d'Unix
/// se cherche en une lecture, et chaque suite de séparateurs se regarde une fois. De même des mots
/// annonceurs collés : aucun ne fait relire toute la ligne.
#[test]
fn un_chemin_sans_fin_ne_traine_pas() {
    let entiers = chemins_sans_fin(ENTREE_MAX);
    for (entier, quart) in entiers.iter().zip(chemins_sans_fin(ENTREE_MAX / 4)) {
        croit_comme_la_ligne(&entier.0, &entier.1, &quart.1);
    }
}

/// Les pièges de [`un_chemin_sans_fin_ne_traine_pas`], longs de `taille` : le nom, puis le texte.
fn chemins_sans_fin(taille: usize) -> Vec<(String, String)> {
    let repete = |motif: &str, taille: usize| motif.repeat(taille / motif.len());
    let moitie = repete("/tmp/a", taille / 2);
    let separateurs = format!(r"a\b{}", repete(r"/\", taille / 2));
    let crochet = format!("{separateurs}[");
    let barres = format!("//nas/a{}{} : ", "/".repeat(700), "'n°".repeat(100));
    [
        (r"a\b", "/"),
        (r"a\b", "/\\"),
        (r"a\b/tmp/x", "/"),
        ("/tmp", "/"),
        ("~", "/"),
        (separateurs.as_str(), "?"),
        (crochet.as_str(), "a"),
        (moitie.as_str(), "\" "),
        (moitie.as_str(), ":1"),
        (moitie.as_str(), r"\b"),
        ("/tmp/", "akey:"),
        (r"D:\", "akey:"),
        (concat!("/home", "/a/"), "akey:"),
        ("/tmp/", "xserial:"),
        (r"D:\", "xserial:"),
        (concat!("/home", "/a/"), "xserial:"),
        ("file:///data/", "-n°a"),
        ("file:///data/", "-clé.de.x"),
        (r#"D:\x/{""#, "n°"),
        ("nas-", "numéro-"),
        ("", "n°"),
        // Un annonceur dans chaque nom : l'écarter ne lit pas la ligne jusqu'au bout.
        ("", "xserial.com "),
        ("", "https://a/xserial "),
        ("", "hid#xserial "),
        ("", r"<C:\xserial> "),
        // Des options, chacune derrière la valeur de l'autre.
        ("", "--token "),
        ("-", "token-"),
        ("", barres.as_str()),
        // Un groupe jamais refermé, un guillemet cité sans fin, un groupe refermé puis sa suite.
        ("\"SN\", (", "("),
        ("\"SN\", (", "[a], "),
        ("\"SN\", (\"", "\\"),
        ("\"SN\", (", "\\\""),
        ("", "\"SN\", ("),
        ("", "\"SN\", (a) : b "),
        ("", "x\"SN\", (a.b "),
        // Une paire de signes, des cases, une liste dont le nom porte son signe.
        ("serial", "*"),
        ("clé", "}* "),
        ("", "clé*"),
        ("", "serial|"),
        ("clé |", "a "),
        ("", "clé | a "),
        ("SN: -|", "a|"),
        ("", "\"SN:\", "),
        ("SN:", "«»"),
    ]
    .map(|(debut, motif)| {
        let texte = format!("{debut}{}", repete(motif, taille - debut.len()));
        let debut: String = debut.chars().take(12).collect();
        (format!("{debut}…{motif:?}"), texte)
    })
    .to_vec()
}

/// Le temps de `entier` croît comme sa longueur, face à `quart`, le même piège quatre fois plus
/// court. Une durée seule jugerait la machine : une ligne lue en 1,3 s ici en prend 2,3 ailleurs. On
/// ne compare donc qu'à partir de [`COMPARE_DES`] : quatre fois plus de temps, c'est la ligne ; seize
/// fois, c'est son carré. Avant de refuser, tout se mesure une seconde fois : un gel de la machine ne
/// dure pas deux mesures, un carré si.
fn croit_comme_la_ligne(nom: &str, entier: &str, quart: &str) {
    let mesure = |texte: &str| {
        let depart = Instant::now();
        let _ = propre(texte);
        depart.elapsed()
    };
    let refus = || {
        let duree = mesure(entier);
        if duree < COMPARE_DES {
            return None;
        }
        let courte = mesure(quart);
        (duree >= DUREE_MAX || duree >= courte * 8).then(|| format!("{duree:?}, le quart {courte:?}"))
    };
    if let Some(premier) = refus()
        && let Some(second) = refus()
    {
        panic!("{nom} : {premier} ; puis {second}");
    }
}

/// En dessous, la durée ne se compare pas : trop courte pour être un piège.
const COMPARE_DES: Duration = Duration::from_secs(2);

/// Le plafond, sur n'importe quelle machine : la plus lente de GitHub vue ici a mis 13,1 s.
const DUREE_MAX: Duration = Duration::from_secs(20);

#[test]
fn un_plantage_au_texte_sans_fin_ne_traine_pas() {
    let depart = Instant::now();
    let _ = nettoyer(
        &plantage("a.rs", 1, &"'x \"y` « ".repeat(8000)),
        &caches(),
        &sel(),
    );
    assert!(depart.elapsed() < Duration::from_secs(20));
}

/// Les noms des essais, et d'autres jusqu'à la limite, 256.
fn beaucoup_de_noms() -> Caches {
    let mut beaucoup = caches();
    for n in 0.. {
        if beaucoup.nom(&format!("appareil inventé {n}")).is_err() {
            break;
        }
    }
    beaucoup
}

/// Une longue suite illisible ne coûte guère plus qu'une ligne aussi longue où une lettre sur deux se
/// lit (`a?a?…`). La comparaison ne dépend pas de la machine ; l'ancien calcul, qui relisait la suite
/// à chaque lettre, en demandait au moins dix fois plus.
#[test]
fn une_suite_illisible_coute_comme_une_autre_ligne() {
    let beaucoup = beaucoup_de_noms();
    // Le meilleur de trois : un autre travail du PC ne fausse pas la mesure.
    let temps = |motif: &str| {
        let texte = motif.repeat(1024 / motif.len());
        (0..3)
            .map(|_| {
                let depart = Instant::now();
                let _ = nettoyer(&texte, &beaucoup, &sel());
                depart.elapsed()
            })
            .min()
            .unwrap_or_default()
    };
    let ordinaire = temps("a?");
    for motif in ["?", "Ã?", "????????????a"] {
        let duree = temps(motif);
        assert!(duree < ordinaire * 6, "{motif} : {duree:?}, a? : {ordinaire:?}");
    }
}

/// Une suite de lettres que personne n'a su lire (un fichier binaire cité dans un message), et 256
/// noms à y chercher.
#[test]
fn une_suite_illisible_ne_fait_pas_trainer() {
    let beaucoup = beaucoup_de_noms();
    let mele = "\u{FFFD}Ã\u{FFFD}\u{FFFD}a".repeat(500);
    // Un `?` est une lettre qu'une page de code n'a pas : un texte d'un autre alphabet en devient une
    // longue suite, que rien ne raccourcit.
    let remplacee = "?".repeat(ENTREE_MAX / 2);
    let coupee = "????????????a".repeat(200);
    for texte in ["\u{FFFD}".repeat(ENTREE_MAX / 3), mele, remplacee, coupee] {
        let depart = Instant::now();
        let _ = nettoyer(&texte, &beaucoup, &sel());
        let duree = depart.elapsed();
        let debut: String = texte.chars().take(13).collect();
        assert!(duree < Duration::from_secs(40), "{debut}… : {duree:?}");
    }
}
