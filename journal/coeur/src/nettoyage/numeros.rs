//! Les numéros : de série, de compte Windows (SID), et les longues suites hexadécimales. Chacun
//! devient son empreinte.
//!
//! Un numéro annoncé (« série », « S/N », « clé : »…) est caché avec **tout le champ** qui suit
//! le mot annonceur, quoi qu'il contienne : on ne cherche plus où finit le numéro, on cache trop
//! plutôt que pas assez. Les mots annonceurs et leur forme sont tous dans [`ANNONCEURS`], que les
//! essais lisent pour en tirer leurs formes. Les numéros que rien n'annonce (un compte, une
//! longue suite hexadécimale) se reconnaissent à leur forme.

use super::{Sel, marques};
use crate::texte::{JOINTURE, a, avant, blanc_de_ligne, entre, lettre, plier, suit, suit_mot, tant_que};

/// Une suite hexadécimale compte comme un numéro à partir de cette longueur.
const HEXA_MIN: usize = 12;

/// Comment un mot annonceur peut être collé derrière un autre mot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colle {
    /// Jamais : une lettre juste devant, ce n'est pas lui (« aSN », « clés »).
    Jamais,
    /// Seulement quand un signe le suit (`ProductKey=…`, `phoneNumber: …`).
    AvecUnSigne,
    /// Toujours (« deviceSerial », « numéro de série »).
    Toujours,
}

/// Un mot annonceur, et sa forme.
#[derive(Debug, Clone, Copy)]
pub struct Annonceur {
    /// Le mot, plié (minuscules, sans accent). Un blanc y vaut un ou plusieurs blancs, tirets,
    /// points ou soulignés, ou rien du tout : « Service Tag », « serviceTag », « S.N. », « SN. ».
    pub mot: &'static str,
    /// Peut-il être collé derrière un autre mot ?
    pub colle: Colle,
    /// N'annonce-t-il une valeur que suivi d'un signe (`clé : …`), de [`MOTS_MAX`] mots au plus
    /// puis d'un signe (`clé de produit : …`), ou d'un blanc et de morceaux qui ressemblent à un
    /// numéro (`clé USB 4C4C-4544`, voir [`ressemble_a_un_numero`]) ? Sans cela, c'est un mot
    /// ordinaire (« la clé USB », « le numéro 3 sur 12 »). Sinon, il annonce toujours tout ce qui
    /// le suit, et s'il est suivi d'une de ses [`SUITES`] (« serialNumber », « série n° »), ce
    /// qui suit celle-ci.
    pub signe: bool,
    /// Un chiffre collé juste derrière lui l'annonce-t-il (`n°12345678`, `SN7XYZ1234`) ? Alors
    /// le morceau collé (jusqu'au blanc suivant) doit ressembler à lui seul à un numéro : un
    /// chiffre et au moins [`MORCEAU_MIN`] signes ; « n°2 », « page n°3 sur 12 » restent
    /// lisibles. Seulement pour un mot qu'un chiffre ne peut pas prolonger en un autre nom : une
    /// abréviation (« SN », « S/N »), un mot qui finit par un signe (« n° », « Ser. No. »). Un
    /// mot entier suivi d'un chiffre est le plus souvent un nom du code (`serial0`, `key1`).
    pub chiffre: bool,
}

const fn annonceur(mot: &'static str, colle: Colle, signe: bool, chiffre: bool) -> Annonceur {
    Annonceur {
        mot,
        colle,
        signe,
        chiffre,
    }
}

