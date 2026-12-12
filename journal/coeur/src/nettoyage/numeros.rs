//! Les numéros : de série, de compte Windows (SID), et les longues suites hexadécimales. Chacun
//! devient son empreinte.
//!
//! Un numéro annoncé (« série », « S/N », « clé : »…) est caché avec **tout le champ** qui suit
//! le mot annonceur, quoi qu'il contienne : on ne cherche plus où finit le numéro, on cache trop
//! plutôt que pas assez. Les numéros que rien n'annonce (un compte, une longue suite
//! hexadécimale) se reconnaissent à leur forme.

use super::{Sel, marques};
use crate::texte::{a, avant, blanc_de_ligne, entre, lettre, suit_mot, tant_que};

/// Une suite hexadécimale compte comme un numéro à partir de cette longueur.
const HEXA_MIN: usize = 12;

/// Ce qui peut suivre « série » sans éloigner son numéro.
const SUITES: [&str; 8] = ["number", "numero", "num", "no", "n", "id", "key", "nr"];

/// Des mots qui n'annoncent une valeur que suivis d'un signe (`clé : …`, `key=…`), ou d'un blanc et
/// d'un morceau qui ressemble à un numéro (`clé WXYZ-1234-ABCD`, voir [`MORCEAU_MIN`]) : sans
/// cela, ce sont des mots ordinaires (« la clé USB », « le numéro 3 sur 12 »).
const AVEC_SIGNE: [&str; 4] = ["cle", "key", "numero", "number"];

/// Le premier morceau qui suit un mot d'[`AVEC_SIGNE`] et un blanc (jusqu'au blanc suivant)
/// ressemble à un numéro s'il a un chiffre et au moins ce nombre de signes (lettres, chiffres,
/// `-`) : « numéro 4C4C-4544 » est caché, « le numéro 3 sur 12 » reste lisible.
const MORCEAU_MIN: usize = 4;

/// Ce que Rust écrit autour d'une valeur.
const ENVELOPPES: [&str; 3] = ["some(", "ok(", "err("];

/// Ce qui peut suivre un mot annonceur, juste derrière lui : un blanc, un signe qui annonce, un
/// guillemet ou une parenthèse qui ouvre. Derrière une virgule, un point, ou rien, il n'annonce
/// rien (`SN, n° 4`).
const DERRIERE_LA_CLE: &str = "_-:=#>→\\\"'([«“`";

/// Ce que [`valeur`] passe avant la valeur, en plus des blancs.
const DEVANT_LA_VALEUR: &str = "\"'\\=:>→[(«“`";

/// Ce qui ouvre une valeur, et ce qui la ferme.
const OUVRANTS: [(char, char); 7] = [
    ('"', '"'),
    ('\'', '\''),
    ('«', '»'),
    ('“', '”'),
    ('`', '`'),
    ('(', ')'),
    ('[', ']'),
];

pub(super) fn ici(c: &[char], i: usize, sel: &Sel) -> Option<(usize, String)> {
    let (debut, fin) = annonce(c, i).or_else(|| Some((i, compte(c, i).or_else(|| hexadecimal(c, i))?)))?;
    let devant: String = entre(c, i, debut).iter().collect();
    let marque = marques::numero(&sel.empreinte(entre(c, debut, fin).iter().copied()));
    Some((fin, format!("{devant}{marque}")))
}

/// Douze chiffres hexadécimaux et plus d'une traite, même collés à un mot ; ou un identifiant
/// unique entier (GUID).
fn hexadecimal(c: &[char], i: usize) -> Option<usize> {
    guid(c, i).or_else(|| {
        if avant(c, i).is_ascii_hexdigit() {
            return None;
        }
        let fin = tant_que(c, i, |x| x.is_ascii_hexdigit());
        (fin - i >= HEXA_MIN).then_some(fin)
    })
}

/// `S-1-5-21-…`.
fn compte(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) {
        return None;
    }
    let mut fin = suit_mot(c, i, "s-1")?;
    let debut = fin;
    while a(c, fin) == '-' && a(c, fin + 1).is_ascii_digit() {
        fin = tant_que(c, fin + 1, |x| x.is_ascii_digit());
    }
    (fin > debut).then_some(fin)
}

/// Où commence et finit la valeur annoncée à `i` : tout ce qui suit le mot annonceur, jusqu'à la
/// fin du champ, quoi qu'elle contienne (lettres, chiffres, blancs, signes). Le prix : une phrase
/// ordinaire après un mot annonceur est cachée aussi (« une série de 3 essais » perd « de 3
/// essais »).
fn annonce(c: &[char], i: usize) -> Option<(usize, usize)> {
    let (debut, ferme) = valeur_annoncee(c, i)?;
    let fin = fin_du_champ(c, debut, ferme);
    // Rien, ou une marque déjà posée et rien d'autre : rien à cacher.
    (fin > debut && marques::longueur(c, debut) != Some(fin - debut)).then_some((debut, fin))
}

