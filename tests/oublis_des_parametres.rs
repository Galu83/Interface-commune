//! Ce qu'on oublie en ajoutant une carte aux pages communes des Paramètres, et que ni l'écran ni la
//! compilation ne montrent (changements types, `docs/ORGANIGRAMME.md`, §15) :
//! - un interrupteur qui coupe une protection, sans `dessin::sensible` : un autre programme pourrait
//!   la couper (C-145, `docs/SECURITE.md`) ;
//! - les mots de recherche de la carte : « Rechercher un paramètre » ne la trouverait pas.
//!
//! Ces essais lisent le code. Hors de portée : un réglage qui coupe une protection par autre chose
//! qu'un interrupteur (un menu, un bouton), et les pages d'un logiciel.

#![allow(
    clippy::expect_used,
    clippy::panic,
    reason = "dans un essai, un échec doit arrêter l'essai"
)]

use std::fs;
use std::path::Path;

#[path = "commun/sources.rs"]
mod sources;
use sources::sources;
#[path = "commun/code_lu.rs"]
mod code_lu;
use code_lu::{code_seul, dans_sensible, mot_seul};

/// Les interrupteurs ordinaires : (fichier, fonction qui le dessine, raison). Les mettre ici, c'est
/// dire qu'un autre programme peut les changer sans danger ; un interrupteur qui coupe une
/// protection ou donne un accès se met dans `sensible`.
const ORDINAIRES: [(&str, &str, &str); 3] = [
    (
        "general.rs",
        "demarrage",
        "démarrer avec Windows : ne coupe ni ne donne rien",
    ),
    (
        "general.rs",
        "notifications",
        "des messages d'information seulement",
    ),
    (
        "general.rs",
        "journal_detaille",
        "un journal de plus, nettoyé comme l'autre, et qui s'éteint seul",
    ),
];

/// Les titres qui n'ont pas de mot de recherche : deux questions, montrées après un clic, et le
/// titre de section « Réglages », qui vaudrait pour toutes les pages.
const SANS_MOT: [&str; 3] = ["effacer_journal_question", "retablir_question", "reglages"];

/// Les fichiers des pages communes : leur nom, et leur code seul.
fn pages() -> Vec<(String, String)> {
    let dossier = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/dessin/parametres");
    let mut fichiers = sources(&dossier);
    fichiers.push(dossier.with_extension("rs"));
    fichiers
        .iter()
        .map(|chemin| {
            let nom = chemin.file_name().expect("un nom").to_string_lossy();
            let texte = fs::read_to_string(chemin).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
            (nom.into_owned(), code_seul(&texte))
        })
        .collect()
}

/// Les fonctions de ce code qui dessinent un interrupteur hors de `sensible`, une fois par
/// interrupteur. Un import n'en est pas un, sauf s'il lui donne un autre nom.
fn interrupteurs_sans_garde(code: &str) -> Vec<String> {
    let trouves = ["interrupteur", "interrupteur_ecrit"]
        .into_iter()
        .flat_map(|nom| mot_seul(code, nom).map(move |i| (i, nom.len())));
    trouves
        .filter(|&(i, longueur)| {
            let (avant, suite) = code.split_at(i);
            let instruction = avant.rsplit(';').next().unwrap_or("").trim_start();
            let renomme = suite.split_at(longueur).1.trim_start().starts_with("as ");
            let importe = instruction.starts_with("use ") && !renomme;
            !importe && !dans_sensible(code, i)
        })
        .map(|(i, _)| {
            let avant = code.split_at(i).0;
            let fonction = avant.rsplit("fn ").next().filter(|_| avant.contains("fn "));
            let nom = fonction.and_then(|f| f.split(['(', '<']).next());
            nom.unwrap_or("hors d'une fonction").trim().to_string()
        })
        .collect()
}