/// Tous les mots qui annoncent un numéro, avec leur forme : un annonceur de plus s'ajoute ici, et
/// nulle part ailleurs. Écrits échappés ou mal lus (`SÃ©rie`, `s%C3%A9rie`, `num?ro`), ils se
/// reconnaissent comme les noms (`texte::suit`). Le premier qui convient l'emporte :
/// « seriennummer » avant « serie », « s n. » avant « sn ». Les essais en tirent leurs formes
/// (seul, collé, suivi de mots, d'un signe, d'un chiffre collé) : un annonceur ajouté ici y est
/// tiré sans rien de plus.
pub const ANNONCEURS: [Annonceur; 16] = [
    annonceur("seriennummer", Colle::Toujours, false, false),
    annonceur("serie", Colle::Toujours, false, false),
    annonceur("serial", Colle::Toujours, false, false),
    annonceur("s/n", Colle::Jamais, false, true),
    annonceur("s n.", Colle::Jamais, false, true),
    annonceur("sn", Colle::Jamais, false, true),
    annonceur("ser no.", Colle::Jamais, false, true),
    annonceur("cle", Colle::Jamais, true, false),
    annonceur("numero", Colle::Jamais, true, false),
    annonceur("n°", Colle::Jamais, true, true),
    annonceur("nº", Colle::Jamais, true, true),
    annonceur("key", Colle::AvecUnSigne, true, false),
    annonceur("number", Colle::AvecUnSigne, true, false),
    annonceur("service tag", Colle::AvecUnSigne, true, false),
    annonceur("asset tag", Colle::AvecUnSigne, true, false),
    annonceur("product id", Colle::AvecUnSigne, true, false),
];

/// Ce qui peut suivre un annonceur qui annonce toujours (« série »), collé ou non, sans éloigner
/// son numéro.
const SUITES: [&str; 8] = ["number", "numero", "num", "no", "n", "id", "key", "nr"];

/// Un mot plus court que ce nombre de lettres ne se cherche que tel quel : deux lettres, dont une
/// illisible, ce serait n'importe quoi.
const MAL_LU_MIN: usize = 3;

/// Combien de morceaux (jusqu'au blanc suivant) [`ressemble_a_un_numero`] regarde.
const MORCEAUX: usize = 3;

/// Un de ces morceaux ressemble à un numéro s'il a un chiffre et au moins ce nombre de signes
/// (lettres, chiffres, `-`) : « numéro 4C4C-4544 » est caché, « le numéro 3 sur 12 » reste
/// lisible.
const MORCEAU_MIN: usize = 4;

/// Ou bien, ils ressemblent à un numéro s'ils ont ensemble au moins ce nombre de chiffres
/// (« numéro 06 12 34 56 78 ») : « la clé USB 3.0 » (2) et « le numéro 3 sur 12 » (3) restent.
const CHIFFRES_MIN: usize = 4;

/// Combien de mots peuvent séparer un annonceur de son signe (`clé de produit : …`).
const MOTS_MAX: usize = 3;

/// Ce que Rust écrit autour d'une valeur.
const ENVELOPPES: [&str; 3] = ["some(", "ok(", "err("];

/// Ce qui peut suivre un mot annonceur, juste derrière lui, en plus d'un blanc ou d'une fin de
/// ligne : un signe qui annonce, un guillemet ou une parenthèse qui ouvre ou qui ferme le mot.
/// Derrière une virgule, un point, ou rien, il n'annonce rien (`SN, n° 4`) ; derrière un
/// chiffre, seulement s'il le permet ([`Annonceur::chiffre`]).
const DERRIERE_LA_CLE: &str = "_-:=#>→\\\"'([«“`”»)]";

/// Ce qui peut fermer un mot annonceur entre guillemets droits, avant son signe : `"key":"…"`,
/// `\"key\":…`. Un guillemet droit ouvre aussi bien qu'il ferme : sans signe derrière lui, il
/// ouvre la valeur (`serial "XYZ12"`).
const GUILLEMETS: &str = "\\\"'`";

/// Ce qui ne fait que fermer un mot annonceur entre guillemets ou entre parenthèses
/// (`«série» : …`, `“serial”: …`, `(série) …`, `[SerialNumber] …`) : l'annonce continue derrière,
/// comme si le mot finissait là.
const FERMANTS: &str = "”»)]";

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
    let valeur = valeur_annoncee(c, i)?;
    let debut = valeur.debut;
    let fin = fin_du_champ(c, valeur);
    // Rien, ou une marque déjà posée et rien d'autre : rien à cacher.
    (fin > debut && marques::longueur(c, debut) != Some(fin - debut)).then_some((debut, fin))
}

