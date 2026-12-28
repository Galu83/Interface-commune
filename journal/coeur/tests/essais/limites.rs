//! Les chemins d'Unix qui se lisent encore sont écrits deux fois : en détail dans `docs/SECURITE.md`,
//! en tableau dans `journal/LISEZ-MOI.md`. Une forme ajoutée d'un seul côté laisserait croire à un
//! projet qu'elle est cachée. L'essai compare les formes seules : ni ce qui en reste (tout ou la fin),
//! ni ce que le nettoyage en fait vraiment (`chemins.rs`).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Ce que les points de `docs/SECURITE.md` citent sans que ce soit une forme qui se lit : ce qui part
/// en entier, le résultat d'un nettoyage, un signe, un nom du code.
const PAS_UNE_FORME: [&str; 12] = [
    "~/",
    "/home/",
    "/etc/NetworkManager",
    "/dev/disk/by-…",
    "/dev/mapper",
    "file:///media/nom/Mon Disque/x",
    r"\/tmp\/x",
    "<adresse> Disque/x",
    "<chemin> \"x\"",
    r"-v /data/%USERPROFILE%\…:30:00 y",
    "RACINES",
    "a:",
];

/// Les signes que les deux listes citent seuls.
const SIGNES: [&str; 7] = ["/", r"\", ":", "\"", "<", ">", "|"];

/// Le morceau de `texte` entre `debut` (compris) et `fin`.
fn entre<'a>(texte: &'a str, debut: &str, fin: &str) -> &'a str {
    let i = texte
        .find(debut)
        .unwrap_or_else(|| panic!("introuvable : {debut}"));
    let reste = &texte[i..];
    &reste[..reste.find(fin).unwrap_or_else(|| panic!("introuvable : {fin}"))]
}

/// Ce qui est écrit entre accents graves.
fn formes(texte: &str) -> impl Iterator<Item = String> {
    texte.split('`').skip(1).step_by(2).map(|f| f.replace(r"\|", "|"))
}

#[test]
fn les_deux_listes_des_chemins_d_unix_qui_se_lisent_sont_la_meme() {
    let racine = std::env::var_os("CARGO_MANIFEST_DIR").unwrap();
    let lire = |nom: &str| fs::read_to_string(Path::new(&racine).join("../..").join(nom)).unwrap();

    let securite = lire("docs/SECURITE.md");
    let detail: BTreeSet<String> = entre(
        &securite,
        "  - **un chemin d'Unix**, dans",
        "\n  - derrière « S/N »",
    )
    .split("\n    - ")
    .skip(1)
    // Le point « à l'inverse » dit ce qui se cache.
    .filter(|point| !point.starts_with("à l'inverse"))
    .inspect(|point| {
        assert!(
            point.starts_with("*en entier*") || point.starts_with("*la fin*"),
            "un point de SECURITE.md au début inconnu : {point}"
        );
    })
    .flat_map(formes)
    .filter(|f| !PAS_UNE_FORME.contains(&f.trim()) && !SIGNES.contains(&f.trim()))
    .collect();

    let lisez_moi = lire("journal/LISEZ-MOI.md");
    let tableau: BTreeSet<String> = entre(&lisez_moi, "| Écrit ainsi |", "\n\n")
        .lines()
        .skip(2)
        // La première colonne ; `\|` est un signe, pas la fin d'une colonne.
        .flat_map(|ligne| formes(ligne[1..].split(" | ").next().unwrap()).collect::<Vec<_>>())
        .filter(|f| !SIGNES.contains(&f.trim()))
        .collect();

    assert!(
        detail.len() > 40,
        "la liste de SECURITE.md ne se lit plus : {detail:?}"
    );
    let ecart: Vec<_> = detail.symmetric_difference(&tableau).collect();
    assert!(ecart.is_empty(), "dans une seule des deux listes : {ecart:#?}");
}
