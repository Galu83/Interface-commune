//! Les numéros : de série, de compte Windows (SID), et les longues suites hexadécimales. Chacun
//! devient son empreinte.

use super::{Sel, marques};
use crate::texte::{a, avant, blanc_de_ligne, entre, fin_de_valeur, lettre, suit_mot, tant_que};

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

/// Ce qui peut séparer deux morceaux d'un numéro, entouré de blancs (`AB12 - 3456`) : les tirets,
/// la barre, le point, le souligné. Pas la virgule ni le point-virgule : suivis d'un blanc, ils
/// finissent la valeur (`AB12, 34 vus`).
const ENTRE_MORCEAUX: &str = "-‐‑‒–—―−/._·";

pub(super) fn ici(c: &[char], i: usize, sel: &Sel) -> Option<(usize, String)> {
    let (debut, fin) = serie(c, i).or_else(|| Some((i, compte(c, i).or_else(|| hexadecimal(c, i))?)))?;
    let devant: String = entre(c, i, debut).iter().collect();
    let marque = marques::numero(&sel.empreinte(entre(c, debut, fin).iter().copied()));
    // Une valeur entre guillemets qui a pris un morceau collé au guillemet qui ferme (`"AB12"34`)
    // garde ce guillemet : sans lui, le nettoyage suivant prendrait le reste de la ligne.
    let ferme = if avant(c, debut) == '"' && entre(c, debut, fin).contains(&'"') {
        "\""
    } else {
        ""
    };
    Some((fin, format!("{devant}{marque}{ferme}")))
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
    let premier = match guillemet {
        '"' => tant_que(c, debut, |x| x != '"' && x != '\n'),
        _ => fin_du_numero(c, debut),
    };
    if premier <= debut || !(proche || (chiffre(c, debut, premier) && premier - debut >= VALEUR_MIN)) {
        return None;
    }
    // Entre guillemets aussi : un morceau collé au guillemet qui ferme (`"AB12"34`) part avec.
    let fin = morceaux(c, premier);
    // Une marque déjà posée, et rien d'autre : elle reste.
    (marques::longueur(c, debut) != Some(fin - debut)).then_some((debut, fin))
}

/// Où finit un numéro dont le premier morceau finit à `fin`, s'il en a d'autres : `AB 1234 56`,
/// `AB12\t3456`, `AB12 - 3456`. Chacun a un chiffre ; une empreinte déjà posée n'en est jamais
/// un, quels que soient ses chiffres.
fn morceaux(c: &[char], mut fin: usize) -> usize {
    loop {
        let suivant = morceau_suivant(c, fin);
        let morceau = fin_du_numero(c, suivant);
        if marques::empreinte(c, suivant).is_some() || !chiffre(c, suivant, morceau) {
            return fin;
        }
        fin = morceau;
    }
}

/// Où commence le morceau qui suit un numéro fini à `fin` : derrière les blancs de la ligne
/// (autant qu'il y en a, et de toutes sortes), et un signe d'[`ENTRE_MORCEAUX`] entouré de blancs.
/// Jamais au-delà de la ligne.
fn morceau_suivant(c: &[char], fin: usize) -> usize {
    let signe = tant_que(c, fin, blanc_de_ligne);
    let apres_le_signe = tant_que(c, signe, |x| ENTRE_MORCEAUX.contains(x));
    tant_que(c, apres_le_signe, blanc_de_ligne)
}

/// Où finit un numéro qui commence à `i` : comme une valeur, sauf qu'un signe collé entre deux
/// lettres ou chiffres (`AB12,34`, `AB12;34`, `AB12)34`) ne le coupe pas. Sans cela, la fin du
/// numéro resterait lisible.
fn fin_du_numero(c: &[char], i: usize) -> usize {
    let mut fin = fin_de_valeur(c, i);
    while lettre(avant(c, fin)) && !a(c, fin).is_whitespace() && lettre(a(c, fin + 1)) {
        fin = fin_de_valeur(c, fin + 1);
    }
    fin
}

/// Un chiffre entre `debut` et `fin`, hors des empreintes déjà posées : leurs chiffres changent
/// avec le sel, et la forme du message n'en dépend jamais.
fn chiffre(c: &[char], debut: usize, fin: usize) -> bool {
    let mut j = debut;
    while j < fin {
        if let Some(n) = marques::empreinte(c, j) {
            j += n;
        } else if a(c, j).is_ascii_digit() {
            return true;
        } else {
            j += 1;
        }
    }
    false
}

/// Où commence vraiment la valeur annoncée à `i` : derrière ses signes, ses guillemets et ses
/// enveloppes.
fn valeur(c: &[char], i: usize) -> usize {
    let mut debut = i;
    loop {
        debut = tant_que(c, debut, |x| blanc_de_ligne(x) || "\"'\\=:>→[(«“`".contains(x));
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
    let entre_les_mots = |x: char| lettre(x) || blanc_de_ligne(x) || "_-'\"\\°’".contains(x);
    let signe = (i..i + LIAISON_MAX).find(|j| !entre_les_mots(a(c, *j)))?;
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
