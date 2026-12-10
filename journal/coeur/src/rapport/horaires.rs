//! Les dates et les heures citées dans un message, masquées dans le rapport : elles diraient les
//! horaires de l'utilisateur, et un fuseau dirait son pays. Dans le doute (une durée écrite comme
//! une heure), on masque.

use crate::nettoyage::marques::{DATE, HEURE};
use crate::texte::{a, avant, ecrit, entre, lettre, remplacer, suit_mot, tant_que};

/// Les mois et les jours, pliés, en français et en anglais ; les abréviations aussi.
const MOIS: [&str; 39] = [
    "janvier",
    "fevrier",
    "mars",
    "avril",
    "mai",
    "juin",
    "juillet",
    "aout",
    "septembre",
    "octobre",
    "novembre",
    "decembre",
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
    "janv",
    "jan",
    "fevr",
    "fev",
    "feb",
    "avr",
    "apr",
    "juil",
    "jul",
    "aug",
    "sept",
    "sep",
    "oct",
    "nov",
    "dec",
];
const JOURS: [&str; 14] = [
    "lundi",
    "mardi",
    "mercredi",
    "jeudi",
    "vendredi",
    "samedi",
    "dimanche",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];
/// Le début des noms de fuseaux (`Région/Ville`).
const REGIONS: [&str; 11] = [
    "africa",
    "america",
    "antarctica",
    "arctic",
    "asia",
    "atlantic",
    "australia",
    "etc",
    "europe",
    "indian",
    "pacific",
];

/// Le texte, ses dates et ses heures masquées.
pub(super) fn masquer(texte: &str) -> String {
    remplacer(texte, |c, i| {
        let date = date(c, i)
            .or_else(|| date_en_lettres(c, i))
            .or_else(|| jour(c, i));
        if let Some(fin) = date {
            return Some((fin, DATE.to_string()));
        }
        let heure = heure(c, i)
            .or_else(|| fuseau(c, i))
            .or_else(|| depuis_1970(c, i))?;
        Some((heure, HEURE.to_string()))
    })
}

fn chiffre(x: char) -> bool {
    x.is_ascii_digit()
}

/// Les chiffres à `i` : où ils finissent, combien, et leur valeur.
fn nombre(c: &[char], i: usize) -> Option<(usize, usize, u32)> {
    let fin = tant_que(c, i, chiffre);
    let valeur: String = entre(c, i, fin.min(i + 5)).iter().collect();
    Some((fin, fin - i, valeur.parse().ok()?))
}

/// `11:35`, `11:35:20,123`, `11h35`, `11 h`, avec leur fuseau.
fn heure(c: &[char], i: usize) -> Option<usize> {
    let devant = avant(c, i);
    // `2026-12-10T11:35` : le T d'une heure de machine.
    let colle = lettre(devant) && !(devant == 'T' && i >= 2 && chiffre(avant(c, i - 1)));
    if colle || matches!(devant, ':' | '.') {
        return None;
    }
    let (fin, taille, valeur) = nombre(c, i)?;
    if taille > 2 || valeur > 24 {
        return None;
    }
    if a(c, fin) != ':' {
        return heure_en_h(c, fin);
    }
    let (fin, taille, minutes) = nombre(c, fin + 1)?;
    let colle = lettre(a(c, fin)) && !matches!(a(c, fin), 'Z' | 'z');
    (taille == 2 && minutes < 60 && !colle).then(|| decalage(c, secondes(c, fin)))
}

/// `h35`, ` h 35` ou ` h` derrière les heures.
fn heure_en_h(c: &[char], fin: usize) -> Option<usize> {
    let h = fin + usize::from(a(c, fin).is_whitespace());
    if !matches!(a(c, h), 'h' | 'H') {
        return None;
    }
    let minutes = h + 1 + usize::from(a(c, h + 1).is_whitespace());
    match nombre(c, minutes) {
        Some((fin, 2, _)) if !lettre(a(c, fin)) => Some(decalage(c, fin)),
        Some(_) | None => (!lettre(a(c, h + 1))).then_some(h + 1),
    }
}

/// `:20`, `,123` et `.123` derrière les minutes.
fn secondes(c: &[char], fin: usize) -> usize {
    let mut fin = fin;
    if a(c, fin) == ':' && chiffre(a(c, fin + 1)) {
        fin = tant_que(c, fin + 1, chiffre);
    }
    if matches!(a(c, fin), ',' | '.') && chiffre(a(c, fin + 1)) {
        fin = tant_que(c, fin + 1, chiffre);
    }
    fin
}

