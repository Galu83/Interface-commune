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

/// Les secrets qu'une option laisse lire et que le même mot sans tiret cache, hors des deux exceptions
/// (`docs/DECISIONS.md`, n° 31), que deux essais fixes montrent.
///
/// L'une (`une_option_a_deja_sa_valeur_quand_une_marque_fait_annoncer_le_mot`) : au premier passage, le
/// secret se lit aussi sans tiret ; c'est la marque d'un autre mot, posée à ce passage, qui fait annoncer
/// au suivant le mot, ou ce que l'option avait pris pour valeur. L'option, elle, a déjà pris celle-ci : le
/// secret qui se lit vient derrière sa marque.
///
/// L'autre (`une_option_laisse_lire_ce_qui_suit_son_groupe`) : l'option prend le groupe donné derrière la
/// virgule d'une liste, et lui seul. Elle ne laisse alors rien lire de plus que `SN`, qui le prend aussi.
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
    let sn = nettoyer(&format!("app {guillemet}SN{suite}"), &caches, &sel)
        .texte()
        .to_string();
    let groupe = groupe_derriere_une_virgule(suite);
    SECRETS_TIRES
        .into_iter()
        .filter(|s| lus(&option, s) > lus(&mot_seul, s))
        .filter(|s| lus(&option, s) > lus(&premier, s) || !derriere_une_marque(s))
        .filter(|s| !groupe || lus(&option, s) > lus(&sn, s) || !derriere_une_marque(s))
        .collect()
}

/// La `suite` d'un mot ferme-t-elle son guillemet, puis ouvre-t-elle un groupe derrière une virgule
/// (`", (…`) ? Lu ici sans le code du nettoyage, que l'essai vérifie.
fn groupe_derriere_une_virgule(suite: &str) -> bool {
    let sans = |texte: &str, signes: &str| texte.trim_start_matches(|x| signes.contains(x)).to_string();
    let blancs = " \t_-.";
    let nom = sans(&sans(&sans(suite, blancs), ")]"), blancs);
    let derriere = sans(&nom, "\"'");
    derriere != nom
        && sans(&derriere, blancs)
            .strip_prefix(',')
            .is_some_and(|x| sans(x, " \t").starts_with(['(', '[', '{']))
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

    /// Une option ne laisse jamais lire plus que le même mot sans tiret, hors des deux exceptions que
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

/// Ce que `caches_moins` excuse, et rien de plus large : le groupe derrière la virgule d'une liste, pas
/// une parenthèse derrière un blanc ou un signe.
#[test]
fn seul_un_groupe_derriere_une_virgule_est_excuse() {
    assert!(caches_moins("\"", "clé", "\", (4c530001234) : zorglub").is_empty());
    assert!(groupe_derriere_une_virgule("\" , ['ab'] zorglub"));
    for suite in [
        " (ab) : zorglub",
        "\": (ab) zorglub",
        ", (ab) zorglub",
        "\", ab (zorglub)",
    ] {
        assert!(!groupe_derriere_une_virgule(suite), "{suite:?}");
    }
}
