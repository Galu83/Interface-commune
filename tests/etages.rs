//! Les étages de la refonte (`docs/ORGANIGRAMME.md`, §2 principe 3, et §10), vérifiés en
//! lisant les fichiers du dépôt :
//! - le **cœur** (`crates/ic-coeur`) ne dépend de rien : ni egui, ni eframe, ni Windows, ni de
//!   `interface-commune` (le sens des dépendances va du dessin et des bords vers le cœur,
//!   jamais l'inverse) ; son code n'appelle ni egui, ni Windows, ni le disque, le réseau,
//!   l'horloge ou le système, et n'a aucun `unsafe` ;
//! - le **dessin** (`src/dessin.rs` aujourd'hui, `src/dessin/` ensuite) n'appelle jamais
//!   Windows : ni `windows::`, ni `unsafe`, ni eframe ;
//! - `unsafe` n'est permis que dans les **bords** (`src/bords/`) et, en attendant qu'ils y
//!   passent, dans les deux modules qui appellent encore Windows aujourd'hui (`horloge`, `zone`).
//!
//! Le compilateur tient déjà le cœur (une crate sans dépendance) ; cet essai le redit, avec
//! un message clair, et tient seul la frontière entre le dessin et les bords, qui vivent dans
//! la même crate.
#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "dans un essai, un échec doit arrêter l'essai"
)]

use std::fs;
use std::path::{Path, PathBuf};

#[path = "commun/imports.rs"]
mod imports_deplies;
use imports_deplies::{est_identifiant, imports};

const RACINE: &str = env!("CARGO_MANIFEST_DIR");
const VERROU: &str = include_str!("../Cargo.lock");

/// Les crates que le cœur ne prend jamais, même pour ses seuls essais.
const INTERDITES_AU_COEUR: [&str; 12] = [
    "egui",
    "eframe",
    "epaint",
    "emath",
    "ecolor",
    "egui_glow",
    "winit",
    "windows",
    "windows-sys",
    "raw-window-handle",
    "skrifa",
    "interface-commune",
];

/// Le texte d'un fichier du dépôt, chemin relatif à sa racine.
fn lire(relatif: &str) -> String {
    let chemin = Path::new(RACINE).join(relatif);
    fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{relatif} illisible : {e}"))
}

/// Tous les fichiers `.rs` sous un dossier (aucun s'il n'existe pas).
fn sources(dossier: &Path) -> Vec<PathBuf> {
    let mut trouves = Vec::new();
    let Ok(entrees) = fs::read_dir(dossier) else {
        return trouves;
    };
    for entree in entrees.flatten() {
        let chemin = entree.path();
        if chemin.is_dir() {
            trouves.extend(sources(&chemin));
        } else if chemin.extension().is_some_and(|e| e == "rs") {
            trouves.push(chemin);
        }
    }
    trouves
}

/// Le code sans ses commentaires (`//…` jusqu'au bout de la ligne, `/* … */`). Un `//` dans une
/// chaîne coupe le reste de la ligne : l'essai voit alors moins, jamais plus.
fn sans_commentaires(texte: &str) -> String {
    let mut code = String::new();
    let mut reste = texte;
    while let Some((avant, commentaire)) = reste.split_once("/*") {
        code.push_str(avant);
        reste = commentaire.split_once("*/").map_or("", |(_, apres)| apres);
    }
    code.push_str(reste);
    code.lines()
        .map(|l| l.split_once("//").map_or(l, |(avant, _)| avant))
        .collect::<Vec<_>>()
        .join("\n")
}

/// `motif` est-il dans `code` comme un mot : rien d'un identifiant juste avant, ni juste après
/// si le motif finit par une lettre (`unsafe` trouve `unsafe {`, pas `unsafe_code`).
fn contient(code: &str, motif: &str) -> bool {
    let fin_en_mot = motif.chars().last().is_some_and(est_identifiant);
    code.match_indices(motif).any(|(i, _)| {
        let (debut, suite) = code.split_at(i);
        let avant = debut.chars().last().is_none_or(|c| !est_identifiant(c));
        let apres = suite.strip_prefix(motif).and_then(|s| s.chars().next());
        avant && (!fin_en_mot || apres.is_none_or(|c| !est_identifiant(c)))
    })
}

