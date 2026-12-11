//! Les dates et les heures citées dans un message, masquées dans le rapport : elles diraient les
//! horaires de l'utilisateur, et un fuseau dirait son pays. Dans le doute (une durée écrite comme
//! une heure), on masque.

use crate::nettoyage::marques::{DATE, HEURE};
use crate::texte::{a, avant, ecrit, entre, lettre, remplacer, suit_mot, tant_que};

/// Les mois et les jours, pliés, en français et en anglais ; les abréviations aussi.
const MOIS: [&str; 41] = [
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
    "mar",
    "avr",
    "apr",
    "jun",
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

/// Les noms courts de fuseaux (en capitales seulement).
const FUSEAUX: [&str; 37] = [
    "ACDT", "ACST", "ADT", "AEDT", "AEST", "AKDT", "AKST", "AST", "AWST", "BRT", "BST", "CDT", "CEST", "CET",
    "CST", "EDT", "EEST", "EET", "HKT", "HST", "ICT", "JST", "KST", "MDT", "MEST", "MSK", "MST", "NDT",
    "NST", "NZDT", "NZST", "PDT", "PKT", "PST", "SAST", "WEST", "WET",
];
/// Ce qui finit le nom d'un fuseau de Windows.
const FUSEAUX_DE_WINDOWS: [&str; 3] = ["standard time", "daylight time", "summer time"];
/// Ce qui suit « heure » dans un fuseau en français.
const HEURES_LEGALES: [&str; 7] = [
    "d'ete",
    "d’ete",
    "d'hiver",
    "d’hiver",
    "normale",
    "legale",
    "standard",
];
/// Les mots qui le relient à sa région, et ceux qui la précisent.
const LIENS: [&str; 5] = ["d'", "d’", "de ", "du ", "des "];
const PRECISIONS: [&str; 4] = ["centrale", "orientale", "occidentale", "centre"];
/// Les champs d'une heure de Windows (`SYSTEMTIME`), et ce qui les masque.
const CHAMPS: [(&str, &str); 8] = [
    ("wyear", DATE),
    ("wmonth", DATE),
    ("wdayofweek", DATE),
    ("wday", DATE),
    ("whour", HEURE),
    ("wminute", HEURE),
    ("wsecond", HEURE),
    ("wmilliseconds", HEURE),
];
/// Les fichiers de code, après le point : `a.rs:12:35` dit une ligne et une colonne.
const EXTENSIONS: [&str; 22] = [
    "rs", "c", "h", "cc", "cpp", "cxx", "hpp", "hxx", "cs", "js", "mjs", "jsx", "ts", "tsx", "py", "go",
    "java", "kt", "swift", "rb", "lua", "ps1",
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
        if let Some(champ) = champ(c, i) {
            return Some(champ);
        }
        let heure = heure(c, i)
            .or_else(|| fuseau(c, i))
            .or_else(|| fuseau_de_windows(c, i))
            .or_else(|| heure_legale(c, i))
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
    if colle || devant == '.' || dans_un_fichier(c, i) {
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

/// `wHour: 11` : le nombre seul est masqué.
fn champ(c: &[char], i: usize) -> Option<(usize, String)> {
    if lettre(avant(c, i)) {
        return None;
    }
    let (nom, marque) = CHAMPS
        .iter()
        .find_map(|(nom, marque)| Some((suit_mot(c, i, nom)?, marque)))?;
    let signe = tant_que(c, nom, char::is_whitespace);
    if !matches!(a(c, signe), ':' | '=') {
        return None;
    }
    let debut = tant_que(c, signe + 1, char::is_whitespace);
    let (fin, _, _) = nombre(c, debut)?;
    let devant: String = entre(c, i, debut).iter().collect();
    Some((fin, devant + marque))
}

/// `fichier.rs:12:35` : une ligne et une colonne, pas une heure.
fn dans_un_fichier(c: &[char], i: usize) -> bool {
    let debut = (i.saturating_sub(64)..i)
        .rev()
        .take_while(|j| lettre(a(c, *j)) || matches!(a(c, *j), '.' | '_' | '-' | ':'))
        .last();
    let mot: String = entre(c, debut.unwrap_or(i), i).iter().collect();
    avant(c, i) == ':'
        && mot
            .to_lowercase()
            .split(':')
            .filter_map(|m| m.rsplit_once('.'))
            .any(|(_, extension)| EXTENSIONS.contains(&extension))
}

/// `h35`, ` h 35`, `h35min` ou ` h` derrière les heures.
fn heure_en_h(c: &[char], fin: usize) -> Option<usize> {
    let h = fin + usize::from(a(c, fin).is_whitespace());
    if !matches!(a(c, h), 'h' | 'H') {
        return None;
    }
    let minutes = h + 1 + usize::from(a(c, h + 1).is_whitespace());
    match nombre(c, minutes) {
        Some((fin, 2, _)) if !lettre(a(c, minutes_dites(c, fin))) => Some(decalage(c, minutes_dites(c, fin))),
        Some(_) | None => (!lettre(a(c, h + 1))).then_some(h + 1),
    }
}

/// `min`, `mn` ou `m`, puis `20 s`, derrière les minutes.
fn minutes_dites(c: &[char], fin: usize) -> usize {
    let blanc = |i| i + usize::from(a(c, i) == ' ');
    let unite = |i: usize, mots: &[&str]| {
        let mot = |m: &&str| suit_mot(c, blanc(i), m).filter(|f| !a(c, *f).is_alphabetic());
        mots.iter().find_map(mot)
    };
    let Some(fin) = unite(fin, &["min", "mn", "m"]) else {
        return fin;
    };
    match nombre(c, blanc(fin)) {
        Some((f, 1 | 2, _)) => unite(f, &["sec", "s"]).unwrap_or(fin),
        Some(_) | None => fin,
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

/// `Région Standard Time`, quelle que soit la région ; et les noms courts.
fn fuseau_de_windows(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) || !lettre(a(c, i)) {
        return None;
    }
    let court = FUSEAUX.iter().find(|f| ecrit(c, i, f)).map(|f| i + f.len());
    if let Some(fin) = court.filter(|fin| !lettre(a(c, *fin))) {
        return Some(fin);
    }
    let mots = if a(c, i).is_uppercase() { 4 } else { 1 };
    let mut fin = i;
    for _ in 0..mots {
        fin = tant_que(c, fin, |x| lettre(x) || x == '.') + 1;
        if a(c, fin - 1) != ' ' {
            return None;
        }
        if let Some(f) = FUSEAUX_DE_WINDOWS.iter().find_map(|s| suit_mot(c, fin, s)) {
            return Some(f);
        }
    }
    None
}

/// `heure d'été de Région centrale`.
fn heure_legale(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) {
        return None;
    }
    let heure = suit_mot(c, i, "heure ")?;
    let fin = HEURES_LEGALES.iter().find_map(|h| suit_mot(c, heure, h))?;
    if lettre(a(c, fin)) {
        return None;
    }
    let mut region = fin + 1;
    for lien in LIENS {
        region = suit_mot(c, region, lien).unwrap_or(region);
    }
    if a(c, fin) != ' ' || region == fin + 1 {
        return Some(fin);
    }
    let fin = tant_que(c, region, |x| lettre(x) || x == '-');
    let precision = PRECISIONS.iter().find_map(|p| suit_mot(c, fin + 1, p));
    Some(
        precision
            .filter(|f| a(c, fin) == ' ' && !lettre(a(c, *f)))
            .unwrap_or(fin),
    )
}

/// Un nombre de secondes depuis 1970 (dix chiffres ; les plus longs sont déjà des numéros).
fn depuis_1970(c: &[char], i: usize) -> Option<usize> {
    let fin = tant_que(c, i, chiffre);
    (a(c, i) == '1' && (10..=11).contains(&(fin - i)) && !chiffre(avant(c, i))).then_some(fin)
}

/// `20261210`, puis `-113520`, `T113520Z` ou ` 1135`.
fn date_collee(c: &[char], i: usize) -> Option<usize> {
    let lire = |debut, fin| nombre(entre(c, 0, fin), debut).map(|(_, _, n)| n);
    let entre_deux = |debut, fin, bornes: std::ops::RangeInclusive<u32>| {
        lire(debut, fin).is_some_and(|n| bornes.contains(&n))
    };
    let (jour, taille, _) = nombre(c, i)?;
    let possible = taille == 8
        && entre_deux(i, i + 4, 1970..=2099)
        && entre_deux(i + 4, i + 6, 1..=12)
        && entre_deux(i + 6, i + 8, 1..=31);
    if !possible || lettre(a(c, jour)) && !matches!(a(c, jour), 'T' | 't') {
        return None;
    }
    let debut = jour + usize::from(matches!(a(c, jour), '-' | '_' | 'T' | 't' | ' '));
    let heure = nombre(c, debut).filter(|(fin, taille, _)| {
        matches!(taille, 4 | 6)
            && entre_deux(debut, debut + 2, 0..=24)
            && entre_deux(debut + 2, debut + 4, 0..=59)
            && (!lettre(a(c, *fin)) || matches!(a(c, *fin), 'Z' | 'z'))
    });
    Some(heure.map_or(jour, |(fin, _, _)| decalage(c, fin)))
}

/// `2026-12-10`, `10/12/2026`, `10/12/26`, `10.12.2026` ; et `11-35-20` derrière le `T` d'une
/// heure de machine.
fn date(c: &[char], i: usize) -> Option<usize> {
    let de_machine = avant(c, i) == 'T' && i >= 2 && !avant(c, i - 1).is_alphabetic();
    if (lettre(avant(c, i)) && !de_machine) || avant(c, i) == '.' {
        return None;
    }
    if let Some(fin) = date_collee(c, i) {
        return Some(fin);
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

/// `10 décembre 2026`, `1er mai`, `Dec 10`, `mars 2026`, `10/Dec/2026`.
fn date_en_lettres(c: &[char], i: usize) -> Option<usize> {
    if lettre(avant(c, i)) {
        return None;
    }
    let blancs = |i| tant_que(c, i, |x| x.is_whitespace() || matches!(x, '.' | ','));
    if let Some((fin, 1 | 2, _)) = nombre(c, i) {
        let signe = a(c, fin);
        if matches!(signe, '/' | '-') {
            let mois = mois(c, fin + 1).filter(|m| a(c, *m) == signe)?;
            let annee = nombre(c, mois + 1).filter(|(_, taille, _)| matches!(taille, 2 | 4));
            return annee.map(|(fin, _, _)| fin);
        }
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