#[test]
fn aucun_interrupteur_oublie() {
    let mut trouves: Vec<(String, String)> = Vec::new();
    for (fichier, code) in pages() {
        let fonctions = interrupteurs_sans_garde(&code);
        trouves.extend(fonctions.into_iter().map(|f| (fichier.clone(), f)));
    }
    // Chaque ligne de la liste ne sert qu'une fois.
    for (fichier, fonction, _) in ORDINAIRES {
        let rang = trouves.iter().position(|(a, b)| a == fichier && b == fonction);
        let rang =
            rang.unwrap_or_else(|| panic!("plus d'interrupteur ordinaire dans {fichier}, `{fonction}`"));
        trouves.remove(rang);
    }
    assert!(
        trouves.is_empty(),
        "interrupteur hors de `dessin::sensible` : s'il coupe une protection ou donne un accès, \
         l'entourer de `sensible(ui, |ui| …)` ; sinon l'ajouter à ORDINAIRES avec sa raison : {trouves:?}"
    );
}

#[test]
fn un_interrupteur_oublie_se_voit() {
    let fautif = "fn carte<'a>(ui: &mut Ui) { f(a); interrupteur_ecrit(ui, p, t, &mut v); }";
    assert_eq!(interrupteurs_sans_garde(fautif), ["carte"]);
    for (code, attendu) in [
        (
            "fn a() { interrupteur(ui); }\nfn b() { interrupteur(ui); }",
            &["a", "b"][..],
        ),
        ("fn a() { sensible(ui, f); interrupteur(ui); }", &["a"]),
        (
            "fn a() { sensible(ui, |ui| interrupteur_ecrit(ui, p, t, &mut v)); }",
            &[],
        ),
        ("use crate::dessin::{self, interrupteur_ecrit, sensible};", &[]),
        (
            "use crate::dessin::{self, interrupteur as i};",
            &["hors d'une fonction"],
        ),
        ("fn a() { poser(ui, interrupteur); }", &["a"]),
    ] {
        assert_eq!(interrupteurs_sans_garde(code), attendu, "{code}");
    }
}

/// Les textes `t.<nom>` donnés comme titre, juste après une icône (`icones::X, t.nom`) ou à
/// `titre_section(ui, t.nom)`.
fn titres(code: &str) -> Vec<String> {
    let apres_icone = code.split("icones::").skip(1).filter_map(|s| s.split_once(','));
    let sections = code.split("titre_section(ui,").skip(1).map(|s| ("", s));
    apres_icone
        .filter(|(icone, _)| icone.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
        .chain(sections)
        .filter_map(|(_, suite)| suite.trim_start().strip_prefix("t."))
        .filter_map(|suite| suite.split(|c: char| !c.is_alphanumeric() && c != '_').next())
        .map(str::to_string)
        .collect()
}

/// Chaque carte et chaque section des pages communes se trouve par la recherche : son titre est
/// dans les mots de sa page (`ic_coeur::parametres`, `PageCommune::page`).
#[test]
fn chaque_carte_a_son_mot_de_recherche() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mots = fs::read_to_string(racine.join("crates/ic-coeur/src/parametres/pages.rs"));
    let mots = code_seul(&mots.expect("pages.rs"));
    let mut vus = 0;
    for (fichier, code) in pages() {
        // Les bulles et la navigation ne sont pas des cartes d'une page.
        if !["general.rs", "mise_a_jour.rs", "a_propos.rs"].contains(&fichier.as_str()) {
            continue;
        }
        for titre in titres(&code) {
            vus += 1;
            let connu = mot_seul(&mots, &titre).next().is_some();
            assert!(
                connu || SANS_MOT.contains(&titre.as_str()),
                "{fichier} : `t.{titre}` manque aux mots de recherche de sa page (pages.rs)"
            );
        }
    }
    assert!(vus > 10, "l'essai ne reconnaît plus les cartes : {vus} titres");
}

#[test]
fn les_titres_se_lisent_dans_le_code() {
    let code = "carte(ui, p, icones::JOURNAL,\n    t.journal,\n    t.autre);\n\
                titre_section(ui, t.remise_a_zero); bouton(ui, p, Some(icones::X), t.non);";
    assert_eq!(titres(code), ["journal", "remise_a_zero"]);
}
