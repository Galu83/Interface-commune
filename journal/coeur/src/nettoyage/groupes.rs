//! Un numéro donné en groupe derrière la virgule d'une liste : `"SN", ('4C53', '0001')`,
//! `"serial", [[52, 67], [83, 91]]`, `"serial", Some("…")`. Il part en entier, jusqu'à ce qui referme
//! le groupe. Dans le doute (jamais refermé, suivi d'autre chose), jusqu'au bout de la ligne, ou
//! jusqu'au mot qui annonce la ligne d'après.

use super::marques;
use crate::texte::{a, avant, blanc_de_ligne, debut_de_mot, lettre, suit_mot, tant_que};

/// Ce qui ouvre un groupe, et ce qui le ferme.
const GROUPES: [(char, char); 3] = [('(', ')'), ('[', ']'), ('{', '}')];

/// Ce que Rust écrit autour d'une valeur.
pub(super) const ENVELOPPES: [&str; 3] = ["some(", "ok(", "err("];

/// Les guillemets, et ce qui les ferme : un signe fermant écrit entre eux ne ferme pas le groupe.
const GUILLEMETS: [(char, char); 9] = [
    ('"', '"'),
    ('\'', '\''),
    ('`', '`'),
    ('«', '»'),
    ('“', '”'),
    ('‘', '’'),
    ('‹', '›'),
    ('„', '“'),
    ('‚', '‘'),
];

/// Ce qui peut refermer ce qui entoure la liste elle-même (`("serial", (…))`, `[("SN", […])]`).
const DEHORS: &str = ")]}>\"'`»”";

/// Ce qui commence le texte écrit derrière une valeur, et qui peut aussi en annoncer la suite.
const TIRETS: &str = ":=-–—→.";

/// Le groupe qui s'ouvre à `i`, blancs passés : où commence son contenu, et ce qui le fermera.
pub(super) fn ouvert(c: &[char], i: usize) -> Option<(usize, char)> {
    let i = tant_que(c, i, blanc_de_ligne);
    let (dedans, ferme) = match GROUPES.iter().find(|(ouvre, _)| *ouvre == a(c, i)) {
        Some((_, ferme)) => (i + 1, *ferme),
        None => (ENVELOPPES.iter().find_map(|e| suit_mot(c, i, e))?, ')'),
    };
    Some((tant_que(c, dedans, blanc_de_ligne), ferme))
}

/// Où finit le contenu du groupe qui commence à `debut` et que `ferme` fermera, sans dépasser `max` :
/// à sa fermeture, groupes imbriqués passés, si elle finit la valeur ; sinon au bout de la ligne, ou là
/// où `arrete` le dit. `;`, `|` et les autres mots annonceurs n'y coupent rien. `numero` dit si ce qui
/// est écrit là ressemble à un numéro.
pub(super) fn bout(
    c: &[char],
    (debut, ferme): (usize, char),
    max: usize,
    arrete: impl Fn(usize) -> bool,
    numero: impl Fn(&[char], usize) -> bool,
) -> usize {
    let (mut fin, mut a_fermer, mut guillemet) = (debut, vec![ferme], None);
    let unite = unite(c, debut);
    // Un groupe sans une lettre (`()`, `[]`) n'est pas la valeur : elle est derrière lui.
    let mut plein = false;
    while fin < max
        && let Some(&x) = c.get(fin)
    {
        if (x.is_whitespace() && !blanc_de_ligne(x)) || arrete(fin) {
            break;
        }
        if let Some(n) = marques::longueur(c, fin) {
            (fin, plein) = (fin + n, true);
            continue;
        }
        plein |= lettre(x);
        if let Some(ouvert) = guillemet {
            if ferme_le_guillemet(c, fin, ouvert, unite) {
                guillemet = None;
            }
        } else if let Some(ouvert) = guillemet_ouvert(c, fin) {
            guillemet = Some(ouvert);
        } else if let Some((_, ferme)) = GROUPES.iter().find(|(ouvre, _)| *ouvre == x) {
            a_fermer.push(*ferme);
        } else if a_fermer.last() == Some(&x) {
            a_fermer.pop();
            // D'une autre sorte que le premier (`[] (4C53)`), il ne le refermerait pas au second nettoyage.
            if a_fermer.is_empty() && x == ferme && plein && finit_la_valeur(c, fin + 1, &numero) {
                break;
            }
        }
        fin += 1;
    }
    fin
}

/// Par combien d'antislashs s'écrit un seul, dans le texte où commence ce groupe : un, ou deux si ce texte
/// est cité (`\"SN\", ('\\'')`), comme le montre le guillemet qui ferme le nom, juste devant le groupe.
fn unite(c: &[char], debut: usize) -> usize {
    (debut.saturating_sub(LUES)..debut)
        .rev()
        .find(|j| GUILLEMETS.iter().any(|(_, ferme)| *ferme == a(c, *j)))
        .map_or(1, |j| antislashs(c, j) + 1)
}