/// Où commence la valeur annoncée par un mot écrit à `i`, et ce qui la fermera si elle s'ouvre
/// par un guillemet ou une parenthèse.
fn valeur_annoncee(c: &[char], i: usize) -> Option<(usize, Option<char>)> {
    let (cle, avec_signe) = apres_la_cle(c, i)?;
    if !(blanc_de_ligne(a(c, cle)) || DERRIERE_LA_CLE.contains(a(c, cle))) {
        return None;
    }
    let entre_deux = |j| tant_que(c, j, |x| blanc_de_ligne(x) || "_-°.".contains(x));
    let mut debut = entre_deux(cle);
    if avec_signe {
        let fleche = a(c, debut) == '>' && avant(c, debut) == '-';
        let signe = fleche || matches!(a(c, debut), ':' | '=' | '#' | '→');
        if !signe && !(blanc_de_ligne(a(c, cle)) && ressemble_a_un_numero(c, debut)) {
            return None;
        }
    } else if let Some(fin) = SUITES
        .iter()
        .find_map(|s| suit_mot(c, debut, s))
        .filter(|fin| !lettre(a(c, *fin)))
    {
        // « série n° 12 », « serial number : 12 ».
        debut = entre_deux(fin);
    }
    Some(valeur(c, debut))
}

/// Le morceau qui commence à `debut`, jusqu'au blanc suivant, ressemble-t-il à un numéro ? Un
/// chiffre, et au moins [`MORCEAU_MIN`] signes (lettres, chiffres, `-`).
fn ressemble_a_un_numero(c: &[char], debut: usize) -> bool {
    let morceau = entre(c, debut, tant_que(c, debut, |x| !x.is_whitespace()));
    morceau.iter().any(char::is_ascii_digit)
        && morceau.iter().filter(|x| lettre(**x) || **x == '-').count() >= MORCEAU_MIN
}

/// Où commence vraiment la valeur : derrière ses blancs, ses signes, ses guillemets et ses
/// enveloppes ; et ce qui la fermera, si le dernier signe passé l'ouvre.
fn valeur(c: &[char], i: usize) -> (usize, Option<char>) {
    let mut debut = i;
    let mut ferme = None;
    loop {
        while blanc_de_ligne(a(c, debut)) || DEVANT_LA_VALEUR.contains(a(c, debut)) {
            let x = a(c, debut);
            if !blanc_de_ligne(x) {
                ferme = OUVRANTS.iter().find(|(o, _)| *o == x).map(|(_, f)| *f);
            }
            debut += 1;
        }
        match ENVELOPPES.iter().find_map(|e| suit_mot(c, debut, e)) {
            Some(fin) => (debut, ferme) = (fin, Some(')')),
            None => return (debut, ferme),
        }
    }
}

/// La fin du champ d'une valeur qui commence à `debut` : la fin de la ligne ; `;` ou `|` ; ce qui
/// la ferme si elle s'est ouverte (`"…"`, `(…)`) ; ou le mot annonceur suivant. Un signe collé
/// entre deux lettres ou chiffres (`AB12;34`, `"AB12"34`) ne la finit pas : sans cela, la fin de
/// la valeur resterait lisible. Les blancs juste avant la fin restent.
fn fin_du_champ(c: &[char], debut: usize, ferme: Option<char>) -> usize {
    let mut fin = debut;
    while let Some(&x) = c.get(fin) {
        let fin_de_ligne = x.is_whitespace() && !blanc_de_ligne(x);
        let coupe =
            (matches!(x, ';' | '|') || Some(x) == ferme) && !(lettre(avant(c, fin)) && lettre(a(c, fin + 1)));
        let annonceur = !lettre(avant(c, fin)) && valeur_annoncee(c, fin).is_some();
        if fin_de_ligne || coupe || annonceur {
            break;
        }
        fin += 1;
    }
    while fin > debut && blanc_de_ligne(avant(c, fin)) {
        fin -= 1;
    }
    fin
}

/// Juste après le mot annonceur écrit à `i` : « série », « serial », « SN », « S/N » ; ou un mot
/// d'[`AVEC_SIGNE`], et alors `true` : il n'annonce que suivi d'un signe, ou d'un morceau qui
/// ressemble à un numéro.
fn apres_la_cle(c: &[char], i: usize) -> Option<(usize, bool)> {
    let mot = |cle: &str| suit_mot(c, i, cle);
    if let Some(fin) = mot("serie").or_else(|| mot("serial")) {
        let colle = SUITES.iter().find_map(|s| suit_mot(c, fin, s)).unwrap_or(fin);
        return (!lettre(a(c, colle))).then_some((colle, false));
    }
    if lettre(avant(c, i)) {
        return None;
    }
    let (fin, avec_signe) = match mot("s/n").or_else(|| mot("sn")) {
        Some(fin) => (fin, false),
        None => (AVEC_SIGNE.iter().find_map(|m| mot(m))?, true),
    };
    (!lettre(a(c, fin))).then_some((fin, avec_signe))
}

/// Les groupes de chiffres hexadécimaux d'un identifiant unique (GUID), séparés par `-`.
const GUID: [usize; 5] = [8, 4, 4, 4, 12];

/// Où finit l'identifiant unique (`6f1c2b3a-1234-4abc-9def-0123456789ab`) écrit à `i`. Il part
/// en entier : de ses seuls douze derniers chiffres cachés, le début suffirait à le retrouver.
fn guid(c: &[char], i: usize) -> Option<usize> {
    let mut fin = i;
    for (n, taille) in GUID.into_iter().enumerate() {
        if n > 0 && a(c, fin) != '-' {
            return None;
        }
        let debut = fin + usize::from(n > 0);
        fin = tant_que(c, debut, |x| x.is_ascii_hexdigit());
        if fin - debut != taille {
            return None;
        }
    }
    Some(fin)
}
