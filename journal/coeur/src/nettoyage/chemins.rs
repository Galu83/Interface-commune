//! Les dossiers du profil et tout ce qui les suit, puis tout autre chemin : ni dossier, ni nom de
//! fichier ne reste.

use super::Caches;
use super::DossierDuProfil;
use super::marques::SUITE;
use crate::texte::{a, avant, debut_de_mot, ecrit, entre, lettre, separe, suit, suit_mot, tant_que};

/// Le nom le plus long d'une variable (`%NOM%`) cherché devant un chemin.
const VARIABLE_MAX: usize = 64;

/// La longueur de ce qui peut précéder un chemin : `\\?\`, `\\.\` ou `\??\`, séparateurs doublés
/// ou non ; 0 s'il n'y a rien.
pub(super) fn prefixe(c: &[char], i: usize) -> usize {
    if !separe(a(c, i)) || separe(avant(c, i)) {
        return 0;
    }
    let j = tant_que(c, i, separe);
    let k = match (a(c, j), a(c, j + 1)) {
        ('?', '?') => j + 2,
        ('?' | '.', _) if j - i >= 2 => j + 1,
        _ => return 0,
    };
    let fin = tant_que(c, k, separe);
    if fin > k { fin - i } else { 0 }
}

/// Un lecteur à `i` : une lettre seule, `:` et un séparateur.
pub(super) fn lecteur(c: &[char], i: usize) -> bool {
    a(c, i).is_ascii_alphabetic() && a(c, i + 1) == ':' && separe(a(c, i + 2)) && debut_de_mot(c, i)
}

/// Où finit le chemin qui commence avant `i`, blancs de la fin laissés à la phrase. Un nom de
/// dossier peut contenir des espaces, des virgules et des apostrophes : dans le doute, la phrase
/// qui suit part avec.
pub(super) fn fin(c: &[char], i: usize) -> usize {
    let mut j = i;
    while let Some(&x) = c.get(j) {
        let arret = match x {
            '"' | '<' | '>' | '|' | '»' => true,
            ':' => {
                let suivant = a(c, j + 1);
                let du_lecteur = j > i && lecteur(c, j - 1);
                !du_lecteur && !separe(suivant) && (!lettre(suivant) || suivant.is_numeric())
            }
            ' ' => ecrit(c, j, " (os error"),
            x => x.is_control(),
        };
        if arret {
            break;
        }
        j += 1;
    }
    while j > i && avant(c, j).is_whitespace() {
        j -= 1;
    }
    j
}

/// Un dossier donné par l'appelant, sous toutes ses écritures.
pub(super) fn dossier_connu(c: &[char], i: usize, caches: &Caches) -> Option<(usize, String)> {
    let debut = i + prefixe(c, i);
    caches.dossiers.iter().find_map(|(modele, quoi)| {
        let apres = suit(c, debut, modele)?;
        if lettre(a(c, apres)) {
            return None; // un nom plus long qui commence pareil
        }
        Some(remplace(c, apres, quoi.marque()))
    })
}

/// Un chemin qui commence par `marque`, finie en `apres` : elle reste, sa suite devient `\…`.
fn remplace(c: &[char], apres: usize, marque: &str) -> (usize, String) {
    let fin = fin(c, apres);
    let suite = entre(c, apres, fin);
    let dossier = suite.iter().position(|x| separe(*x));
    let dessous = match dossier {
        // `…\Nom Prénom\x` quand le profil est `…\Nom` : c'en est un autre.
        Some(n) => n > 0 || suite.iter().any(|x| !separe(*x)),
        None => false,
    };
    if dessous {
        (fin, format!("{marque}{SUITE}"))
    } else {
        (apres, marque.to_string())
    }
}

/// Tout autre chemin.
pub(super) fn ici(c: &[char], i: usize) -> Option<(usize, String)> {
    let debut = i + prefixe(c, i);
    if lecteur(c, debut) {
        return du_lecteur(c, debut);
    }
    match a(c, i) {
        '%' => {
            let nom = entre_pourcents(c, i).filter(|fin| separe(a(c, *fin)))?;
            let marque: String = c.get(i..nom)?.iter().collect();
            Some(remplace(c, nom, &marque)).filter(|(fin, _)| *fin > nom)
        }
        x if separe(x) => sans_lecteur(c, i),
        _ => None,
    }
}

/// `X:\…`.
fn du_lecteur(c: &[char], i: usize) -> Option<(usize, String)> {
    let nom = tant_que(c, i + 2, separe);
    if let Some(u) = profil(c, nom) {
        return Some(u);
    }
    // Une racine seule (`D:\`), suivie de la phrase, ne dit rien.
    let fin = fin(c, nom);
    let racine = a(c, nom).is_whitespace() && !entre(c, nom, fin).iter().any(|x| separe(*x));
    (fin > nom && !racine).then(|| (fin, format!("{}:{SUITE}", a(c, i))))
}

/// `Users\<nom>` à `i` : le profil de quelqu'un, quel qu'il soit. Un nom peut contenir des
/// espaces : sans dossier derrière lui, la phrase qui suit part avec.
fn profil(c: &[char], i: usize) -> Option<(usize, String)> {
    let apres = suit_mot(c, i, "users").or_else(|| suit_mot(c, i, "home"))?;
    let nom = tant_que(c, apres, separe);
    if nom == apres || !lettre(a(c, nom)) {
        return None;
    }
    let fin = fin(c, nom);
    let suite = if c.get(nom..fin)?.iter().any(|x| separe(*x)) {
        SUITE
    } else {
        ""
    };
    Some((fin, format!("{}{suite}", DossierDuProfil::Profil.marque())))
}

/// `\Users\<nom>` et `/home/<nom>` sans lecteur (ou après un `/c` à la façon d'Unix), et les
/// chemins internes de Windows (`\Device\…`).
fn sans_lecteur(c: &[char], i: usize) -> Option<(usize, String)> {
    let colle = lettre(avant(c, i));
    let unix = avant(c, i).is_ascii_alphabetic() && i >= 2 && separe(avant(c, i - 1));
    if separe(avant(c, i)) || (colle && !unix) {
        return None;
    }
    let nom = tant_que(c, i, separe);
    if let Some(p) = profil(c, nom) {
        return Some(p);
    }
    let apres = suit_mot(c, nom, "device").filter(|fin| separe(a(c, *fin)))?;
    Some(remplace(c, apres, r"\Device")).filter(|(fin, _)| *fin > apres)
}

/// Où finit `%NOM%` à `i`.
fn entre_pourcents(c: &[char], i: usize) -> Option<usize> {
    let fin = (i + 1..i + 2 + VARIABLE_MAX)
        .find(|j| !matches!(a(c, *j), '(' | ')' | '_' | '-') && !lettre(a(c, *j)))?;
    (fin > i + 1 && a(c, fin) == '%').then_some(fin + 1)
}