/// La valeur qu'annonce un mot.
#[derive(Clone, Copy)]
struct Valeur {
    /// Où elle commence.
    debut: usize,
    /// Ce qui la fermera, si elle s'ouvre par un guillemet ou une parenthèse.
    ferme: Option<char>,
    /// L'annonceur était seul au bout de sa ligne : la valeur est toute la ligne qui suit.
    ligne_suivante: bool,
}

/// La valeur qu'annonce le mot écrit à `i`, s'il en annonce une.
fn valeur_annoncee(c: &[char], i: usize) -> Option<Valeur> {
    let (cle, annonceur) = cle_valable(c, i)?;
    let mut debut = entre_deux(c, cle);
    if !annonceur.signe
        && let Some(fin) = suite(c, debut)
    {
        // « série n° 12 », « serial number : 12 ».
        debut = entre_deux(c, fin);
    }
    // Ce qui ferme le mot (`«série» : …`, `(numéro) 4C4C-4544`) : le mot finit derrière lui, et
    // ce qui le suit doit pouvoir suivre un mot annonceur (`«série», vue` n'annonce rien).
    let mut mot_fini = cle;
    let fermant = tant_que(c, debut, |x| FERMANTS.contains(x));
    if fermant > debut {
        if !derriere_le_mot(a(c, fermant)) {
            return None;
        }
        (debut, mot_fini) = (entre_deux(c, fermant), fermant);
    }
    // Le signe, ou derrière un guillemet qui ferme le mot (`"key":"…"`) ; sans guillemet,
    // `ferme_le_mot` est `debut`, et c'est le même signe.
    let ferme_le_mot = tant_que(c, debut, |x| GUILLEMETS.contains(x));
    let signe = signe(c, debut).or_else(|| signe(c, entre_deux(c, ferme_le_mot)));
    if annonceur.colle == Colle::AvecUnSigne && lettre(avant(c, i)) && signe.is_none() {
        return None;
    }
    let apres = signe.map_or(debut, |s| tant_que(c, s, blanc_de_ligne));
    if fin_de_ligne(a(c, apres)) {
        return ligne_suivante(c, apres, annonceur.signe && signe.is_none());
    }
    if annonceur.signe && signe.is_none() {
        // Un chiffre collé au mot (`n°12345678`) : `apres_la_cle` l'a déjà pesé.
        let annonce = a(c, cle).is_numeric()
            || (blanc_de_ligne(a(c, mot_fini))
                && (signe_apres_des_mots(c, debut) || ressemble_a_un_numero(c, debut)));
        // Sans signe, la valeur commence au premier morceau, guillemets et parenthèses compris :
        // `numéro (555) 000-0000` part en entier.
        return annonce.then_some(Valeur {
            debut,
            ferme: None,
            ligne_suivante: false,
        });
    }
    let (debut, ferme) = valeur(c, debut);
    Some(Valeur {
        debut,
        ferme,
        ligne_suivante: false,
    })
}

/// Un annonceur seul au bout de sa ligne (des blancs et un signe permis derrière lui) annonce la
/// première ligne non vide qui suit, en entier (`SerialNumber\r\n7XYZ123`). `sans_signe` : il
/// n'annonce que si elle commence par des morceaux qui ressemblent à un numéro. Une ligne qui
/// commence elle-même par un annonceur qui annonce toujours est à lui.
fn ligne_suivante(c: &[char], apres: usize, sans_signe: bool) -> Option<Valeur> {
    let ligne = tant_que(c, apres, char::is_whitespace);
    let a_lui = cle_valable(c, ligne).is_some_and(|(_, autre)| !autre.signe);
    let annonce = !a_lui && !(sans_signe && !ressemble_a_un_numero(c, ligne));
    annonce.then_some(Valeur {
        debut: ligne,
        ferme: None,
        ligne_suivante: true,
    })
}

