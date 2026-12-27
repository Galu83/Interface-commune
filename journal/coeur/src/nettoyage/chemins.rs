//! Les dossiers du profil et tout ce qui les suit, puis tout autre chemin : ni dossier, ni nom de
//! fichier ne reste.

use super::Caches;
use super::DossierDuProfil;
use super::marques::{CHEMIN, SUITE};
use crate::texte::{
    Morceau, a, avant, blanc_de_ligne, debut_de_mot, depuis, ecrit, entre, lettre, mal_lu, separe, suit,
    suit_mot, tant_que,
};

/// Les dossiers d'Unix sous lesquels sont les fichiers de quelqu'un, à la racine : un disque ou un
/// partage branché (`/run/media`, `/run/user/…/gvfs`), un serveur, un logiciel posé à part, un fichier
/// provisoire (`private` : leur vraie place sur un Mac). `/dev`, `/etc`, `/proc`, `/sys` et `/usr` n'y
/// sont pas : ils sont les mêmes chez tout le monde, et disent d'où vient une panne.
const RACINES: [&str; 10] = [
    "mnt", "media", "volumes", "root", "run", "tmp", "srv", "opt", "var", "private",
];

/// Les ruches du registre de Windows.
const RUCHES: [&str; 10] = [
    "hkcu",
    "hklm",
    "hkcr",
    "hku",
    "hkcc",
    "hkey_current_user",
    "hkey_local_machine",
    "hkey_classes_root",
    "hkey_users",
    "hkey_current_config",
];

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
    ecrit_un_lecteur(c, i) && debut_de_mot(c, i)
}

/// `X:\` à `i`, même collé à un mot.
pub(super) fn ecrit_un_lecteur(c: &[char], i: usize) -> bool {
    a(c, i).is_ascii_alphabetic() && a(c, i + 1) == ':' && separe(a(c, i + 2))
}