/// Les fichiers de `fichiers` qui contiennent un des `motifs`, avec le motif trouvé.
fn fautes(fichiers: &[PathBuf], motifs: &[&str]) -> Vec<String> {
    let mut trouvees = Vec::new();
    for chemin in fichiers {
        let texte = fs::read_to_string(chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
        let code = sans_commentaires(&texte);
        for motif in motifs.iter().filter(|m| contient(&code, m)) {
            let relatif = chemin.strip_prefix(RACINE).unwrap_or(chemin);
            trouvees.push(format!("{} : « {motif} »", relatif.display()));
        }
    }
    trouvees
}

/// Les crates dont dépend `paquet` dans `Cargo.lock` (le graphe résolu par Cargo).
fn dependances_verrouillees(paquet: &str) -> Vec<String> {
    let entete = format!("name = \"{paquet}\"");
    let bloc = VERROU
        .split("[[package]]")
        .find(|b| b.lines().any(|l| l.trim() == entete))
        .unwrap_or_else(|| panic!("{paquet} absent de Cargo.lock"));
    let Some((_, liste)) = bloc.split_once("dependencies = [") else {
        return Vec::new();
    };
    let liste = liste.split_once(']').map_or(liste, |(avant, _)| avant);
    liste
        .split('"')
        .skip(1)
        .step_by(2)
        .filter_map(|d| d.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

#[test]
fn le_coeur_ne_declare_aucune_dependance() {
    let manifeste = lire("crates/ic-coeur/Cargo.toml");
    let mut section = String::new();
    let mut fautes = Vec::new();
    for ligne in manifeste.lines().map(str::trim) {
        if ligne.starts_with('[') {
            section = ligne.to_string();
        } else if section.contains("dependencies") && !ligne.is_empty() && !ligne.starts_with('#') {
            let nom = ligne
                .split(['=', '.', ' '])
                .next()
                .unwrap_or("")
                .trim_matches('"');
            let essais = section == "[dev-dependencies]";
            if !essais || INTERDITES_AU_COEUR.contains(&nom) {
                fautes.push(format!("{section} {ligne}"));
            }
        }
    }
    assert!(
        fautes.is_empty(),
        "le cœur (crates/ic-coeur) ne dépend de rien (ORGANIGRAMME.md, §10) : {fautes:?}"
    );
}

#[test]
fn le_graphe_resolu_va_du_dessin_vers_le_coeur() {
    let du_coeur = dependances_verrouillees("ic-coeur");
    let interdites: Vec<_> = du_coeur
        .iter()
        .filter(|d| INTERDITES_AU_COEUR.contains(&d.as_str()))
        .collect();
    assert!(
        interdites.is_empty(),
        "Cargo.lock : ic-coeur dépend de {interdites:?}"
    );
    let de_la_racine = dependances_verrouillees("interface-commune");
    assert!(
        de_la_racine.iter().any(|d| d == "ic-coeur"),
        "Cargo.lock : interface-commune doit prendre ic-coeur (le sens des étages)"
    );
}

#[test]
fn le_coeur_est_pur() {
    let lib = sans_commentaires(&lire("crates/ic-coeur/src/lib.rs"));
    assert!(
        lib.contains("#![forbid(unsafe_code)]"),
        "ic-coeur : #![forbid(unsafe_code)] manque"
    );
    let fichiers = sources(&Path::new(RACINE).join("crates/ic-coeur/src"));
    assert!(!fichiers.is_empty(), "ic-coeur : aucune source trouvée");
    let motifs = [
        "egui",
        "eframe",
        "epaint",
        "winit",
        "windows::",
        "windows_sys",
        "raw_window_handle",
        "interface_commune",
        "unsafe",
        "extern",
        "#[link",
        "std::fs",
        "std::net",
        "std::env",
        "std::process",
        "std::thread",
        "Instant::now",
        "SystemTime",
    ];
    let trouvees = fautes(&fichiers, &motifs);
    assert!(
        trouvees.is_empty(),
        "le cœur reçoit des faits et rend des décisions, sans egui, Windows, disque, réseau, \
         horloge ni système (ORGANIGRAMME.md, §10) : {trouvees:?}"
    );
}

#[test]
fn le_dessin_n_appelle_pas_windows() {
    let racine = Path::new(RACINE);
    let mut fichiers = sources(&racine.join("src/dessin"));
    let module = racine.join("src/dessin.rs");
    if module.is_file() {
        fichiers.push(module);
    }
    assert!(
        !fichiers.is_empty(),
        "ni src/dessin.rs ni src/dessin/ : l'essai ne verrait rien"
    );
    let motifs = [
        "windows::",
        "windows_sys",
        "unsafe",
        "eframe",
        "winit",
        "raw_window_handle",
    ];
    let trouvees = fautes(&fichiers, &motifs);
    assert!(
        trouvees.is_empty(),
        "le dessin, c'est egui seul, jamais Windows (ORGANIGRAMME.md, §10) : {trouvees:?}"
    );
}

/// Ce que le dessin ne fait pas non plus : lire l'heure, le disque ou l'environnement, lancer un
/// fil ou un programme, ouvrir le réseau, tenir un état global, passer par les bords (`bords`,
/// un mot de chemin : `crate::bords`, `super::super::bords`…) ou leurs façades publiques (les
/// polices : les bords les lisent et les posent dans egui, le dessin les y trouve).
const PAS_DANS_LE_DESSIN: [&str; 31] = [
    "Instant::now",
    "SystemTime",
    "fs::",
    "std::env",
    "std::thread",
    "std::net",
    "std::process",
    "static mut",
    "thread_local",
    "OnceLock",
    "LazyLock",
    "Mutex",
    "RwLock",
    "std::sync::atomic",
    "bords",
    "crate::apparence",
    "crate::polices",
    "crate::sonde",
    "crate::systeme",
    "crate::fenetres",
    "crate::autres_fenetres",
    "crate::zone",
    "crate::horloge",
    "crate::unique",
    "crate::presse_papiers",
    "crate::volet",
    "crate::echelle",
    "crate::verification",
    "crate::toutes_faites",
    "crate::parametres::fenetre",
    "crate::signaler",
];

/// Une exception, qui vaut pour les seules lignes qui la portent : le fichier sous
/// `src/dessin/`, un extrait de la ligne, le motif permis sur cette ligne, la raison.
struct Exception {
    fichier: &'static str,
    ligne: &'static str,
    motif: &'static str,
    raison: &'static str,
}

/// Les seules exceptions, chacune pour une ligne précise.
const EXCEPTIONS_DU_DESSIN: [Exception; 7] = [
    Exception {
        fichier: "parametres/gestes.rs",
        ligne: "self.changer_a(l, cle, titre, avant, apres, Instant::now())",
        motif: "Instant::now",
        raison: "`changer` : le logiciel l'appelle entre deux images, hors du dessin",
    },
    Exception {
        fichier: "parametres/gestes.rs",
        ligne: "self.changer_a_confirmer_a(l, cle, titre, avant, apres, Instant::now())",
        motif: "Instant::now",
        raison: "`changer_a_confirmer` : le logiciel l'appelle entre deux images, hors du dessin",
    },
    Exception {
        fichier: "capture.rs",
        ligne: "std::fs::create_dir_all(d)",
        motif: "fs::",
        raison: "le dossier de l'image PNG que l'appelant demande (bloc I)",
    },
    Exception {
        fichier: "capture.rs",
        ligne: "std::fs::write(chemin, self.png()?)",
        motif: "fs::",
        raison: "écrire l'image PNG à l'endroit que l'appelant demande (bloc I)",
    },
    Exception {
        fichier: "capture.rs",
        ligne: "let polices = crate::bords::systeme::polices::polices()?;",
        motif: "bords",
        raison: "une capture se fait sans fenêtre : elle lit elle-même les polices (bloc I)",
    },
    Exception {
        fichier: "essais.rs",
        ligne: "ctx.set_fonts(crate::bords::systeme::polices::polices_ou_vides());",
        motif: "bords",
        raison: "les essais du dessin posent les polices du PC, comme le font les fenêtres",
    },
    Exception {
        fichier: "essais.rs",
        ligne: "crate::bords::systeme::polices::polices().is_ok()",
        motif: "bords",
        raison: "les essais du dessin savent si les polices du PC sont là",
    },
];

/// Les noms qu'un fichier importe, avec le chemin qu'ils cachent : `use a::b::c;` lie `c` à
/// `a::b::c`, `use a::b as d;` lie `d` à `a::b`, `use a::{self}` lie `a` à `a`.
fn noms_importes(code: &str) -> Vec<(String, String)> {
    imports(code)
        .into_iter()
        .filter_map(|chemin| {
            let (chemin, nom) = match chemin.split_once(" as ") {
                Some((c, n)) => (c.trim().to_string(), n.trim().to_string()),
                None => {
                    let c = chemin.trim().trim_end_matches("::self").to_string();
                    let n = c.rsplit("::").next().unwrap_or("").to_string();
                    (c, n)
                }
            };
            (nom != "*" && nom != "_" && nom.chars().all(est_identifiant) && !nom.is_empty())
                .then_some((nom, chemin))
        })
        .collect()
}

/// La ligne, chaque nom importé remis à son chemin entier : `I::now()` devient
/// `std::time::Instant::now()` après `use std::time::Instant as I;`. Seul un nom qui commence
/// un chemin (`nom::`) est remplacé, jamais la fin d'un autre chemin (`a::nom::`).
fn chemins_entiers(ligne: &str, noms: &[(String, String)]) -> String {
    let mut ligne = ligne.to_string();
    for (nom, chemin) in noms {
        let motif = format!("{nom}::");
        let mut sortie = String::new();
        let mut reste = ligne.as_str();
        while let Some(i) = reste.find(&motif) {
            let (avant, apres) = reste.split_at(i);
            let precedent = avant.chars().last();
            sortie.push_str(avant);
            if precedent.is_none_or(|c| !est_identifiant(c) && c != ':') {
                sortie.push_str(chemin);
                sortie.push_str("::");
            } else {
                sortie.push_str(&motif);
            }
            reste = apres.get(motif.len()..).unwrap_or("");
        }
        sortie.push_str(reste);
        ligne = sortie;
    }
    ligne
}

/// Ce que le dessin écrit de défendu dans `code` (le fichier `relatif`, sous `src/dessin/`) :
/// (le motif, la ligne ou le chemin importé qui le porte), exceptions écartées et notées dans
/// `vues` (leur rang dans [`EXCEPTIONS_DU_DESSIN`]).
fn defendus(relatif: &str, code: &str, vues: &mut Vec<usize>) -> Vec<(&'static str, String)> {
    let noms = noms_importes(code);
    let lignes = code.lines().map(str::trim).map(str::to_string);
    let mut trouves = Vec::new();
    for ligne in lignes.chain(imports(code)) {
        // Un nom renommé ou importé seul ne cache rien : la ligne se lit avec ses chemins entiers.
        let entiere = chemins_entiers(&ligne, &noms);
        for motif in PAS_DANS_LE_DESSIN.iter().filter(|m| contient(&entiere, m)) {
            let permise = EXCEPTIONS_DU_DESSIN
                .iter()
                .position(|e| e.fichier == relatif && e.motif == *motif && ligne.contains(e.ligne));
            match permise {
                Some(rang) => vues.push(rang),
                None if trouves.iter().any(|(m, _)| m == motif) => {}
                None => trouves.push((*motif, ligne.clone())),
            }
        }
    }
    trouves
}

#[test]
fn le_dessin_ne_lit_ni_l_heure_ni_le_disque_ni_l_etat_global() {
    let dessin = Path::new(RACINE).join("src/dessin");
    let mut fichiers = sources(&dessin);
    fichiers.push(Path::new(RACINE).join("src/dessin.rs"));
    let mut trouvees = Vec::new();
    let mut vues = Vec::new();
    for chemin in &fichiers {
        let relatif = chemin.strip_prefix(&dessin).map_or_else(
            |_| "../dessin.rs".to_string(),
            |r| r.to_string_lossy().replace('\\', "/"),
        );
        let code =
            sans_commentaires(&fs::read_to_string(chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}")));
        for (motif, ligne) in defendus(&relatif, &code, &mut vues) {
            trouvees.push(format!("src/dessin/{relatif} : « {motif} » dans « {ligne} »"));
        }
        let statique = code.lines().map(str::trim_start).any(|l| {
            [
                "static ",
                "pub static ",
                "pub(crate) static ",
                "pub(super) static ",
            ]
            .iter()
            .any(|d| l.starts_with(d))
        });
        if statique {
            trouvees.push(format!("src/dessin/{relatif} : « static »"));
        }
    }
    assert!(
        trouvees.is_empty(),
        "le dessin reçoit ce qu'il montre : ni heure, ni disque, ni fil, ni réseau, ni état \
         global, ni bords (ORGANIGRAMME.md, §10) : {trouvees:?}"
    );
    for (rang, e) in EXCEPTIONS_DU_DESSIN.iter().enumerate() {
        assert!(
            vues.contains(&rang),
            "exception qui ne sert plus, à retirer : {} « {} » ({})",
            e.fichier,
            e.ligne,
            e.raison
        );
    }
}

/// Un import groupé ou renommé se déplie ; une exception ne vaut que pour sa ligne.
#[test]
fn les_imports_se_deplient_et_les_exceptions_valent_pour_une_ligne() {
    assert_eq!(
        imports("use crate::{Textes, polices};\npub(crate) use crate::a::{b::{c, d as e}, f};"),
        [
            "crate::Textes",
            "crate::polices",
            "crate::a::b::c",
            "crate::a::b::d as e",
            "crate::a::f"
        ]
    );
    assert!(
        imports("fn refuse() {}").is_empty(),
        "« refuse » n'est pas un `use`"
    );
    let mut vues = Vec::new();
    let code = "let a = Instant::now();\nself.changer_a(l, cle, titre, avant, apres, Instant::now());";
    let trouves = defendus("parametres/gestes.rs", code, &mut vues);
    assert_eq!(trouves, [("Instant::now", "let a = Instant::now();".to_string())]);
    assert_eq!(vues, [0], "la ligne permise est vue, et seulement elle");
    let groupe = "use crate::{Textes,\n    polices};";
    assert_eq!(defendus("signaler.rs", groupe, &mut vues).len(), 1);
}

/// Ce qu'un renommage, un chemin relatif ou une façade cacheraient se voit : l'heure lue sous un
/// autre nom, les bords par `super::super`, une façade publique des bords, un module importé
/// seul puis suivi d'un chemin.
#[test]
fn les_detours_se_voient() {
    let motifs = |code: &str| -> Vec<&str> {
        let mut vues = Vec::new();
        defendus("a.rs", code, &mut vues)
            .into_iter()
            .map(|(m, _)| m)
            .collect()
    };
    assert_eq!(
        motifs("use std::time::Instant as I;\nlet t = I::now();"),
        ["Instant::now"]
    );
    assert_eq!(
        motifs("let p = super::super::bords::systeme::polices();"),
        ["bords"]
    );
    assert_eq!(motifs("use crate::volet::ouvrir;"), ["crate::volet"]);
    assert_eq!(motifs("crate::signaler::ouvrir(&a);"), ["crate::signaler"]);
    assert_eq!(
        motifs("use crate::parametres;\nparametres::fenetre::ouvrir_seuls(a);"),
        ["crate::parametres::fenetre"]
    );
    assert_eq!(motifs("use std::fs as f;\nf::write(a, b);"), ["fs::"]);
    // Ce qui n'est qu'un nom pareil ne compte pas.
    assert!(motifs("use crate::parametres::modele;\nmodele::Valeur::Booleen(true);").is_empty());
    assert!(motifs("let t: std::time::Instant = maintenant;").is_empty());
    assert!(motifs("crate::dessin::signaler::dessiner(ui);").is_empty());
    // Une exception ne vaut que pour sa ligne : une autre ligne des mêmes polices est vue.
    let mut vues = Vec::new();
    let autre = "let d = crate::bords::systeme::polices::dossier();";
    assert_eq!(defendus("essais.rs", autre, &mut vues).len(), 1);
    assert!(vues.is_empty());
}

/// Les procédures `extern "system" fn nom(…) { corps }` du code : leur nom et leur corps (un type
/// `extern "system" fn(…)` n'en est pas une).
fn procedures_de_windows(code: &str) -> Vec<(String, String)> {
    let debut = "extern \"system\" fn ";
    let mut trouvees = Vec::new();
    for (i, _) in code.match_indices(debut) {
        let suite = code.get(i + debut.len()..).unwrap_or("");
        let nom: String = suite.chars().take_while(|c| est_identifiant(*c)).collect();
        let Some(ouverte) = suite.find('{').filter(|_| !nom.is_empty()) else {
            continue;
        };
        let mut profondeur = 0_usize;
        let mut fin = suite.len();
        for (j, c) in suite.char_indices().skip_while(|(j, _)| *j < ouverte) {
            match c {
                '{' => profondeur += 1,
                '}' => {
                    profondeur = profondeur.saturating_sub(1);
                    if profondeur == 0 {
                        fin = j;
                        break;
                    }
                }
                _ => {}
            }
        }
        trouvees.push((nom, suite.get(ouverte..fin).unwrap_or("").to_string()));
    }
    trouvees
}

/// Le corps d'une procédure de Windows commence-t-il par un vrai appel de la garde commune ?
/// Un mot cité dans une chaîne, ou un appel plus loin dans le corps, ne suffit pas : tout ce qui
/// précède l'appel pourrait paniquer sans garde.
fn garde_en_tete(corps: &str) -> bool {
    corps
        .trim_start()
        .strip_prefix('{')
        .is_some_and(|c| c.trim_start().starts_with("sans_panique("))
}

/// Chaque procédure que Windows appelle (`extern "system" fn`, partout dans `src/`, `tests/` et
/// `examples/`, essais compris) commence par un appel à la garde `sans_panique`
/// (`src/bords/garde.rs`, et sa copie dans chaque essai qui n'a pas accès à la bibliothèque) :
/// une panique qui en sortirait arrêterait tout le processus (`docs/SECURITE.md`).
#[test]
fn chaque_procedure_de_windows_passe_par_la_garde() {
    let exemple = "type P = unsafe extern \"system\" fn(u32) -> u32;\n\
        extern \"system\" fn gardee(m: u32) -> u32 { sans_panique(\"x\", 0, || { m }) }\n\
        unsafe extern \"system\" fn nue(m: u32) -> u32 { if m > 0 { 1 } else { 0 } }\n\
        extern \"system\" fn citee(m: u32) -> u32 { let _ = \"sans_panique(\"; m }\n\
        extern \"system\" fn tardive(m: u32) -> u32 { let a = m + 1; sans_panique(\"x\", 0, || a) }";
    let vues = procedures_de_windows(exemple);
    let noms: Vec<&str> = vues.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(noms, ["gardee", "nue", "citee", "tardive"]);
    let gardees: Vec<bool> = vues.iter().map(|(_, c)| garde_en_tete(c)).collect();
    assert_eq!(gardees, [true, false, false, false]);

    let mut toutes = 0;
    let mut sans_garde = Vec::new();
    for dossier in ["src", "tests", "examples"] {
        for chemin in sources(&Path::new(RACINE).join(dossier)) {
            let texte = fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
            let relatif = chemin
                .strip_prefix(RACINE)
                .unwrap_or(&chemin)
                .display()
                .to_string();
            for (nom, corps) in procedures_de_windows(&sans_commentaires(&texte)) {
                toutes += 1;
                if !garde_en_tete(&corps) {
                    sans_garde.push(format!("{relatif} : {nom}"));
                }
            }
        }
    }
    assert!(
        toutes > 0,
        "aucune procédure de Windows trouvée : l'essai ne verrait rien"
    );
    assert!(
        sans_garde.is_empty(),
        "une procédure que Windows appelle commence par `sans_panique(` : {sans_garde:?}"
    );
}

/// Les modules qui appellent Windows aujourd'hui, hors de `src/bords/`. Chacun sort de cette
/// liste quand son bloc (M, J) le range dans les bords ; la liste finit vide. `echelle` et
/// `systeme` en sont sortis au bloc L, `horloge` et `zone` au bloc M.
const UNSAFE_EN_ATTENDANT: [&str; 0] = [];

#[test]
fn unsafe_seulement_dans_les_bords() {
    let src = Path::new(RACINE).join("src");
    let bords = src.join("bords");
    let fichiers: Vec<_> = sources(&src)
        .into_iter()
        .filter(|f| !f.starts_with(&bords))
        .filter(|f| {
            let relatif = f
                .strip_prefix(&src)
                .unwrap_or(f)
                .to_string_lossy()
                .replace('\\', "/");
            !UNSAFE_EN_ATTENDANT.contains(&relatif.as_str())
        })
        .collect();
    let trouvees = fautes(&fichiers, &["unsafe"]);
    assert!(
        trouvees.is_empty(),
        "`unsafe` n'est permis que dans src/bords/ (ORGANIGRAMME.md, §2) : {trouvees:?}"
    );
}

/// C-126, C-127 : l'icône seule est une zone à une icône. L'écoute du thème et la surveillance
/// d'un message reçu pendant l'attente se posent donc une seule fois, dans la zone ; reposées
/// dans l'icône seule, chaque message y compterait double.
#[test]
fn l_ecoute_de_la_fenetre_cachee_se_pose_une_seule_fois() {
    let racine = Path::new(RACINE);
    let fichiers: Vec<_> = sources(&racine.join("src"))
        .into_iter()
        // La sonde, où `traitement` est écrit et essayé.
        .filter(|f| !f.starts_with(racine.join("src/bords/sonde")))
        .collect();
    for appel in ["message_de_windows(", "ecouter_windows(", "sonde::traitement("] {
        let mut ou = Vec::new();
        for chemin in &fichiers {
            let texte = fs::read_to_string(chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
            let relatif = chemin.strip_prefix(racine).unwrap_or(chemin);
            let appels = sans_commentaires(&texte)
                .lines()
                .filter(|l| contient(l, appel) && !contient(l, "fn"))
                .count();
            ou.extend(vec![relatif.to_string_lossy().replace('\\', "/"); appels]);
        }
        assert_eq!(ou, ["src/bords/icone/zone.rs"], "{appel}…) : une seule fois");
    }
}

/// Le seul lanceur de fils, relatif à `src/` : chaque fil y prend son nom et un
/// lancement refusé y est noté au journal.
const LANCEUR: &str = "bords/lanceur.rs";

/// Un fichier d'essais (relatif à `src/`, en `/`) : dans un dossier `essais`, ou nommé
/// `essais…` ou `tests.rs`.
fn est_un_essai(relatif: &str) -> bool {
    let mut parties = relatif.split('/').rev();
    let fichier = parties.next().unwrap_or("");
    fichier.starts_with("essais") || fichier == "tests.rs" || parties.any(|d| d == "essais")
}

/// Le code sans ses essais écrits dans le fichier même : tout ce qui suit le premier
/// `#[cfg(test)]` posé sur un module (`mod … {`, toujours à la fin du fichier).
fn sans_essais(code: &str) -> &str {
    code.match_indices("#[cfg(test)]")
        .find(|(i, m)| {
            let suite = code.get(i + m.len()..).unwrap_or("").trim_start();
            suite.starts_with("mod ") && suite.lines().next().is_some_and(|l| l.contains('{'))
        })
        .map_or(code, |(i, _)| code.get(..i).unwrap_or(code))
}

/// Aucun fil n'est lancé dans `src/` hors du lanceur commun (les essais exceptés) :
/// ni `thread::spawn`, ni `Builder::new`, ni `thread::scope`.
#[test]
fn les_fils_passent_par_le_lanceur() {
    let src = Path::new(RACINE).join("src");
    assert!(
        src.join(LANCEUR).is_file(),
        "{LANCEUR} absent : l'essai ne verrait rien"
    );
    let mut trouvees = Vec::new();
    for chemin in sources(&src) {
        let relatif = chemin
            .strip_prefix(&src)
            .unwrap_or(&chemin)
            .to_string_lossy()
            .replace('\\', "/");
        if relatif == LANCEUR || est_un_essai(&relatif) {
            continue;
        }
        let texte = fs::read_to_string(&chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
        let code = sans_commentaires(&texte);
        let code = sans_essais(&code);
        for motif in ["thread::spawn", "Builder::new", "thread::scope"] {
            if contient(code, motif) {
                trouvees.push(format!("src/{relatif} : « {motif} »"));
            }
        }
    }
    assert!(
        trouvees.is_empty(),
        "un fil se lance par `crate::bords::lanceur::lancer` (src/{LANCEUR}), qui le nomme et note \
         l'échec au journal : {trouvees:?}"
    );
}

#[test]
fn les_essais_sont_reconnus() {
    assert!(est_un_essai("bords/sonde/essais.rs"));
    assert!(est_un_essai("bords/sonde/essais/repos.rs"));
    assert!(est_un_essai("bords/icone/essais_horloge.rs"));
    assert!(est_un_essai("bords/fenetres/toutes_faites/tests.rs"));
    assert!(!est_un_essai("bords/sonde.rs"));
    let code = "fn f() {}\n#[cfg(test)]\nmod essais {\n    fn g() { std::thread::spawn(|| ()); }\n}\n";
    assert_eq!(sans_essais(code), "fn f() {}\n");
    let garde = "#[cfg(test)]\nfn seulement_aux_essais() {}\nfn h() {}\n";
    assert_eq!(
        sans_essais(garde),
        garde,
        "un `#[cfg(test)]` hors d'un module ne coupe rien"
    );
    assert!(!contient("egui::UiBuilder::new()", "Builder::new"));
    assert!(contient("std::thread::Builder::new()", "Builder::new"));
}

#[test]
fn le_motif_est_un_mot() {
    assert!(contient("unsafe { f() }", "unsafe"));
    assert!(!contient("#![forbid(unsafe_code)]", "unsafe"));
    assert!(contient("use windows::Win32;", "windows::"));
    assert!(!contient("theme::choix_windows::lire", "windows::"));
    assert!(!contient(
        &sans_commentaires("// egui\n/* eframe */ let a = 1;"),
        "egui"
    ));
    assert!(!contient(&sans_commentaires("/* eframe */ let a = 1;"), "eframe"));
}
