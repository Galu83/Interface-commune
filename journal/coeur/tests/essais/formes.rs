//! Les formes d'une donnée privée collée derrière autre chose, et la règle qu'elles gardent : une
//! donnée cachée seule l'est encore derrière n'importe quel début (hors de `exception`, `coupees.rs`).
//!
//! C'est aussi la liste de la comparaison avec une autre version du nettoyage : [`formes`] n'a
//! besoin que de la bibliothèque standard (voir `docs/MUTATIONS.md`, « Comparer deux versions »).

/// Une donnée, et ce qui ne doit pas en rester.
pub type Donnee = (&'static str, &'static [&'static str]);

/// Ce qui précède : rien, un mot, une phrase, un chemin, et ce qui les finit.
pub const DEBUTS: &[&str] = &[
    "",
    " ",
    "lu ",
    "lu : ",
    "lu=",
    "mot",
    "mot ",
    "12",
    "x ",
    "é",
    "\n",
    "\"",
    "'",
    "« ",
    "»",
    "(",
    "(fin)",
    "[x]",
    "{",
    "<",
    ">",
    "|",
    "fin,",
    "fin;",
    "fin!",
    "fin ?",
    "mot?",
    "mot??",
    "mot.",
    "mot..",
    "mot...",
    "mot ...",
    "...",
    "....",
    "…",
    "mot…",
    "mot ….",
    ".",
    "..",
    "lu .",
    "lu ..",
    "/.",
    "\\.",
    "\\..",
    "a/..",
    "%",
    "50%",
    "50 %",
    "%%",
    "%NOM%",
    "lu %NOM%",
    "a%b%",
    "-",
    "--",
    "_",
    "~",
    "*",
    "#",
    "&",
    "+",
    "=",
    "@",
    "$",
    "^",
    "`",
    "’",
    "–",
    "¿",
    "😀",
    "C:",
    "xC:",
    "1:",
    "a:",
    "http:",
    "a\\b",
    "a\\b.",
    "a\\b...",
    "a b\\c d.",
    "C:\\a b...",
    "HKCU\\a.",
    "~\\a.",
    "/mnt/a.",
    "\\\\nas.",
    "mot (2).",
    "\\?",
    "/?",
    "a\\?",
    "C:\\a b.txt ",
    "lu C:\\a.txt, ",
    "\\\\nas\\a puis ",
    "lu a\\b\\c (",
];

/// Entre le début et la donnée.
pub const COLLES: &[&str] = &["", "\\", "\\\\", "\\\\\\\\", "/", "//"];

/// Cachées seules, par une autre règle que celle des chemins réseau.
pub const SEULES: &[Donnee] = &[
    ("C:\\Zorglub\\plan.txt", &["zorglub", "plan"]),
    (
        "C:\\\\Mon Dossier\\\\Zorglub plan.txt",
        &["dossier", "zorglub", "plan"],
    ),
    ("C:/Zorglub Mon/plan.txt", &["zorglub", "plan"]),
    ("C:\\Users\\exemple\\Zorglub", &["exemple", "zorglub"]),
    ("D:\\Comptes\\Hélène Inventée\\x", &["hélène", "inventée"]),
    ("\\\\?\\C:\\Zorglub\\plan.txt", &["zorglub", "plan"]),
    ("Documents\\Zorglub Mon\\plan.txt", &["zorglub", "plan"]),
    ("HKCU\\Software\\Zorglub", &["zorglub"]),
    (
        "/run/media/zorglub/Mon Disque/plan.txt",
        &["zorglub", "disque", "plan"],
    ),
    (
        "/run/user/1000/gvfs/smb-share:server=zorglub,share=commun/plan.txt",
        &["zorglub", "commun", "plan"],
    ),
    ("Hélène Inventée", &["hélène", "inventée"]),
    ("helene_inventee", &["helene", "inventee"]),
    ("Hélène  Inventée, lu", &["hélène", "inventée"]),
    ("Casque de Zoé", &["casque", "zoé"]),
    ("POSTE-INVENTE", &["invente"]),
    ("02:00:5E:AA:BB:CC", &["5e", "aa", "bb", "cc"]),
    ("02-00-5e-aa-bb-cc", &["5e", "aa", "bb", "cc"]),
    ("02 00 5E AA BB CC", &["5e", "aa", "bb", "cc"]),
    (
        "02 00 5E AA BB CC\u{a0}02:00:5E:DD:EE:FF",
        &["5e", "aa", "bb", "cc", "dd", "ee", "ff"],
    ),
    ("2001:db8::77", &["2001", "db8", "77"]),
    ("192.0.2.77:8080", &["192", "77"]),
    ("zorglub@example.com", &["zorglub", "example"]),
    ("https://example.com/zorglub", &["example", "zorglub"]),
    ("zorglub.local:8080/plan", &["zorglub", "plan"]),
    ("0123456789ab", &["0123", "89ab"]),
    ("série : ZB12 3456", &["zb12", "3456"]),
    ("S/N ZB12-3456", &["zb12", "3456"]),
    ("clé de produit : ZB12 3456", &["zb12", "3456"]),
    ("\\\\?\\hid#vid_1b1c&pid_0001#7&aa11", &["aa11"]),
];

/// Les chemins réseau, écrits avec leurs `\\` ou leurs `//`.
pub const RESEAU: &[Donnee] = &[
    ("\\\\zorglub", &["zorglub"]),
    ("\\\\zorglub\\commun\\plan.txt", &["zorglub", "commun", "plan"]),
    (
        "\\\\\\\\zorglub\\\\commun\\\\plan.txt",
        &["zorglub", "commun", "plan"],
    ),
    ("//zorglub/commun/plan.txt", &["zorglub", "commun", "plan"]),
    (
        "\\\\zorglub\\commun, privé\\plan.txt",
        &["zorglub", "commun", "privé", "plan"],
    ),
    (
        "\\\\Mon Dossier Zorglub\\\\plan.txt",
        &["dossier", "zorglub", "plan"],
    ),
    (
        "\\\\Mon Dossier Zorglub\\plan.txt",
        &["dossier", "zorglub", "plan"],
    ),
    (
        "\\\\Mon\u{a0}Dossier\\Zorglub plan.txt",
        &["dossier", "zorglub", "plan"],
    ),
    ("\\\\Hélène Inventée\\\\plan.txt", &["hélène", "inventée", "plan"]),
    ("\\\\_zorglub\\commun", &["zorglub", "commun"]),
    ("\\\\-zorglub", &["zorglub"]),
    ("\\\\zorglub:8080\\commun", &["zorglub", "commun"]),
    ("//zorglub:8080/commun", &["zorglub", "commun"]),
    ("\\\\[2001:db8::77]\\commun", &["2001", "db8", "commun"]),
    (
        "\\\\2001-db8--77.ipv6-literal.net\\commun",
        &["2001", "db8", "commun"],
    ),
    ("\\\\192.0.2.77\\commun", &["192", "commun"]),
    ("\\\\zorglub@SSL\\commun", &["zorglub", "commun"]),
    ("\\\\?\\UNC\\zorglub\\commun", &["zorglub", "commun"]),
];

/// Ce que la comparaison au hasard a trouvé : plusieurs données collées bout à bout, dont une
/// version a laissé lire un morceau. Chacune reste ici pour de bon.
pub const TROUVEES: &[Donnee] = &[
    (
        "mot ….//02 00 5E AA BB CC\\\\nas.//02 00 5E AA BB CCmot ….Casque de Zoé",
        &["5e", "aa", "bb", "cc"],
    ),
    ("lu 2001:db8::77lu", &["2001", "db8", "77"]),
    (
        "/?\\\\\\\\\\\\Mon Dossier Zorglub\\plan.txt : lua\\b/\\\\192.0.2.77\\communxC://\\\\zorglub\\commun, privé\\plan.txt\"",
        &["privé"],
    ),
    (
        "12\\\\\\\\\\\\zorglub\\commun, privé\\plan.txt\\/?\\\\\\Hélène Inventée\\\\plan.txt",
        &["privé", "plan"],
    ),
    (
        "a\\b./HKCU\\Software\\Zorglub)http://\\\\zorglub\\commun, privé\\plan.txt »",
        &["privé", "plan"],
    ),
    (
        "a%b%02-00-5e-aa-bb-cc50%\\helene_inventee : lua\\b.\\\\-zorglub (os error 5)",
        &["5e", "aa", "bb", "cc"],
    ),
    (
        "..\\\\\\\\zorglub\\commun, privé\\plan.txt\\/.//\\\\Hélène Inventée\\\\plan.txt : lu’\\\\https://example.com/zorglub »",
        &["privé", "plan"],
    ),
    (
        "{zorglub@example.com12/\\\\zorglub\\commun, privé\\plan.txt\"",
        &["privé", "plan"],
    ),
    (
        "a\\b.../helene_inventee\\1://\\\\zorglub\\commun, privé\\plan.txt)mot\\\\?\\hid#vid_1b1c&pid_0001#7&aa11 : lu",
        &["privé", "plan"],
    ),
    (
        ".\\\\\\\\//zorglub/commun/plan.txt\\\\?/\\\\Mon Dossier Zorglub\\\\plan.txt\\$\\\\\\\\//zorglub/commun/plan.txt\"",
        &["zorglub", "commun", "plan"],
    ),
    (
        "a\\b\\\\zorglub\\commun, privé\\plan.txt\\/.\\\\\\\\Mon Dossier Zorglub\\plan.txt\\50 %/helene_inventee, vu",
        &["privé", "plan"],
    ),
    (
        "12\\\\\\\\//zorglub/commun/plan.txt\\\\.\\\\\\\\Hélène Inventée\\\\plan.txt (os error 5)mot…\\\\helene_inventee, vu",
        &["zorglub", "commun", "plan"],
    ),
    (
        "./\\\\zorglub:8080\\commun\\/?\\\\\\\\\\\\Mon Dossier Zorglub\\\\plan.txt\"xC:/Casque de Zoé puis a b",
        &["commun"],
    ),
    (
        "http://C:\\Users\\exemple\\Zorglub, vu\\\\\\\\\\\\[2001:db8::77]\\commun)",
        &["commun"],
    ),
    (
        "(fin)\\zorglub@example.com\\1://\\\\zorglub\\commun, privé\\plan.txt (os error 5)",
        &["privé", "plan"],
    ),
    (
        "mot??\\\\\\\\192.0.2.77:8080)fin ?/helene_inventee\\/\\\\zorglub\\commun, privé\\plan.txt",
        &["privé", "plan"],
    ),
    (
        "12//\\\\zorglub:8080\\commun\\/.\\\\\\\\Casque de Zoé)....\\\\série : ZB12 3456\"",
        &["commun"],
    ),
    (
        "C:\\a b.../helene_inventee)|/zorglub@example.comé\\\\\\\\zorglub\\commun, privé\\plan.txt : lu",
        &["privé", "plan"],
    ),
    (
        "a\\b./zorglub.local:8080/plan;finmot..//D:\\Comptes\\Hélène Inventée\\x\\lu .//\\\\[2001:db8::77]\\commun, vu",
        &["commun"],
    ),
    (
        "_/POSTE-INVENTE\\\\\\\\\\\\zorglub\\commun, privé\\plan.txt »",
        &["privé", "plan"],
    ),
    (
        "http:\\helene_inventee/mnt/a.\\\\Hélène Inventéea%b%//0123456789ab",
        &["inventée"],
    ),
    (
        "\"\\zorglub@example.com12/\\\\zorglub\\commun, privé\\plan.txtC:helene_inventee\"",
        &["privé", "plan"],
    ),
    ("...\\\\\\\\Hélène Inventée02-00-5e-aa-bb-cc)", &["inventée"]),
    (
        ".\\\\\\\\\\\\-zorglub\\\\?\\\\\\\\\\\\Mon Dossier Zorglub\\\\plan.txt puis a b",
        &["zorglub"],
    ),
    (
        "a b\\c d.02-00-5e-aa-bb-cc;finlu ..\\\\\\zorglub\\/.\\\\\\Mon Dossier Zorglub\\\\plan.txt\\",
        &["zorglub"],
    ),
    (
        "lu .\\//zorglub/commun/plan.txt\\\\./POSTE-INVENTE puis a bmot \\S/N ZB12-3456\"",
        &["zorglub", "commun", "plan"],
    ),
    (
        "..\\\\zorglub\\commun, privé\\plan.txt\\\\./\\\\Mon Dossier Zorglub\\plan.txt\\'\\\\\\zorglub\\commun, privé\\plan.txt : lu",
        &["privé", "plan"],
    ),
    (
        "lu ../\\\\-zorglub\\\\?\\\\Mon Dossier Zorglub\\\\plan.txt;fin",
        &["zorglub"],
    ),
    (
        "mot.\\\\\\\\C:\\Zorglub\\plan.txt : lux /S/N ZB12-3456;finé\\\\\\\\//zorglub:8080/commun puis a b",
        &["commun"],
    ),
    (
        "(fin)série : ZB12 3456;fina\\b./C:\\\\Mon Dossier\\\\Zorglub plan.txt (os error 5)motclé de produit : ZB12 3456 (os error 5)",
        &["zb12", "3456"],
    ),
    (
        "lu ./S/N ZB12-3456;fin+/\\\\zorglub@SSL\\commun\"é\\\\\\\\zorglub puis a b",
        &["zorglub"],
    ),
    (
        "|/S/N ZB12-3456;fin~\\\\//zorglub/commun/plan.txt : lua b\\c d.192.0.2.77:8080 (os error 5)",
        &["192", "77"],
    ),
    (
        "--//clé de produit : ZB12 3456;finHKCU\\a./02:00:5E:AA:BB:CC\"a\\bHélène Inventée",
        &["hélène", "inventée"],
    ),
    (
        "*\\\\\\\\\\\\?\\hid#vid_1b1c&pid_0001#7&aa11\\mot (2).\\série : ZB12 345612\\\\clé de produit : ZB12 3456;fin",
        &["zb12", "3456"],
    ),
    (
        "a\\bCasque de Zoé\\/.\\\\\\\\Mon Dossier Zorglub\\plan.txt (os error 5){\\\\Casque de Zoé\"",
        &["casque", "zoé"],
    ),
    (
        "é\\\\\\\\zorglub:8080\\commun\\\\?//\\\\Mon Dossier Zorglub\\\\plan.txt--/\\\\zorglub\\commun, privé\\plan.txt, vu",
        &["commun"],
    ),
    ("a\\b...//Casque de Zoé0123456789ab (os error 5)", &["zoé"]),
    (
        "...S/N ZB12-3456\\mot..\\\\\\\\Casque de Zoé;fin12/\\\\[2001:db8::77]\\commun »",
        &["commun"],
    ),
    (
        "12\\\\\\zorglub\\\\.\\\\\\Hélène Inventée\\\\plan.txt;fin",
        &["zorglub"],
    ),
    (
        "a%b%/HKCU\\Software\\Zorglub\\\\?\\2001:db8::77x \\\\\\\\Mon Dossier Zorglub\\\\plan.txt puis a b",
        &["77"],
    ),
    ("%//2001:db8::77\\/./2001:db8::77lu .\\\\POSTE-INVENTE", &["77"]),
    (
        "fin,\\\\zorglub@example.com)fin ?\\\\\\zorglub@SSL\\commun\\\\?//\\\\[2001:db8::77]\\commun;fin",
        &["commun"],
    ),
    (
        "C:\\a b.txt //02 00 5E AA BB CC\u{a0}02:00:5E:DD:EE:FF\\\\.\\\\\\zorglub@SSL\\commun puis a béHélène Inventée\\",
        &["hélène", "inventée"],
    ),
    (
        "mot ...zorglub.local:8080/plan\\\\.\\\\\\\\\\\\[2001:db8::77]\\commun;fin",
        &["commun"],
    ),
    (
        "fin,zorglub.local:8080/plan)a\\b//\\\\[2001:db8::77]\\commun;fin",
        &["commun"],
    ),
    (
        "http:/\\\\zorglub)mot../\\\\?\\C:\\Zorglub\\plan.txt\\/.\\\\\\\\[2001:db8::77]\\commun\\",
        &["commun"],
    ),
    (
        "~\\02-00-5e-aa-bb-cc : lumot ...zorglub.local:8080/plan\\\\.//\\\\[2001:db8::77]\\commun;fin",
        &["commun"],
    ),
    (
        "%%zorglub.local:8080/plan\\12\\\\\\\\[2001:db8::77]\\commun puis a bmot (2).\\\\\\\\C:\\Users\\exemple\\Zorglub, vu",
        &["commun"],
    ),
    (
        "*/\\\\zorglub puis a b[x]/\\\\2001-db8--77.ipv6-literal.net\\commun\\/./\\\\[2001:db8::77]\\commun »",
        &["commun"],
    ),
    (
        "\nzorglub.local:8080/plan\\mot/\\\\[2001:db8::77]\\commun;fin",
        &["commun"],
    ),
    (
        "a\\b.zorglub.local:8080/plan\\\\.\\\\\\zorglub@SSL\\commun\\é02 00 5E AA BB CC, vu",
        &["5e", "aa", "bb", "cc"],
    ),
    (
        "–\\\\2001:db8::77, vufin!Documents\\Zorglub Mon\\plan.txt\\\\./\\\\[2001:db8::77]\\commun puis a b",
        &["commun"],
    ),
    (
        "a\\b.../helene_inventee\\/.\\\\https://example.com/zorglub, vu122001:db8::77, vu",
        &["2001"],
    ),
    (
        "-//Hélène Inventée@C:\\Users\\exemple\\Zorglub puis a b12\\\\zorglub@example.com (os error 5)",
        &["hélène"],
    ),
    (
        "%%zorglub.local:8080/plana\\b\\\\\\[2001:db8::77]\\commun, vu50 %\\\\Casque de Zoé, vu",
        &["commun"],
    ),
    (
        "x zorglub.local:8080/plan\\12//\\\\[2001:db8::77]\\commun »a:/POSTE-INVENTE (os error 5)",
        &["commun"],
    ),
    (
        "=zorglub.local:8080/plan)a\\b\\\\\\\\\\\\[2001:db8::77]\\commun\nfin",
        &["commun"],
    ),
    (
        "&\\\\\\\\192.0.2.77:8080 puis a b /\\\\zorglub@SSL\\commun\\\\?\\\\\\\\[2001:db8::77]\\commun\"",
        &["commun"],
    ),
    (
        "« zorglub.local:8080/plan\\mot//\\\\[2001:db8::77]\\commun\nfin",
        &["commun"],
    ),
    (
        "lu %NOM%Casque de Zoé@C:\\Users\\exemple\\Zorglub, vu",
        &["casque"],
    ),
    (
        "mot?\\\\\\\\\\\\zorglub\\commun\\plan.txt\\/?\\\\\\\\\\\\[2001:db8::77]\\commun\\/?\\\\[2001:db8::77]\\commun (os error 5)",
        &["commun"],
    ),
    (
        "fin,\\\\02 00 5E AA BB CC\u{a0}02:00:5E:DD:EE:FF\\\\nas.C:\\Users\\exemple\\Zorglub\\\\?/\\\\[2001:db8::77]\\commun;fin",
        &["commun"],
    ),
    (
        "’\\Casque de Zoé@C:\\Users\\exemple\\Zorglub)$02 00 5E AA BB CC\u{a0}02:00:5E:DD:EE:FF)",
        &["casque"],
    ),
    (
        "ézorglub.local:8080/plan\\\\.\\\\\\[2001:db8::77]\\commun (os error 5)",
        &["commun"],
    ),
    (
        "\"\\\\Hélène Inventée)« \\\\zorglub\\commun, privé\\plan.txt\\\\?//\\\\[2001:db8::77]\\commun",
        &["commun"],
    ),
    (
        "_zorglub.local:8080/plan\\\\.\\\\\\[2001:db8::77]\\commun",
        &["commun"],
    ),
    (
        "a\\b/02 00 5E AA BB CC\u{a0}02:00:5E:DD:EE:FF puis a b~\\a.\\\\\\\\C:\\Users\\exemple\\Zorglub\\/.\\\\\\[2001:db8::77]\\commun\\",
        &["commun"],
    ),
    (
        "xC://\\\\[2001:db8::77]\\commun puis a b'//C:\\Zorglub\\plan.txt\\/?\\\\\\[2001:db8::77]\\commun\nfin",
        &["commun"],
    ),
    (
        "..\\\\\\\\02 00 5E AA BB CC)a%b%\\\\\\\\_zorglub\\commun\\/?\\\\\\\\\\\\[2001:db8::77]\\commun »",
        &["commun"],
    ),
    (
        "lu %NOM%/HKCU\\Software\\Zorglub\nfin\"zorglub.local:8080/plan\\é\\\\\\[2001:db8::77]\\commun;fin",
        &["commun"],
    ),
    (
        "a\\b...\\\\192.0.2.77:8080, vuC:\\a b.txt //C:/Zorglub Mon/plan.txt\\\\?//\\\\[2001:db8::77]\\commun (os error 5)",
        &["commun"],
    ),
    (
        "C:\\\\\\\\192.0.2.77:8080a%b%\\\\\\\\C:/Zorglub Mon/plan.txt\\/?\\\\\\\\[2001:db8::77]\\commun\nfin",
        &["commun"],
    ),
    ("+/Casque de Zoé@C:\\Users\\exemple\\Zorglub\"", &["casque"]),
    (
        "C:zorglub.local:8080/plan)a\\b\\\\\\\\[2001:db8::77]\\commun\\",
        &["commun"],
    ),
    (
        "fin;zorglub.local:8080/plan\\\\./\\\\[2001:db8::77]\\commun puis a b",
        &["commun"],
    ),
    (
        "motzorglub.local:8080/plan\\mot\\\\\\[2001:db8::77]\\commun\nfin",
        &["commun"],
    ),
    (
        "12\\Casque de Zoé@D:\\Comptes\\Hélène Inventée\\x (os error 5)",
        &["casque"],
    ),
    (
        "mot ….zorglub.local:8080/plan)a\\b\\\\\\\\[2001:db8::77]\\commun, vu",
        &["commun"],
    ),
    // Un nom collé devant le lecteur d'un chemin.
    (
        "$/POSTE-INVENTEC:\\Users\\exemple\\Zorglub\nfin",
        &["invente", "zorglub"],
    ),
    (
        "mot..\\\\Casque de ZoéD:\\Comptes\\Hélène Inventée\\x, vu",
        &["casque", "zoé", "inventée"],
    ),
    // Un chemin collé devant un préfixe, ou devant un serveur entre crochets.
    (
        "é\\\\\\\\-zorglub\\\\?\\\\\\Hélène Inventée\\\\plan.txt\"lu=\\Hélène  Inventée, lu\nfin",
        &["zorglub"],
    ),
    (
        "12///zorglub:8080/commun\\/?/\\\\zorglub)\\.\\Hélène  Inventée, lu : lu",
        &["commun"],
    ),
    (
        "/?/\\\\zorglub\"a\\bHélène Inventée\\/?\\\\Mon Dossier Zorglub\\plan.txt : lu",
        &["inventée", "zorglub"],
    ),
    (
        "HKCU\\a.\\\\\\\\0123456789ab\nfiné\\\\\\\\\\\\zorglub\\\\?/\\\\Hélène Inventée\\\\plan.txt (os error 5)",
        &["zorglub", "inventée"],
    ),
    (
        "12\\\\zorglub\\\\?/\\\\Mon Dossier Zorglub\\plan.txt;fin",
        &["zorglub"],
    ),
    ("lu é\\\\\\[2001:db8::77]\\commun\\", &["commun", "2001"]),
    (
        "1://C:\\\\Mon Dossier\\\\Zorglub plan.txt puis a ba\\b.02 00 5E AA BB CC 02:00:5E:DD:EE:FF)é\\\\\\[2001:db8::77]\\commun\"",
        &["zorglub", "commun"],
    ),
];

/// Toutes les formes : le début, ce qui colle, la donnée, et ce qui ne doit pas en rester.
pub fn formes() -> impl Iterator<Item = (&'static str, &'static str, Donnee)> {
    let suites: Vec<_> = COLLES
        .iter()
        .flat_map(|colle| SEULES.iter().chain(RESEAU).map(move |d| (*colle, *d)))
        .collect();
    DEBUTS.iter().flat_map(move |debut| {
        suites
            .clone()
            .into_iter()
            .map(move |(colle, d)| (*debut, colle, d))
    })
}

/// Ce qui reste de la donnée dans le texte nettoyé (en minuscules, hors des empreintes).
pub fn restes(lu: &str, donnee: &Donnee) -> Vec<&'static str> {
    let bas = lu.to_lowercase();
    donnee.1.iter().copied().filter(|p| bas.contains(p)).collect()
}
