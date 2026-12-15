//! Un nom dont les accents ont été mal lus, ou écrits autrement : `\u00e9`, `\u{e9}`, `\xc3\xa9`,
//! `%C3%A9`, de l'UTF-8 lu comme du Windows 1252 (`Ã©`), ou `�` à la place de la lettre.

use super::{
    JOINTURE, SEPARATEUR, a, accent_a_part, avant, entre, jointure, lettre, plier, separe, tant_que,
};

/// La lettre que personne n'a su lire.
pub(super) const INCONNUE: char = '\u{FFFD}';

/// Ce que Windows écrit à la place d'une lettre que sa page de code n'a pas (`H?l?ne`) : lu
/// comme une lettre que personne n'a su lire.
const REMPLACEE: char = '?';

/// Ce que Windows 1252 met entre 0x80 et 0x9F, dans l'ordre ; `\0` : rien.
const MILIEU_1252: [char; 32] = [
    '€', '\0', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\0', 'Ž', '\0', '\0', '‘', '’', '“',
    '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\0', 'ž', 'Ÿ',
];

/// Ce qui est écrit à `i` n'est-il pas une lettre telle quelle ?
pub(crate) fn ici(c: &[char], i: usize) -> bool {
    let (lue, fin) = unite(c, i);
    lue != Some(a(c, i)) || fin > i + 1
}

/// Où finit ce qui, mal lu, est écrit comme `modele` (plié) à partir de `i`. La moitié des
/// lettres au plus peuvent être de celles que personne n'a su lire.
pub(super) fn suit(c: &[char], i: usize, modele: &[char]) -> Option<usize> {
    let permis = modele.iter().filter(|x| x.is_alphanumeric()).count() / 2;
    // Deux lettres illisibles de suite comptent pour une au moins : au-delà, ce n'est pas ce nom.
    let debut = (i..=i + 2 * permis)
        .take_while(|j| unite(c, *j).0.is_none())
        .count();
    if debut > 2 * permis {
        return None;
    }
    // Les places possibles dans le modèle, en ordre, chacune avec le moins de lettres inconnues ;
    // et celles d'après la lettre lue.
    let (mut places, mut suivantes) = (apres_un_debut_illisible(modele, debut, permis), Vec::new());
    // Combien d'inconnues se suivent, jusqu'ici.
    let (mut j, mut suite) = (i + debut, debut);
    let mut trouve = None;
    // Une lettre échappée prend douze signes au plus : au-delà, ce n'est plus le nom.
    let trop_loin = c.len().min(i + 12 * modele.len());
    while j < trop_loin {
        let (lue, fin) = unite(c, j);
        suivantes.clear();
        for &(place, inconnues) in &places {
            let inconnues = inconnues + usize::from(lue.is_none());
            // Une lettre illisible peut n'en remplacer aucune : la seconde moitié de la lettre
            // d'avant (une lettre mal lue laisse un ou deux signes, et ne compte qu'une fois), ou
            // glissée en plus dans le nom (`Hél�ène`), et comptée comme inconnue.
            if lue.is_none() {
                let sans = if suite % 2 == 1 { inconnues - 1 } else { inconnues };
                if sans <= permis {
                    ajouter(&mut suivantes, place, sans);
                }
            }
            if inconnues <= permis
                && let Some(apres) = avancer(modele, place, lue)
            {
                ajouter(&mut suivantes, apres, inconnues);
            }
        }
        if suivantes.iter().any(|(place, _)| *place == modele.len()) {
            let apres = tant_que(c, fin, |x| accent_a_part(x) || x == INCONNUE);
            trouve = Some(apres);
            if !lettre(a(c, apres)) {
                break;
            }
            suivantes.retain(|(place, _)| *place < modele.len());
        }
        if suivantes.is_empty() {
            break;
        }
        suite = if lue.is_none() { suite + 1 } else { 0 };
        std::mem::swap(&mut places, &mut suivantes);
        j = fin;
    }
    trouve
}

/// Les places possibles derrière `illisibles` lettres illisibles qui commencent un nom, d'un coup :
/// les essayer une à une coûterait, à chaque lettre d'une suite de `?` et pour chaque nom, le carré de
/// la longueur du nom. Chaque paire compte pour une si elle remplace une lettre au plus, et pour
/// deux si elle en remplace deux.
fn apres_un_debut_illisible(modele: &[char], illisibles: usize, permis: usize) -> Vec<(usize, usize)> {
    let remplacables = modele.iter().take(illisibles.min(permis));
    let remplacees = remplacables.take_while(|x| x.is_alphanumeric()).count();
    (0..=remplacees)
        .map(|place| (place, place.max(illisibles.div_ceil(2))))
        .collect()
}

/// Garde cette place, avec le moins de lettres inconnues. Les places arrivent en ordre, la même
/// deux fois de suite au plus près : seule la dernière gardée peut être la même.
fn ajouter(places: &mut Vec<(usize, usize)>, place: usize, inconnues: usize) {
    match places.last_mut() {
        Some((derniere, n)) if *derniere == place => *n = inconnues.min(*n),
        _ => places.push((place, inconnues)),
    }
}

