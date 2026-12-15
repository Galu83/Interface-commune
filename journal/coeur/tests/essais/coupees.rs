//! Une donnée cachée seule l'est encore collée derrière autre chose : jamais une règle n'en retire
//! la moitié en laissant l'autre. La liste écrite est dans `formes.rs` ; ici, elle est vérifiée, et
//! la même règle tirée au hasard.

use proptest::prelude::*;

use super::formes::{DECLAREES, Donnee, RESEAU, TROUVEES, formes, restes};
use super::{propre, sans_codes};

/// Ce qui reste lisible, et pourquoi ; aussi dans `docs/SECURITE.md`, « Ce qui n'est pas couvert ».
/// `devant` est tout ce qui précède la donnée.
fn exception(devant: &str, donnee: &str) -> Option<&'static str> {
    let mot = |t: &str| t.ends_with(char::is_alphanumeric);
    if mot(devant) {
        return Some("collée à une lettre ou à un chiffre");
    }
    let separe = |x: char| matches!(x, '\\' | '/');
    let seul = devant.trim_end_matches(separe);
    let serveur = donnee.starts_with(separe) && !donnee.starts_with(r"\\?");
    if serveur && mot(seul) {
        return Some("un serveur derrière un mot");
    }
    (donnee.starts_with("192.") && devant.strip_suffix('.').is_some_and(mot))
        .then_some("une adresse IPv4 derrière un mot et son point")
}

/// Toutes les formes de la liste, sauf les exceptions nommées ; et chacune d'elles sert encore.
#[test]
fn rien_ne_reste_d_une_donnee_collee() {
    let (mut fautes, mut servies) = (Vec::new(), std::collections::BTreeSet::new());
    for (debut, colle, donnee) in formes() {
        let devant = format!("{debut}{colle}");
        let texte = format!("{devant}{}", donnee.0);
        let lu = sans_codes(&propre(&texte));
        if restes(&lu, &donnee).is_empty() {
            continue;
        }
        match exception(&devant, donnee.0) {
            Some(pourquoi) => _ = servies.insert(pourquoi),
            None => fautes.push(format!("{texte:?} → {lu:?}")),
        }
    }
    assert!(
        fautes.is_empty(),
        "{} fautes :\n{}",
        fautes.len(),
        fautes.join("\n")
    );
    assert_eq!(servies.len(), 3, "une exception ne sert plus : {servies:?}");
}

/// Ce que le hasard a trouvé une fois ne revient pas.
#[test]
fn ce_que_le_hasard_a_trouve_ne_revient_pas() {
    let fautes: Vec<_> = TROUVEES
        .iter()
        .map(|d| (d, sans_codes(&propre(d.0))))
        .filter(|(d, lu)| !restes(lu, d).is_empty())
        .collect();
    assert!(fautes.is_empty(), "{fautes:#?}");
    // Une forme déclarée qui se cacherait maintenant change de liste.
    for d in DECLAREES {
        assert!(!restes(&sans_codes(&propre(d.0)), d).is_empty(), "{d:?}");
    }
}

/// Les données de la liste sont bien cachées seules : sans cela, l'essai d'au-dessus ne dirait rien.
#[test]
fn chaque_donnee_est_cachee_seule() {
    for (debut, colle, donnee) in formes().filter(|(debut, colle, _)| debut.is_empty() && colle.is_empty()) {
        let lu = sans_codes(&propre(&format!("{debut}{colle}{}", donnee.0)));
        assert!(restes(&lu, &donnee).is_empty(), "{:?} → {lu:?}", donnee.0);
    }
    assert!(RESEAU.iter().all(|d: &Donnee| d.0.starts_with(['\\', '/'])));
}

/// Un début au hasard : des mots, des blancs et des signes, sans ce qui ferait de la donnée la
/// suite d'un autre mot (`@`, `%20`).
fn debut() -> impl Strategy<Value = String> {
    let morceau = prop::sample::select(vec![
        "mot", "x", "12", "é", " ", "\u{a0}", "\n", ".", "..", "...", "…", "%", "%%", "%NOM%", "?", "??",
        "!", ",", ";", ":", "=", "(", ")", "[", "]", "{", "}", "<", ">", "|", "«", "»", "\"", "'", "`", "-",
        "_", "~", "*", "#", "&", "+", "$", "^", "\\", "\\\\", "/", "//", "C:\\", "x\\y", "😀",
    ]);
    prop::collection::vec(morceau, 0..6).prop_map(|m| m.concat())
}

/// Une donnée au hasard de chaque famille ; tous ses mots privés commencent par `qz`, ou sont des
/// paires qu'aucun début n'écrit.
fn donnee() -> impl Strategy<Value = (String, Vec<String>)> {
    let mot = "qz[a-z]{3,6}";
    // Pas de tabulation : Windows n'en veut pas dans un nom, elle sépare deux champs.
    let blanc = prop::sample::select(vec![" ", "  ", "\u{a0}", "\u{2007}"]);
    let sep = prop::sample::select(vec!["\\", "\\\\"]);
    let qz = || vec!["qz".to_string()];
    prop_oneof![
        // Un chemin réseau, d'un mot ou d'un nom à blancs.
        (mot, mot, sep.clone()).prop_map(move |(a, b, s)| (format!("\\\\{a}{s}{b}.txt"), qz())),
        (mot, mot, mot, blanc.clone(), sep.clone())
            .prop_map(move |(a, b, d, e, s)| (format!("\\\\{a}{e}{b}{s}{d}.txt"), qz())),
        mot.prop_map(move |a| (format!("\\\\{a}"), qz())),
        // Un lecteur.
        ("[C-Z]", mot, mot, blanc, sep)
            .prop_map(move |(l, a, b, e, s)| (format!("{l}:{s}{a}{e}{b}.txt"), qz())),
        // Un nom connu, en plusieurs mots.
        prop::sample::select(vec![
            "Hélène Inventée",
            "helene_inventee",
            "HÉLÈNE  INVENTÉE",
            "Casque de Zoé"
        ])
        .prop_map(|n| {
            let mots = n.to_lowercase();
            let mots = mots.split([' ', '_']).filter(|m| m.len() > 2).map(String::from);
            (n.to_string(), mots.collect())
        }),
        // Une adresse matérielle.
        (
            prop::array::uniform6("[a-f][0-9]"),
            prop::sample::select(vec![":", "-", " ", "\u{a0}"])
        )
            .prop_map(|(p, s)| (p.join(s), p.to_vec())),
    ]
}

proptest! {
    #![proptest_config(super::proprietes::tirages())]

    /// La règle elle-même : quel que soit ce qui est collé devant, aucune moitié ne reste.
    #[test]
    fn une_donnee_collee_n_est_jamais_coupee(
        debut in debut(),
        colle in prop::sample::select(vec!["", "\\", "\\\\", "/", "//"]),
        (donnee, prives) in donnee(),
    ) {
        let devant = format!("{debut}{colle}");
        prop_assume!(exception(&devant, &donnee).is_none());
        let texte = format!("{devant}{donnee}");
        let lu = sans_codes(&propre(&texte));
        let bas = lu.to_lowercase();
        prop_assert!(!prives.iter().any(|p| bas.contains(p.as_str())), "{:?} → {:?}", texte, lu);
    }
}
