//! Les identifiants d'appareils de Windows (`\\?\hid#vid_…`, `BTHENUM\…`) : le fabricant et le
//! modèle restent s'ils sont écrits `VID` et `PID`, le reste devient une empreinte.

use super::{Sel, chemins, marques};
use crate::texte::{a, avant, debut_de_mot, entre, fin_de_valeur, lettre, separe, suit_mot, tant_que};

/// Les familles d'appareils, telles qu'elles commencent un identifiant.
const FAMILLES: [&str; 20] = [
    "hid",
    "usb",
    "usbstor",
    "usbprint",
    "bth",
    "bthenum",
    "bthle",
    "bthledevice",
    "bthhfenum",
    "bluetooth",
    "bluetoothle",
    "swd",
    "hdaudio",
    "pci",
    "display",
    "monitor",
    "acpi",
    "root",
    "scsi",
    "storage",
];

/// Le plus long nom de famille.
const FAMILLE_MAX: usize = 11;

/// Ce qui suit la famille compte dès cette longueur (« usb#3 » est un numéro de prise).
const SUITE_MIN: usize = 4;

pub(super) fn ici(c: &[char], i: usize, sel: &Sel) -> Option<(usize, String)> {
    let fin = apres_le_prefixe(c, i).or_else(|| famille(c, i))?;
    Some((fin, etiquette(entre(c, i, fin), sel)))
}

/// `\\?\…` ou `\\.\…`, sauf un chemin de fichier, qui n'est pas du matériel, et `\\.\DISPLAY1`,
/// le même sur tous les PC.
fn apres_le_prefixe(c: &[char], i: usize) -> Option<usize> {
    let long = chemins::prefixe(c, i);
    let debut = i + long;
    let dans_un_chemin = avant(c, i) == ':' && i >= 2 && chemins::lecteur(c, i - 2);
    // `\\?\UNC\…` est un chemin réseau, et `\\?\UNC` seul n'est rien de privé.
    let reseau = suit_mot(c, debut, "unc").is_some_and(|f| separe(a(c, f)) || fin_de_valeur(c, debut) == f);
    let fichier = dans_un_chemin || reseau || chemins::lecteur(c, debut) || a(c, debut) == '%';
    if long == 0 || fichier || ecran(c, debut) {
        return None;
    }
    let mot = fin_de_valeur(c, debut);
    let dossiers = entre(c, debut, mot).iter().any(|x| separe(*x)) || chemins::dans_la_phrase(c, mot) > 0;
    let fin = if dossiers && famille(c, debut).is_none() {
        // `\\?\Volume{…}\Mon dossier\x`, `\\.\pipe\…` : des espaces peuvent suivre.
        chemins::fin(c, debut)
    } else {
        mot
    };
    (fin > debut).then_some(fin)
}

/// `DISPLAY1`, sans rien de plus que son numéro.
fn ecran(c: &[char], i: usize) -> bool {
    suit_mot(c, i, "display").is_some_and(|numero| {
        let fin = tant_que(c, numero, |x| x.is_ascii_digit());
        fin > numero && !lettre(a(c, fin))
    })
}

/// `HID\VID_…`, `usb#vid_…`.
fn famille(c: &[char], i: usize) -> Option<usize> {
    if !debut_de_mot(c, i) || !a(c, i).is_ascii_alphabetic() {
        return None;
    }
    let mot = (i..=i + FAMILLE_MAX).find(|j| !lettre(a(c, *j)))?;
    if !matches!(a(c, mot), '\\' | '#') || !FAMILLES.iter().any(|f| suit_mot(c, i, f) == Some(mot)) {
        return None;
    }
    let fin = fin_de_valeur(c, mot);
    (fin - mot > SUITE_MIN).then_some(fin)
}

/// `VID:PID#numéro-empreinte`, ou `#numéro-empreinte` quand l'identifiant ne dit pas le fabricant.
fn etiquette(identifiant: &[char], sel: &Sel) -> String {
    let marque = marques::numero(&sel.empreinte(seps_simples(identifiant)));
    match (champ(identifiant, "vid_"), champ(identifiant, "pid_")) {
        (Some(vid), Some(pid)) => format!("{vid}:{pid}{marque}"),
        (Some(_) | None, _) => marque,
    }
}

/// L'identifiant, ses séparateurs doublés ramenés à un : la même empreinte dans un texte cité.
fn seps_simples(identifiant: &[char]) -> impl Iterator<Item = char> {
    let precedents = std::iter::once('\0').chain(identifiant.iter().copied());
    identifiant
        .iter()
        .copied()
        .zip(precedents)
        .filter(|(x, p)| !(*x == '\\' && *p == '\\'))
        .map(|(x, _)| x)
}

/// Les quatre chiffres hexadécimaux après `cle`.
fn champ(identifiant: &[char], cle: &str) -> Option<String> {
    let debut = (0..identifiant.len()).find_map(|i| suit_mot(identifiant, i, cle))?;
    let fin = tant_que(identifiant, debut, |x| x.is_ascii_hexdigit());
    (fin >= debut + 4).then(|| {
        entre(identifiant, debut, debut + 4)
            .iter()
            .map(char::to_ascii_uppercase)
            .collect()
    })
}
