//! Une option (`--serial`) comparée au même mot sans tiret (`serial`), au hasard.

use proptest::prelude::*;

use super::super::*;

/// Ce qui peut suivre le mot d'une option, tiré au hasard ; les trois secrets se comptent.
const SECRETS_TIRES: [&str; 3] = ["zorglub", "vouivre", "4c530001234"];
const DERRIERE: [&str; 40] = [
    "zorglub",
    "vouivre",
    "4c530001234",
    "zorglub",
    "vouivre",
    "4c530001234",
    " ",
    " ",
    " ",
    " ",
    ":",
    ":",
    "=",
    "\n",
    "\n",
    "\"",
    "\"",
    "'",
    ",",
    ";",
    "|",
    "(",
    ")",
    "[",
    "]",
    "-",
    "--",
    "_",
    ".",
    "\t",
    "id",
    "number",
    "n°",
    "key",
    "serial",
    "clé",
    "--token",
    "--api-key",
    "ab",
    "12",
];

/// Combien de fois `secret` se lit dans `texte`.
fn lus(texte: &str, secret: &str) -> usize {
    texte.to_lowercase().matches(secret).count()
}

/// Les secrets qu'une option laisse lire et que le même mot sans tiret cache, hors de l'exception.
///
/// L'exception (`docs/DECISIONS.md`, n° 31) : au premier passage, le mot sans tiret n'annonce rien non
/// plus ; c'est la marque d'un autre mot, posée à ce passage, qui le fait annoncer au suivant. L'option,
/// elle, a déjà pris sa valeur : le secret qui se lit vient derrière la marque de celle-ci. Un essai fixe
/// la montre (`une_option_a_deja_sa_valeur_quand_une_marque_fait_annoncer_le_mot`).
fn caches_moins(guillemet: &str, mot: &str, suite: &str) -> Vec<&'static str> {
    let (caches, sel) = (Caches::default(), Sel::new([7; 16]));
    let ligne = |tiret: &str| format!("app {guillemet}{tiret}{mot}{suite}");
    let propre = |tiret: &str| nettoyer(&ligne(tiret), &caches, &sel).texte().to_string();
    let (mot_seul, option) = (propre(""), propre("--"));
    let premier = un_passage(&visibles(&ligne("")), &caches, &sel);
    let derriere_une_marque = |s: &str| {
        let option = option.to_lowercase();
        option
            .find("#numéro-")
            .is_some_and(|marque| Some(marque) < option.find(s))
    };
    SECRETS_TIRES
        .into_iter()
        .filter(|s| lus(&option, s) > lus(&mot_seul, s))
        .filter(|s| lus(&option, s) > lus(&premier, s) || !derriere_une_marque(s))
        .collect()
}

/// La valeur donnée à une option, qu'aucune suite tirée ne contient.
const VALEUR: &str = "tarasque";

/// Quatre fois les tirages d'ordinaire : l'ordre inverse de `valeur_annoncee` (l'option lue avant le
/// mot) ne se voit qu'une fois sur mille à trois mille environ.
fn tirages() -> ProptestConfig {
    let ordinaires = super::tirages();
    ProptestConfig {
        cases: ordinaires.cases.max(16_384),
        ..ordinaires
    }
}

proptest! {
    #![proptest_config(tirages())]

    /// Une option ne laisse jamais lire plus que le même mot sans tiret, hors de l'exception que
    /// `caches_moins` décrit ; et la valeur écrite derrière elle ne se lit pas, quoi qui la suive.
    #[test]
    fn une_option_ne_cache_jamais_moins_que_le_mot(
        mot in prop::sample::select(ANNONCEURS.map(|a| a.mot).to_vec()),
        guillemet in prop::sample::select(vec!["", "", "\"", "'"]),
        suite in prop::collection::vec(prop::sample::select(DERRIERE.to_vec()), 0..9),
        signe in prop::sample::select(vec![" ", "=", ":", " = ", ": "]),
        autour in prop::sample::select(vec!["", "\"", "'"]),
    ) {
        let suite = suite.concat();
        let moins = caches_moins(guillemet, mot, &suite);
        prop_assert!(moins.is_empty(), "{moins:?} : {guillemet}--{mot}{suite:?}");
        let texte = format!("app {guillemet}--{mot}{signe}{autour}{VALEUR}{autour}{suite}");
        let lu = nettoyer(&texte, &Caches::default(), &Sel::new([7; 16])).texte().to_string();
        prop_assert_eq!(lus(&lu, VALEUR), 0, "{:?} → {:?}", texte, lu);
    }
}
