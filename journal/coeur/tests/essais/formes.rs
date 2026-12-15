//! Les formes d'une donnée privée collée derrière autre chose, et la règle qu'elles gardent : une
//! donnée cachée seule l'est encore derrière n'importe quel début.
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

/// Toutes les formes : le début, ce qui colle, la donnée, et ce qui ne doit pas en rester.
pub fn formes() -> impl Iterator<Item = (&'static str, &'static str, Donnee)> {
    let seules = COLLES
        .iter()
        .flat_map(|colle| SEULES.iter().map(move |d| (*colle, *d)));
    let suites: Vec<_> = seules.chain(RESEAU.iter().map(|d| ("", *d))).collect();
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