/// Le guillemet ouvert à `i` : ce qui le fermera, et combien d'antislashs le précèdent (un texte cité
/// dans un texte cité). Une apostrophe entre deux lettres (`l'erreur`) n'ouvre rien, sauf derrière la ou
/// les deux lettres que Rust et Python écrivent devant un texte (`b'…'`, `rb'…'`).
fn guillemet_ouvert(c: &[char], i: usize) -> Option<(char, usize)> {
    let (_, ferme) = GUILLEMETS.iter().find(|(ouvre, _)| *ouvre == a(c, i))?;
    let prefixe =
        |n: usize| i >= n && debut_de_mot(c, i - n) && (i - n..i).all(|j| "bBrRuUfF".contains(a(c, j)));
    (!apostrophe(c, i) || (0..=2).any(prefixe)).then(|| (*ferme, antislashs(c, i)))
}

/// Une apostrophe entre deux lettres.
fn apostrophe(c: &[char], i: usize) -> bool {
    "'’".contains(a(c, i)) && lettre(avant(c, i)) && lettre(a(c, i + 1))
}

/// Le signe écrit à `i` ferme-t-il ce guillemet ? Un guillemet cité (`\"` dans `"…"`, `\\\"` dans
/// `\"…\"`) a plus d'antislashs devant lui ; des antislashs cités vont par deux, chacun écrit avec
/// `unite` antislashs ([`unite`]).
fn ferme_le_guillemet(c: &[char], i: usize, (ferme, devant): (char, usize), unite: usize) -> bool {
    let tour = 2 * unite.max(devant + 1);
    a(c, i) == ferme && !apostrophe(c, i) && antislashs(c, i) % tour == devant
}

/// Combien d'antislashs précèdent `i`.
fn antislashs(c: &[char], i: usize) -> usize {
    c.iter().take(i).rev().take_while(|x| **x == '\\').count()
}

/// Ce qui est écrit à `i`, derrière la fermeture du groupe, est-il autre chose que la suite du
/// numéro ? Derrière un groupe non vide, il l'est derrière une fin de ligne, `;`, `|`, ou une virgule qui n'ouvre pas un autre
/// groupe (`Some(52), Some(67)`). Derrière un signe (` : disque plein`), ou ce qui referme la liste
/// elle-même, il l'est s'il ne ressemble pas à un numéro. Sans rien pour les séparer
/// (`(usb) 4C530001234`), c'en est la suite.
fn finit_la_valeur(c: &[char], i: usize, numero: &impl Fn(&[char], usize) -> bool) -> bool {
    let colle = tant_que(c, i, blanc_de_ligne);
    let dehors = referme(c, colle);
    let x = a(c, dehors);
    if dehors >= c.len() || (x.is_whitespace() && !blanc_de_ligne(x)) || ";|".contains(x) {
        return true;
    }
    if x == ',' {
        return dehors > colle || ouvert(c, dehors + 1).is_none();
    }
    let separe = TIRETS.contains(x) && (!"-.".contains(x) || !lettre(a(c, dehors + 1)));
    (dehors > colle || separe) && !suivi_d_un_numero(c, dehors, numero)
}

/// Où finit ce qui, écrit à `i`, referme la liste et ce qui l'entoure. Un guillemet n'en est que collé à
/// ce qui le précède et loin de ce qui le suit : sinon, il ouvre un texte (`(usb) "4C53"`). Des
/// antislashs n'en sont que devant un tel guillemet (`\"`), ou dans une fin de ligne écrite `\n`.
fn referme(c: &[char], i: usize) -> usize {
    let mut fin = i;
    while fin < c.len() {
        let signe = tant_que(c, fin, |x| x == '\\');
        let x = a(c, signe);
        if signe > fin && "nrt".contains(x) {
            fin = signe + 1;
            continue;
        }
        let droit = "\"'`".contains(x);
        let ouvre = droit && (blanc_de_ligne(avant(c, fin)) || lettre(a(c, signe + 1)));
        if !(blanc_de_ligne(x) || DEHORS.contains(x)) || ouvre || (signe > fin && !droit) {
            break;
        }
        fin = signe + 1;
    }
    fin
}

/// Combien de lettres, derrière un groupe, disent si la suite est un numéro.
const LUES: usize = 64;

/// Les [`LUES`] lettres écrites à `i`, blancs et signes passés, ressemblent-elles à un numéro ? Une
/// marque déjà posée n'en est pas un, et arrête la lecture : le second nettoyage lirait sinon autre
/// chose que le premier.
fn suivi_d_un_numero(c: &[char], i: usize, numero: impl Fn(&[char], usize) -> bool) -> bool {
    let i = tant_que(c, i, |x| blanc_de_ligne(x) || TIRETS.contains(x));
    let borne = c.len().min(i + LUES);
    let fin = (i..borne)
        .find(|j| {
            marques::longueur(c, *j).is_some() || (a(c, *j).is_whitespace() && !blanc_de_ligne(a(c, *j)))
        })
        .unwrap_or(borne);
    let lues = c.get(..fin).unwrap_or(c);
    let debut = tant_que(lues, i, |x| !lettre(x));
    debut < fin && numero(lues, debut)
}
