//! Les numéros : de série, de compte Windows (SID), et les longues suites hexadécimales. Chacun
//! devient son empreinte.

use super::{Sel, marques};
use crate::texte::{a, avant, entre, fin_de_valeur, lettre, suit_mot, tant_que};

/// Une suite hexadécimale compte comme un numéro à partir de cette longueur.
const HEXA_MIN: usize = 12;

/// Jusqu'où le signe `:` ou `=` est cherché après « série ».
const LIAISON_MAX: usize = 40;

/// Une valeur annoncée de loin (« série du casque : X ») ou sans `:` n'est un numéro que si elle
/// a un chiffre et cette longueur.
const VALEUR_MIN: usize = 4;

/// Ce qui peut suivre « série » sans éloigner son numéro.
const SUITES: [&str; 8] = ["number", "numero", "num", "no", "n", "id", "key", "nr"];

/// Ce que Rust écrit autour d'une valeur.
const ENVELOPPES: [&str; 3] = ["some(", "ok(", "err("];

pub(super) fn ici(c: &[char], i: usize, sel: &Sel) -> Option<(usize, String)> {
    let (debut, fin) = serie(c, i).or_else(|| Some((i, compte(c, i).or_else(|| hexadecimal(c, i))?)))?;
    let devant: String = entre(c, i, debut).iter().collect();
    let marque = marques::numero(&sel.empreinte(entre(c, debut, fin).iter().copied()));
    Some((fin, format!("{devant}{marque}")))
}

/// Douze chiffres hexadécimaux et plus d'une traite, même collés à un mot.
fn hexadecimal(c: &[char], i: usize) -> Option<usize> {
    if avant(c, i).is_ascii_hexdigit() {
        return None;
    }
    let fin = tant_que(c, i, |x| x.is_ascii_hexdigit());
    (fin - i >= HEXA_MIN).then_some(fin)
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

/// Où commence et finit la valeur d'un numéro de série annoncé à `i`.
fn serie(c: &[char], i: usize) -> Option<(usize, usize)> {
    let cle = apres_la_cle(c, i)?;
    let (debut, proche) = match signe(c, cle) {
        Some((signe, proche)) => (valeur(c, signe), proche),
        None => {
            // « série ABC123 », « S/N 12345 », « série n° 12345 ».
            let blancs = |i| tant_que(c, i, |x| x.is_whitespace() || x == '°' || x == '.');
            let mot = blancs(cle);
            if mot == cle {
                return None;
            }
            let suite = SUITES
                .iter()
                .find_map(|s| suit_mot(c, mot, s))
                .filter(|fin| !lettre(a(c, *fin)));
            (valeur(c, suite.map_or(mot, blancs)), false)
        }
    };
    let guillemet = avant(c, debut);
    let mut fin = match guillemet {
        '"' => tant_que(c, debut, |x| x != '"' && x != '\n'),
        _ => fin_de_valeur(c, debut),
    };
    let valeur = entre(c, debut, fin);
    let chiffre = valeur.iter().any(char::is_ascii_digit);
    let deja = marques::longueur(c, debut).is_some_and(|n| fin_de_valeur(c, debut + n) == debut + n);
    if deja || fin <= debut || !(proche || (chiffre && fin - debut >= VALEUR_MIN)) {
        return None;
    }
    // Un numéro écrit en plusieurs morceaux (`AB 1234 56`).
    while guillemet != '"' && a(c, fin) == ' ' {
        let morceau = fin_de_valeur(c, fin + 1);
        if !entre(c, fin + 1, morceau).iter().any(char::is_ascii_digit) {
            break;
        }
        fin = morceau;
    }
    Some((debut, fin))
}

/// Où commence vraiment la valeur annoncée à `i` : derrière ses signes, ses guillemets et ses
/// enveloppes.
fn valeur(c: &[char], i: usize) -> usize {
    let mut debut = i;
    loop {
        debut = tant_que(c, debut, |x| " \t\"'\\=:>→[(«“`".contains(x));
        match ENVELOPPES.iter().find_map(|e| suit_mot(c, debut, e)) {
            Some(fin) => debut = fin,
            None => return debut,
        }
    }
}

/// Juste après « série », « serial », « SN » ou « S/N » écrit à `i`.
fn apres_la_cle(c: &[char], i: usize) -> Option<usize> {
    let mot = |cle: &str| suit_mot(c, i, cle);
    if let Some(fin) = mot("serie").or_else(|| mot("serial")) {
        let colle = SUITES.iter().find_map(|s| suit_mot(c, fin, s)).unwrap_or(fin);
        return (!lettre(a(c, colle))).then_some(colle);
    }
    let fin = mot("s/n").or_else(|| mot("sn"))?;
    (!lettre(avant(c, i)) && !lettre(a(c, fin))).then_some(fin)
}

/// Le `:`, le `=`, le `#` ou la flèche qui annonce la valeur, quelques mots plus loin au plus ; et si rien d'autre
/// que « numéro », « number »… ne l'en sépare.
fn signe(c: &[char], i: usize) -> Option<(usize, bool)> {
    let signe = (i..i + LIAISON_MAX).find(|j| !lettre(a(c, *j)) && !" \t_-'\"\\°’".contains(a(c, *j)))?;
    let fleche = a(c, signe) == '>' && avant(c, signe) == '-';
    if !fleche && !matches!(a(c, signe), ':' | '=' | '#' | '→') {
        return None;
    }
    let proche = entre(c, i, signe)
        .split(|x| !lettre(*x))
        .filter(|mot| !mot.is_empty())
        .all(|mot| SUITES.iter().any(|s| suit_mot(mot, 0, s) == Some(mot.len())));
    Some((signe, proche))
}