/// Le fuseau derrière une heure : `Z`, `+07:30`, ou son nom en capitales.
fn decalage(c: &[char], fin: usize) -> usize {
    if matches!(a(c, fin), 'Z' | 'z') && !lettre(a(c, fin + 1)) {
        return fin + 1;
    }
    let debut = fin + usize::from(a(c, fin) == ' ');
    let signe = ecart(c, debut);
    if signe > debut {
        return signe;
    }
    let nom = tant_que(c, debut, |x| x.is_ascii_uppercase());
    let de_fuseau = (3..=4).contains(&(nom - debut)) && avant(c, nom) == 'T' && !lettre(a(c, nom));
    if de_fuseau { nom } else { fin }
}

/// `+7`, `-03:00` : où il finit ; `i` s'il n'y en a pas.
fn ecart(c: &[char], i: usize) -> usize {
    if matches!(a(c, i), '+' | '-') && chiffre(a(c, i + 1)) {
        tant_que(c, i + 1, |x| chiffre(x) || x == ':')
    } else {
        i
    }
}

/// `UTC+7`, `GMT`, `Région/Ville`.
fn fuseau(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) {
        return None;
    }
    if let Some(fin) = suit_mot(c, i, "utc").or_else(|| suit_mot(c, i, "gmt")) {
        let debut = fin + usize::from(a(c, fin) == ' ');
        let signe = ecart(c, debut);
        return (!lettre(a(c, fin))).then_some(if signe > debut { signe } else { fin });
    }
    let region = REGIONS.iter().find_map(|r| suit_mot(c, i, r))?;
    let ville = tant_que(c, region + 1, |x| lettre(x) || matches!(x, '_' | '/' | '-' | '+'));
    (a(c, region) == '/' && ville > region + 1).then_some(ville)
}

/// Un nombre de secondes depuis 1970 (dix chiffres ; les plus longs sont déjà des numéros).
fn depuis_1970(c: &[char], i: usize) -> Option<usize> {
    let fin = tant_que(c, i, chiffre);
    (a(c, i) == '1' && (10..=11).contains(&(fin - i)) && !chiffre(avant(c, i))).then_some(fin)
}

/// `2026-12-10`, `10/12/2026`, `10/12/26`, `10.12.2026`.
fn date(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) || avant(c, i) == '.' {
        return None;
    }
    let (fin, un, _) = nombre(c, i)?;
    let signe = a(c, fin);
    if !matches!(signe, '-' | '/' | '.') {
        return None;
    }
    let (fin, deux, _) = nombre(c, fin + 1)?;
    if a(c, fin) != signe || deux > 2 {
        return None;
    }
    let (fin, trois, _) = nombre(c, fin + 1)?;
    let connue = match (un, trois) {
        (4, 1 | 2) | (1 | 2, 4) => true,
        // Deux chiffres pour l'année : pas avec des points, ce serait un numéro de version.
        (1 | 2, 2) => signe != '.',
        _ => false,
    };
    connue.then_some(fin)
}

/// `10 décembre 2026`, `1er mai`, `Dec 10`, `mars 2026`.
fn date_en_lettres(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) {
        return None;
    }
    let blancs = |i| tant_que(c, i, |x| x.is_whitespace() || matches!(x, '.' | ','));
    if let Some((fin, 1 | 2, _)) = nombre(c, i) {
        let rang = ["er", "st", "nd", "rd", "th"].iter().find(|s| ecrit(c, fin, s));
        let mois = mois(c, blancs(fin + rang.map_or(0, |s| s.len())))?;
        return Some(match nombre(c, blancs(mois)) {
            Some((fin, 4, _)) => fin,
            Some(_) | None => mois,
        });
    }
    let mois = mois(c, i)?;
    let mut fin = mois;
    for _ in 0..2 {
        match nombre(c, blancs(fin)) {
            Some((f, 1 | 2 | 4, _)) if !lettre(a(c, f)) && a(c, f) != ':' => fin = f,
            Some(_) | None => break,
        }
    }
    (fin > mois).then_some(fin)
}

/// Où finit le nom de mois écrit à `i`.
fn mois(c: &[char], i: usize) -> Option<usize> {
    MOIS.iter()
        .find_map(|m| suit_mot(c, i, m).filter(|fin| !lettre(a(c, *fin))))
}

/// Un jour de la semaine.
fn jour(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) {
        return None;
    }
    JOURS
        .iter()
        .find_map(|j| suit_mot(c, i, j).filter(|fin| !lettre(a(c, *fin))))
}