/// Le mot annonceur écrit à `i`, s'il est suivi de ce qui le fait annoncer (un blanc, une fin de
/// ligne, un signe, ce qui ouvre une valeur ou ferme le mot, un chiffre collé qu'il permet), et
/// où il finit.
fn cle_valable(c: &[char], i: usize) -> Option<(usize, Annonceur)> {
    let (cle, annonceur) = apres_la_cle(c, i)?;
    let derriere = a(c, cle);
    // Un chiffre juste derrière : `apres_la_cle` ne le rend que pesé (`Annonceur::chiffre`).
    (derriere_le_mot(derriere) || derriere.is_numeric()).then_some((cle, annonceur))
}

/// Ce qui, juste derrière un mot annonceur, le fait annoncer : un blanc, une fin de ligne, ou un
/// signe de [`DERRIERE_LA_CLE`].
fn derriere_le_mot(x: char) -> bool {
    blanc_de_ligne(x) || fin_de_ligne(x) || DERRIERE_LA_CLE.contains(x)
}

/// Ce qui peut séparer un annonceur de sa valeur, ou de son signe.
fn entre_deux(c: &[char], j: usize) -> usize {
    tant_que(c, j, |x| blanc_de_ligne(x) || "_-°.".contains(x))
}

/// Une fin de ligne.
fn fin_de_ligne(x: char) -> bool {
    x.is_whitespace() && !blanc_de_ligne(x)
}

/// Où finit, à `j`, une des [`SUITES`], si rien ne la prolonge.
fn suite(c: &[char], j: usize) -> Option<usize> {
    SUITES
        .iter()
        .filter_map(|s| suit_mot(c, j, s))
        .find(|fin| !lettre(a(c, *fin)))
}

/// Où finit le signe qui annonce une valeur, écrit à `j` : `:`, `=`, `#`, `→`, ou `->` (son `-`
/// déjà passé).
fn signe(c: &[char], j: usize) -> Option<usize> {
    let fleche = a(c, j) == '>' && avant(c, j) == '-';
    (fleche || signe_seul(a(c, j))).then_some(j + 1)
}

/// Un signe qui annonce une valeur à lui seul.
fn signe_seul(x: char) -> bool {
    matches!(x, ':' | '=' | '#' | '→')
}

/// Des mots (ce qui n'est ni un blanc ni un signe), [`MOTS_MAX`] au plus, puis un signe (`clé de
/// produit : …`). Un annonceur qui annonce toujours arrête la recherche (« numéro de série : … ») :
/// la valeur est à lui.
fn signe_apres_des_mots(c: &[char], debut: usize) -> bool {
    let mut j = debut;
    for _ in 0..MOTS_MAX {
        let fin = tant_que(c, j, |x| !x.is_whitespace() && !signe_seul(x));
        if fin == j || annonce_toujours(c, j) {
            return false;
        }
        j = entre_deux(c, fin);
        if signe(c, j).is_some() {
            return true;
        }
    }
    false
}

/// Les [`MORCEAUX`] premiers morceaux qui commencent à `debut` (jusqu'au blanc suivant, sur la
/// ligne) ressemblent-ils à un numéro ? L'un a un chiffre et au moins [`MORCEAU_MIN`] signes
/// (lettres, chiffres, `-`) ; ou ils ont ensemble au moins [`CHIFFRES_MIN`] chiffres, de toute
/// écriture. Un annonceur qui annonce toujours arrête le compte : la suite est à lui.
fn ressemble_a_un_numero(c: &[char], debut: usize) -> bool {
    let (mut j, mut chiffres) = (debut, 0);
    for _ in 0..MORCEAUX {
        let (fin, dedans, numero) = morceau(c, j);
        if fin == j || annonce_toujours(c, j) {
            break;
        }
        if numero {
            return true;
        }
        chiffres += dedans;
        j = tant_que(c, fin, blanc_de_ligne);
    }
    chiffres >= CHIFFRES_MIN
}

