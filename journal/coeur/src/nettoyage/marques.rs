//! Les marques que pose le nettoyage : reconnues, elles passent telles quelles. Sans cela,
//! nettoyer deux fois changerait encore le message (un nom à cacher peut s'appeler « adresse »).

use super::DossierDuProfil;
use crate::texte::{a, avant, ecrit, lettre, separe};

/// À la place d'une adresse.
pub(super) const ADRESSE: &str = "<adresse>";
/// À la place d'un chemin réseau.
pub(super) const RESEAU: &str = "<réseau>";
/// À la place d'un chemin sans lecteur.
pub(super) const CHEMIN: &str = "<chemin>";
/// À la place d'une heure (dans le rapport seulement).
pub(crate) const HEURE: &str = "<heure>";
/// À la place d'une date (dans le rapport seulement).
pub(crate) const DATE: &str = "<date>";
/// La suite d'un chemin.
pub(super) const SUITE: &str = r"\…";

/// Les marques qui s'écrivent toujours de même. Une marque neuve s'ajoute ici : sans cela, elle
/// serait reprise au second nettoyage, et `verifier` (les essais) le verrait.
pub(crate) const MARQUES: [&str; 5] = [ADRESSE, RESEAU, CHEMIN, HEURE, DATE];

/// Ce qui précède l'empreinte d'un nom.
const NOM: &str = "<nom#";
/// Ce qui précède l'empreinte d'un numéro, ou d'un appareil. Pas de `<` : posée avant que les
/// chemins et les adresses soient cherchés, elle couperait en deux celui qui la contient. Et rien
/// de plus court : `#481516` peut être un vrai numéro de série.
const NUMERO: &str = "#numéro-";
/// Les chiffres d'une empreinte.
const EMPREINTE: usize = 6;

/// La marque d'un nom, d'après son empreinte.
pub(super) fn nom(empreinte: &str) -> String {
    format!("{NOM}{empreinte}>")
}

/// La marque d'un numéro, ou d'un appareil, d'après son empreinte.
pub(super) fn numero(empreinte: &str) -> String {
    format!("{NUMERO}{empreinte}")
}

/// La longueur de la marque qui commence à `i`, s'il y en a une.
pub(crate) fn longueur(c: &[char], i: usize) -> Option<usize> {
    let l = |t: &str| t.chars().count();
    match a(c, i) {
        '<' => MARQUES.into_iter().find(|m| ecrit(c, i, m)).map(l).or_else(|| {
            let fin = l(NOM) + EMPREINTE;
            (ecrit(c, i, NOM) && chiffres(c, i + l(NOM)) && a(c, i + fin) == '>').then_some(fin + 1)
        }),
        '#' => {
            let fin = l(NUMERO) + EMPREINTE;
            (ecrit(c, i, NUMERO) && chiffres(c, i + l(NUMERO)) && !lettre(a(c, i + fin))).then_some(fin)
        }
        '%' => DossierDuProfil::TOUS
            .into_iter()
            .find(|d| ecrit(c, i, d.marque()))
            .and_then(|d| {
                let n = l(d.marque());
                suite(c, i + n)
                    .map(|s| n + s)
                    .or_else(|| (!separe(a(c, i + n))).then_some(n))
            }),
        x if x.is_ascii_alphabetic() && a(c, i + 1) == ':' && !lettre(avant(c, i)) => {
            suite(c, i + 2).map(|s| 2 + s)
        }
        _ => None,
    }
}

/// La longueur de l'empreinte (`#numéro-1a2b3c`, `<nom#1a2b3c>`) qui commence à `i`, quoi qui la
/// suive : ses six chiffres changent avec le sel, et une règle qui les lirait rendrait une autre
/// forme selon le sel.
pub(crate) fn empreinte(c: &[char], i: usize) -> Option<usize> {
    let l = |t: &str| t.chars().count();
    if ecrit(c, i, NUMERO) && chiffres(c, i + l(NUMERO)) {
        return Some(l(NUMERO) + EMPREINTE);
    }
    let fin = l(NOM) + EMPREINTE;
    (ecrit(c, i, NOM) && chiffres(c, i + l(NOM)) && a(c, i + fin) == '>').then_some(fin + 1)
}

/// `\…`, rien d'autre derrière : la fin d'un chemin déjà raccourci.
fn suite(c: &[char], i: usize) -> Option<usize> {
    let n = SUITE.chars().count();
    let x = a(c, i + n);
    (ecrit(c, i, SUITE) && !lettre(x) && !separe(x)).then_some(n)
}

/// Les chiffres d'une empreinte : en minuscules, comme nous les écrivons.
fn chiffres(c: &[char], i: usize) -> bool {
    (i..i + EMPREINTE).all(|j| matches!(a(c, j), '0'..='9' | 'a'..='f'))
}