/// La place d'après dans le modèle, une fois cette lettre lue (`None` : on ne sait pas laquelle).
fn avancer(modele: &[char], place: usize, lue: Option<char>) -> Option<usize> {
    let attendu = *modele.get(place)?;
    let Some(x) = lue else {
        return attendu.is_alphanumeric().then_some(place + 1);
    };
    // Un séparateur, ou une jointure, en vaut plusieurs : `H?l?ne  Invent?e` aussi.
    let groupe = if separe(x) {
        Some(SEPARATEUR)
    } else {
        jointure(x).then_some(JOINTURE)
    };
    if let Some(groupe) = groupe {
        let encore = place > 0 && modele.get(place - 1) == Some(&groupe);
        return if attendu == groupe {
            Some(place + 1)
        } else {
            encore.then_some(place)
        };
    }
    let mut place = place;
    for p in plier(x) {
        if p != *modele.get(place)? {
            return None;
        }
        place += 1;
    }
    Some(place)
}

/// Une barre à `i` commence-t-elle une lettre échappée, et non un nom de dossier ?
pub(crate) fn echappee_ici(c: &[char], i: usize) -> bool {
    echappee(c, i).is_some()
}

/// La lettre écrite à `i` (`None` : illisible), et où elle finit.
fn unite(c: &[char], i: usize) -> (Option<char>, usize) {
    let x = a(c, i);
    let lue = match x {
        INCONNUE => return (None, i + 1),
        // Pas celui des préfixes `\\?\` et `\??\`, derrière une barre.
        REMPLACEE if !separe(avant(c, i)) => return (None, i + 1),
        '\\' => echappee(c, i),
        '%' => en_octets(c, i, |c, i| octet(c, i, '%')),
        _ => lue_en_1252(c, i),
    };
    match lue {
        Some((lue, fin)) => (Some(lue), fin),
        // `Ã` seul : la suite (`\u{A0}`, `\u{AD}`…) ne se voyait pas.
        None if x == 'Ã' => (None, i + 1),
        None => (Some(x), i + 1),
    }
}

/// Derrière les barres d'un texte échappé, une fois ou deux ; pas davantage, pour ne jamais relire
/// une longue suite à chaque lettre.
fn apres_les_barres(c: &[char], i: usize) -> usize {
    (i..i + 4).find(|j| a(c, *j) != '\\').unwrap_or(i + 4)
}

/// `\u00e9`, `\u{e9}`, `\xc3\xa9`, la barre doublée ou non.
fn echappee(c: &[char], i: usize) -> Option<(char, usize)> {
    let signe = apres_les_barres(c, i);
    if a(c, signe) == 'x' {
        return en_octets(c, i, |c, i| {
            let signe = apres_les_barres(c, i);
            if signe == i { None } else { octet(c, signe, 'x') }
        });
    }
    if a(c, signe) != 'u' {
        return None;
    }
    let (debut, fin, apres) = if a(c, signe + 1) == '{' {
        let fin = (signe + 2..signe + 9).find(|j| !a(c, *j).is_ascii_hexdigit())?;
        if a(c, fin) != '}' {
            return None;
        }
        (signe + 2, fin, fin + 1)
    } else {
        (signe + 1, signe + 5, signe + 5)
    };
    let lue = char::from_u32(hexa(entre(c, debut, fin))?)?;
    Some((lue, apres))
}

/// Un nombre hexadécimal de six chiffres au plus.
fn hexa(chiffres: &[char]) -> Option<u32> {
    let bons = (1..=6).contains(&chiffres.len()) && chiffres.iter().all(char::is_ascii_hexdigit);
    let texte: String = chiffres.iter().collect();
    bons.then(|| u32::from_str_radix(&texte, 16).ok()).flatten()
}

/// `signe` et deux chiffres hexadécimaux : un octet, et où il finit.
fn octet(c: &[char], i: usize, signe: char) -> Option<(u8, usize)> {
    let valeur = hexa(entre(c, i + 1, i + 3))?;
    (a(c, i) == signe).then_some((u8::try_from(valeur).ok()?, i + 3))
}

/// Une lettre écrite octet par octet : en UTF-8, ou un seul octet de Windows 1252.
fn en_octets(
    c: &[char],
    i: usize,
    lire: impl Fn(&[char], usize) -> Option<(u8, usize)>,
) -> Option<(char, usize)> {
    let (premier, fin) = lire(c, i)?;
    en_utf8(premier, fin, |i| lire(c, i)).or(Some((char::from(premier), fin)))
}

/// Une lettre d'UTF-8 lue en Windows 1252.
fn lue_en_1252(c: &[char], i: usize) -> Option<(char, usize)> {
    let premier = lu_en_1252(a(c, i))?;
    en_utf8(premier, i + 1, |i| Some((lu_en_1252(a(c, i))?, i + 1)))
}

/// La lettre d'UTF-8 qui commence par cet octet ; `lire` donne les suivants.
fn en_utf8(premier: u8, fin: usize, lire: impl Fn(usize) -> Option<(u8, usize)>) -> Option<(char, usize)> {
    let taille = match premier {
        0xC2..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF4 => 4,
        _ => return None,
    };
    let (mut octets, mut fin) = ([premier, 0, 0, 0], fin);
    for octet in octets.iter_mut().take(taille).skip(1) {
        (*octet, fin) = lire(fin)?;
    }
    let lue = std::str::from_utf8(octets.get(..taille)?).ok()?;
    Some((lue.chars().next()?, fin))
}

/// L'octet que Windows 1252 montre ainsi, au-delà de l'ASCII.
fn lu_en_1252(x: char) -> Option<u8> {
    if matches!(x, '\u{A0}'..='\u{FF}') {
        return u8::try_from(u32::from(x)).ok();
    }
    let rang = MILIEU_1252.iter().position(|m| *m == x && x != '\0')?;
    u8::try_from(rang + 0x80).ok()
}