/// Le morceau qui commence à `j`, jusqu'au blanc suivant : où il finit, combien il a de chiffres
/// (de toute écriture), et s'il ressemble à lui seul à un numéro : un chiffre et au moins
/// [`MORCEAU_MIN`] signes (lettres, chiffres, `-`).
fn morceau(c: &[char], j: usize) -> (usize, usize, bool) {
    let fin = tant_que(c, j, |x| !x.is_whitespace());
    let morceau = entre(c, j, fin);
    let chiffres = morceau.iter().filter(|x| x.is_numeric()).count();
    let signes = morceau.iter().filter(|x| lettre(**x) || **x == '-').count();
    (fin, chiffres, chiffres > 0 && signes >= MORCEAU_MIN)
}

/// Un annonceur qui annonce toujours (« série », « S/N ») est-il écrit à `j` ?
fn annonce_toujours(c: &[char], j: usize) -> bool {
    cle_valable(c, j).is_some_and(|(_, annonceur)| !annonceur.signe)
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

/// La fin du champ d'une valeur : la fin de la ligne ; `;` ou `|` ; ce qui la ferme si elle
/// s'est ouverte (`"…"`, `(…)`) ; ou le mot annonceur suivant. Un signe collé entre deux lettres
/// ou chiffres (`AB12;34`, `"AB12"34`) ne la finit pas : sans cela, la fin de la valeur resterait
/// lisible. Une valeur sur la ligne suivante va jusqu'au bout de cette ligne, quoi qu'elle
/// contienne. Les blancs juste avant la fin restent.
fn fin_du_champ(c: &[char], valeur: Valeur) -> usize {
    let mut fin = valeur.debut;
    while let Some(&x) = c.get(fin) {
        if fin_de_ligne(x) {
            break;
        }
        let colle = lettre(avant(c, fin)) && lettre(a(c, fin + 1));
        let coupe = (matches!(x, ';' | '|') || Some(x) == valeur.ferme) && !colle;
        let annonceur = || !lettre(avant(c, fin)) && valeur_annoncee(c, fin).is_some();
        if !valeur.ligne_suivante && (coupe || annonceur()) {
            break;
        }
        fin += 1;
    }
    while fin > valeur.debut && blanc_de_ligne(avant(c, fin)) {
        fin -= 1;
    }
    fin
}

/// Le mot annonceur d'[`ANNONCEURS`] écrit à `i`, et où il finit (derrière sa suite collée, pour
/// un annonceur qui annonce toujours : « serialNumber »). Rien ne le prolonge, sauf, s'il le
/// permet, un chiffre collé dont le morceau ressemble à un numéro (`n°12345678`, mais pas `n°2`).
fn apres_la_cle(c: &[char], i: usize) -> Option<(usize, Annonceur)> {
    let premiere = plier(a(c, i)).next();
    let colle = lettre(avant(c, i));
    ANNONCEURS.iter().find_map(|annonceur| {
        if (colle && annonceur.colle == Colle::Jamais) || premiere != annonceur.mot.chars().next() {
            return None;
        }
        let mut fin = mot_ecrit(c, i, annonceur.mot)?;
        if annonceur.colle == Colle::Toujours {
            fin = suite(c, fin).unwrap_or(fin);
        }
        let derriere = a(c, fin);
        let chiffre = annonceur.chiffre && derriere.is_numeric() && morceau(c, fin).2;
        (!lettre(derriere) || chiffre).then_some((fin, *annonceur))
    })
}

/// Où finit `mot` (plié) écrit à `i`, échappé ou mal lu compris, comme un nom ; un blanc du mot
/// vaut un ou plusieurs blancs, tirets, points ou soulignés, ou rien. Un mot de moins de
/// [`MAL_LU_MIN`] lettres se cherche tel quel.
fn mot_ecrit(c: &[char], i: usize, mot: &str) -> Option<usize> {
    let modele: Vec<char> = mot.chars().collect();
    if modele.len() < MAL_LU_MIN {
        return suit_mot(c, i, mot);
    }
    suit(c, i, &modele).or_else(|| {
        let sans_blanc: Vec<char> = mot.chars().filter(|x| *x != JOINTURE).collect();
        suit(c, i, &sans_blanc)
    })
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