/// Où finit le chemin qui commence avant `i`, blancs de la fin laissés à la phrase. Un nom de
/// dossier peut contenir des espaces, des virgules et des apostrophes : dans le doute, la phrase
/// qui suit part avec.
pub(super) fn fin(c: &[char], i: usize) -> usize {
    let mut j = i;
    while let Some(&x) = c.get(j) {
        if let Some(apres) = entre_crochets(c, j) {
            j = apres;
            continue;
        }
        let arret = match x {
            '"' | '<' | '>' | '|' | '»' => true,
            ':' => {
                // Le `:` d'un lecteur, ou d'un port (`:8080/`), a un séparateur derrière lui : il
                // n'arrête pas.
                let suivant = a(c, j + 1);
                let port = tant_que(c, j + 1, |x| x.is_ascii_digit());
                !separe(a(c, port)) && (!lettre(suivant) || suivant.is_numeric())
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

/// Où finit l'adresse IPv6 d'un serveur, écrite entre crochets à `i` (`[2001:db8::1]`).
pub(super) fn entre_crochets(c: &[char], i: usize) -> Option<usize> {
    if a(c, i) != '[' {
        return None;
    }
    let adresse = tant_que(c, i + 1, |x| lettre(x) || matches!(x, ':' | '.' | '%'));
    (adresse > i + 1 && a(c, adresse) == ']').then_some(adresse + 1)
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
    // Un dossier et un nom derrière (`…\Nom Prénom\x` quand le profil est `…\Nom` : c'en est
    // un autre).
    let dessous = suite.iter().any(|x| separe(*x)) && suite.iter().any(|x| !separe(*x));
    if dessous {
        (fin, format!("{marque}{SUITE}"))
    } else {
        (apres, marque.to_string())
    }
}

/// Tout autre chemin. Le nom d'une variable ou d'une ruche du registre reste, hors du morceau : une
/// donnée qu'il contiendrait est l'affaire de sa propre règle.
pub(super) fn ici(c: &[char], i: usize) -> Option<Morceau> {
    let debut = i + prefixe(c, i);
    if lecteur(c, debut) {
        return depuis(i, du_lecteur(c, debut));
    }
    // Derrière son lecteur (`C:`), ce n'est pas un chemin à part.
    if avant(c, i) == ':' && i >= 2 && lecteur(c, i - 2) {
        return None;
    }
    match a(c, i) {
        '%' => variable(c, i),
        x if separe(x) => depuis(i, sans_lecteur(c, i)),
        _ => None,
    }
    .or_else(|| ruche(c, i))
    .or_else(|| depuis(i, relatif(c, i).map(|fin| (fin, CHEMIN.to_string()))))
}

/// `%NOM%\…` : la suite de la variable.
fn variable(c: &[char], i: usize) -> Option<Morceau> {
    let nom = entre_pourcents(c, i).filter(|fin| separe(a(c, *fin)))?;
    depuis(nom, Some(remplace(c, nom, ""))).filter(|m| m.fin > nom)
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

/// Ce qui peut faire un nom de dossier ou de fichier, sans blanc.
fn de_chemin(x: char) -> bool {
    lettre(x) || "._-~$&+@!#{}')".contains(x)
}

/// Où finit le mot d'un chemin, le port d'un serveur (`a\\nas:8080\x`) ou son adresse entre crochets
/// (`a\\[2001:db8::1]\x`) compris : un seul, pour ne pas relire sans fin une longue ligne qui en
/// serait pleine.
fn fin_du_mot(c: &[char], i: usize) -> usize {
    let mot = |j| tant_que(c, j, |x| de_chemin(x) || separe(x));
    let fin = mot(i);
    let port = || {
        let apres = tant_que(c, fin + 1, |x| x.is_ascii_digit());
        (a(c, fin) == ':' && apres > fin + 1).then_some(apres)
    };
    let serveur = entre_crochets(c, fin).or_else(port);
    serveur.filter(|apres| separe(a(c, *apres))).map_or(fin, mot)
}

/// Un chemin qui ne part pas d'un lecteur : `~\…`, `/mnt/…`, ou un mot à deux `\` ou plus.
fn relatif(c: &[char], i: usize) -> Option<usize> {
    let x = avant(c, i);
    // Un signe devant (`'/mnt/…`, `./tmp/…`) n'empêche pas une racine d'Unix ; un mot, si (`src/var/x`).
    if a(c, i) == '/' && debut_de_mot(c, i) && !separe(x) && sous_une_racine(c, i) {
        return Some(fin(c, i));
    }
    if de_chemin(x) || separe(x) {
        return None;
    }
    if a(c, i) == '~' && separe(a(c, i + 1)) && nom(c, tant_que(c, i, |x| x == '~' || separe(x))) {
        return Some(fin(c, i));
    }
    // Un signe collé devant (`'Documents…`, `-x`, `/x`) part avec le chemin.
    let mot = fin_du_mot(c, i);
    let inverses = separateurs(c, i, mot);
    if inverses == 0 {
        return None;
    }
    // `a\b/c` : un `/` de plus vaut un `\` de plus.
    let dans_le_mot = inverses + usize::from(entre(c, i, mot).contains(&'/'));
    // `\\x\y` est l'affaire du chemin réseau, `\d \w` celle de personne.
    let depuis_la_racine = a(c, i) == '\\' && (separe(a(c, i + 1)) || dans_le_mot == 1);
    if depuis_la_racine || (dans_le_mot == 1 && dans_la_phrase(c, mot) == 0) {
        return None;
    }
    Some(dernier_dossier(c, i, mot))
}

/// Où finit un chemin de `i` à `fin`, une fois compté ce qui le continue plus loin sur la ligne,
/// même derrière un blanc ou une virgule (`a\b c, d\e`) : dans le doute, la phrase qui suit part
/// avec. Sans rien d'un chemin derrière lui, il s'arrête où il est.
fn dernier_dossier(c: &[char], i: usize, fin_lue: usize) -> usize {
    let bout = fin(c, fin_lue);
    let d_unix = || (i..fin_lue).any(|j| a(c, j) == '/' && sous_une_racine(c, j));
    let continue_plus_loin = || separateurs(c, fin_lue, bout) > 0 || d_unix();
    let suite = entre(c, i, fin_lue).contains(&'\\') && continue_plus_loin();
    if suite { bout } else { fin_lue }
}

/// `/mnt/…` et les autres [`RACINES`] d'Unix.
fn sous_une_racine(c: &[char], i: usize) -> bool {
    let racine = tant_que(c, i, separe);
    let dossier = RACINES.iter().find_map(|r| suit_mot(c, racine, r));
    dossier.is_some_and(|apres| separe(a(c, apres)) && nom(c, tant_que(c, apres, separe)))
}

/// `HKCU\…` : la ruche reste (elle ne dit rien de personne), sa suite part.
fn ruche(c: &[char], i: usize) -> Option<Morceau> {
    if separe(avant(c, i)) || !debut_de_mot(c, i) {
        return None;
    }
    let apres = RUCHES.iter().find_map(|r| suit_mot(c, i, r))?;
    let apres = apres + usize::from(a(c, apres) == ':');
    let cle = tant_que(c, apres, separe);
    if cle == apres || !nom(c, cle) {
        return None;
    }
    let mot = tant_que(c, cle, |x| de_chemin(x) || separe(x));
    let fin = dernier_dossier(c, i, mot);
    depuis(apres, Some((fin, format!(r"\{CHEMIN}"))))
}

/// Ce qui est à `i` peut-il commencer un nom de dossier ?
fn nom(c: &[char], i: usize) -> bool {
    lettre(a(c, i)) || matches!(a(c, i), '.' | '_' | '~' | '-' | '$' | '{')
}

/// Les séparateurs de dossiers qui suivent un mot, dans sa phrase : un nom de dossier peut
/// contenir tout blanc de la ligne (une insécable, `U+2007`…), pas seulement l'espace.
pub(super) fn dans_la_phrase(c: &[char], mot: usize) -> usize {
    let phrase = tant_que(c, mot, |x| de_chemin(x) || separe(x) || blanc_de_ligne(x));
    separateurs(c, mot, phrase)
}

/// Les `\` qui séparent des dossiers, entre `debut` et `fin`. Celui de `\n`, `\r`, `\t` ou `\0` (un
/// retour à la ligne cité par Rust) n'en est un que si son mot en a un vrai.
fn separateurs(c: &[char], debut: usize, fin: usize) -> usize {
    let (mut total, mut vrais, mut douteux) = (0, 0, 0);
    for j in debut..=fin {
        if j == fin || blanc_de_ligne(a(c, j)) {
            total += if vrais > 0 { vrais + douteux } else { 0 };
            (vrais, douteux) = (0, 0);
        }
        if j == fin || a(c, j) != '\\' || avant(c, j) == '\\' || mal_lu::echappee_ici(c, j) {
            continue;
        }
        let apres = tant_que(c, j, separe);
        if !nom(c, apres) && entre_crochets(c, apres).is_none() && !devant_un_prefixe(c, j, apres) {
            continue;
        }
        if apres == j + 1 && matches!(a(c, apres), 'n' | 'r' | 't' | '0') {
            douteux += 1;
        } else {
            vrais += 1;
        }
    }
    total
}

/// Les séparateurs de `debut` à `fin`, collés derrière un mot, sont-ils aussi ceux d'un préfixe
/// (`a\b\\?\C:\x`) ?
fn devant_un_prefixe(c: &[char], debut: usize, fin: usize) -> bool {
    let signes = tant_que(c, fin, |x| x == '?');
    let prefixe = signes == fin + 2 || (signes == fin + 1 && fin >= debut + 2);
    prefixe && separe(a(c, signes)) && de_chemin(avant(c, debut))
}

/// Où finit `%NOM%` à `i`.
fn entre_pourcents(c: &[char], i: usize) -> Option<usize> {
    let fin = (i + 1..i + 2 + VARIABLE_MAX)
        .find(|j| !matches!(a(c, *j), '(' | ')' | '_' | '-') && !lettre(a(c, *j)))?;
    (fin > i + 1 && a(c, fin) == '%').then_some(fin + 1)
}
