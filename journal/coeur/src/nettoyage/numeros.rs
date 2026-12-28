//! Les numéros : de série, de compte Windows (SID), et les longues suites hexadécimales. Chacun
//! devient son empreinte.
//!
//! Un numéro annoncé (« série », « S/N », « clé : »…) est caché avec **tout le champ** qui suit
//! le mot annonceur, quoi qu'il contienne : on ne cherche plus où finit le numéro, on cache trop
//! plutôt que pas assez (où finit le champ : `fin_du_champ`). Les mots annonceurs et leur forme sont tous dans [`ANNONCEURS`], que les
//! essais lisent pour en tirer leurs formes ; ceux qui n'annoncent que dans le nom d'une option
//! (`--token`), dans [`SECRETS`]. Les numéros que rien n'annonce (un compte, une
//! longue suite hexadécimale) se reconnaissent à leur forme.

mod derriere;

use self::derriere::{derriere, ferme_par_une_paire, valeur_d_une_case};
use super::entourage::fin_de_ligne;
use super::{Sel, chemins::vide, groupes, groupes::ENVELOPPES, marques};
use crate::texte::{
    JOINTURE, Morceau, RELUES, a, avant, blanc_de_ligne, entre, lettre, plier, suit, suit_mot, tant_que,
};

/// Une suite hexadécimale compte comme un numéro à partir de cette longueur.
const HEXA_MIN: usize = 12;

/// Comment un mot annonceur peut être collé derrière un autre mot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Colle {
    /// Jamais : une lettre juste devant, ce n'est pas lui (« aSN », « clés »).
    Jamais,
    /// Seulement quand un signe le suit (`ProductKey=…`, `phoneNumber: …`), ou dans le nom d'une
    /// option (`--apikey …`).
    AvecUnSigne,
    /// Toujours (« deviceSerial », « numéro de série »).
    Toujours,
}

/// Un mot annonceur, et sa forme.
#[derive(Debug, Clone, Copy)]
pub struct Annonceur {
    /// Le mot, plié (minuscules, sans accent). Un blanc y vaut un ou plusieurs blancs, tirets,
    /// points, soulignés ou `+` (`texte::jointure`), ou rien du tout : « Service Tag »,
    /// « serviceTag », « S.N. », « SN. ».
    pub mot: &'static str,
    /// Peut-il être collé derrière un autre mot ?
    pub colle: Colle,
    /// N'annonce-t-il une valeur que suivi d'un signe (`clé : …`), de `MOTS_MAX` mots au plus
    /// puis d'un signe (`clé de produit : …`), ou d'un blanc et de morceaux qui ressemblent à un
    /// numéro (`clé USB 4C4C-4544`, voir `ressemble_a_un_numero`) ? Ces morceaux peuvent aussi être
    /// derrière le `}` ou les `*` qui le ferment (`numéro* 4C53…`), ou dans la case suivante
    /// (`clé|4C53…`) : voir `entourage.rs`. Sans cela, c'est un mot
    /// ordinaire (« la clé USB », « le numéro 3 sur 12 »). Sinon, il annonce tout ce qui le suit,
    /// pourvu que le signe derrière lui soit permis (`DERRIERE_LA_CLE` : `SN, ABC` se lit), et s'il
    /// est suivi d'une de ses `SUITES` (« serialNumber », « série n° »), ce qui suit celle-ci. Un
    /// chiffre collé derrière un annonceur se pèse, sauf derrière un mot qui finit par un point (tout
    /// part) ou qui est lui-même collé à un autre (il lui faut un signe) ; une lettre collée derrière
    /// un annonceur écrit avec un signe se pèse aussi (voir `cle_valable`).
    pub signe: bool,
}

const fn annonceur(mot: &'static str, colle: Colle, signe: bool) -> Annonceur {
    Annonceur { mot, colle, signe }
}

/// Tous les mots qui annoncent un numéro, avec leur forme : un annonceur de plus s'ajoute ici, et
/// nulle part ailleurs. Écrits échappés ou mal lus (`SÃ©rie`, `s%C3%A9rie`, `num?ro`), ils se
/// reconnaissent comme les noms (`texte::suit`), sauf un mot de moins de `MAL_LU_MIN` lettres. Le premier qui convient l'emporte :
/// « seriennummer » avant « serie », « s n. » avant « sn ». Les essais en tirent leurs formes
/// (seul, collé, suivi de mots, d'un signe, d'un point, d'un tiret, d'un chiffre collé) : un
/// annonceur ajouté ici y est tiré sans rien de plus.
pub const ANNONCEURS: [Annonceur; 16] = [
    annonceur("seriennummer", Colle::Toujours, false),
    annonceur("serie", Colle::Toujours, false),
    annonceur("serial", Colle::Toujours, false),
    annonceur("s/n", Colle::Jamais, false),
    annonceur("s n.", Colle::Jamais, false),
    annonceur("sn", Colle::Jamais, false),
    annonceur("ser no.", Colle::Jamais, false),
    annonceur("cle", Colle::Jamais, true),
    annonceur("numero", Colle::Jamais, true),
    annonceur("n°", Colle::Jamais, true),
    annonceur("nº", Colle::Jamais, true),
    annonceur("key", Colle::AvecUnSigne, true),
    annonceur("number", Colle::AvecUnSigne, true),
    annonceur("service tag", Colle::AvecUnSigne, true),
    annonceur("asset tag", Colle::AvecUnSigne, true),
    annonceur("product id", Colle::AvecUnSigne, true),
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

/// Les mots qui annoncent un secret dans le nom d'une option, et là seulement : ailleurs (« token :
/// expiré », « password incorrect »), ils cacheraient l'erreur.
const SECRETS: [&str; 6] = ["token", "password", "passwd", "passphrase", "pwd", "secret"];

/// Ce qui peut précéder le nom d'une option, en plus d'un blanc et du début du texte.
const DEVANT_UNE_OPTION: &str = "\"'`([{,;=|*";

/// Ce qui peut suivre un mot annonceur, juste derrière lui, en plus d'un blanc ou d'une fin de
/// ligne : un signe qui annonce, un point, un tiret ou un souligné, `>`, `\`, un guillemet, une
/// parenthèse, un crochet, une accolade ou un chevron qui ouvre (qui valent un blanc, voir
/// [`SEPARE_LA_VALEUR`]), un guillemet ou une parenthèse qui ferme le mot. Derrière une virgule, il
/// n'annonce rien (`SN, n° 4`), sauf entre guillemets ([`virgule_d_une_liste`]) ou s'il finit par un
/// point ; derrière un chiffre collé, seulement si le morceau ressemble à un numéro ([`cle_valable`]).
/// `|`, `}` et `*` n'y sont pas : ils n'annoncent que si une valeur les suit, et passent par
/// `entourage.rs` ([`valeur_d_une_case`], [`ferme_par_une_paire`]).
const DERRIERE_LA_CLE: &str = "_-.:=#>→\\\"'([{<«“‘‹„‚`”»’›)]";

/// Ce qui, juste derrière un mot annonceur, vaut un blanc : un point, un tiret, un souligné, ou
/// ce qui ouvre une valeur, `>` (une balise : `<numero>12345678</numero>`) ou `\` (un guillemet
/// échappé : `numéro\"12345678\"`). Derrière lui, la valeur se pèse comme derrière un blanc
/// (`numéro-12345678`, `N°. 12345678`, `n°(12345678)`, `n°{12345678}` ; « clé-de-voûte »
/// reste), et un annonceur qui annonce toujours cache tout, comme derrière un blanc
/// (`S/N. ABCDEFGH`, et « la série. Ensuite » : le prix).
const SEPARE_LA_VALEUR: &str = ".-_\"'`([{<«“‘‹„‚>\\";

/// Ce qui peut fermer un mot annonceur entre guillemets droits, avant son signe : `"key":"…"`,
/// `\"key\":…`. Un guillemet droit ouvre aussi bien qu'il ferme : derrière un mot qu'aucun guillemet
/// n'ouvre, et sans signe derrière lui, il ouvre la valeur (`serial "XYZ12"`).
const GUILLEMETS: &str = "\\\"'`";

/// Ce qui ne fait que fermer un mot annonceur entre guillemets ou entre parenthèses
/// (`«série» : …`, `“serial”: …`, `‘serial’: …`, `‹série› : …`, `(série) …`,
/// `[SerialNumber] …`) : l'annonce continue derrière, comme si le mot finissait là.
const FERMANTS: &str = "”»’›)]";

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

/// Le numéro écrit ou annoncé à `i` : le morceau ne contient que sa valeur, pas le mot qui
/// l'annonce. `ecarte` dit si le mot écrit là n'annonce rien (`super::morceau_d_un_nom`) ; il se
/// demande avant de lire la valeur jusqu'au bout : la lire pour chaque mot écarté prendrait un temps
/// qui croît comme le carré de la ligne (`xserial.com xserial.com …`).
pub(super) fn ici(c: &[char], i: usize, sel: &Sel, ecarte: impl Fn(Valeur) -> bool) -> Option<Morceau> {
    let annoncee = match valeur_annoncee(c, i) {
        Some(valeur) if ecarte(valeur) => return None,
        Some(valeur) => champ(c, valeur),
        None => None,
    };
    let (debut, fin) = annoncee.or_else(|| Some((i, compte(c, i).or_else(|| hexadecimal(c, i))?)))?;
    let neuf = marques::numero(&sel.empreinte(entre(c, debut, fin).iter().copied()));
    Some(Morceau { debut, fin, neuf })
}

/// La `valeur` annoncée ressemble-t-elle, au-delà de `apres`, à un numéro : tout de suite, ou
/// derrière son premier signe (`clé de produit : …`) ? Sans signe ni fin dans les [`RELUES`] lettres
/// qui suivent, elle passe pour un numéro : chercher plus loin relirait la ligne à chaque annonceur.
pub(super) fn annonce_un_numero(c: &[char], valeur: Valeur, apres: usize) -> bool {
    let numero = |j| ressemble_a_un_numero(c, tant_que(c, j, |x| !lettre(x)));
    let debut = valeur.debut.max(apres);
    let borne = debut + RELUES;
    let signe = (debut..borne.min(c.len())).find(|j| signe_seul(a(c, *j)));
    let dans_le_champ = |j| bout_du_champ(c, valeur, j) >= j;
    numero(debut)
        || match signe {
            Some(j) => dans_le_champ(j + 1) && numero(j),
            None => borne < c.len() && dans_le_champ(borne),
        }
}

/// Une longue suite de chiffres hexadécimaux commence-t-elle à `i`, même collée à un mot ?
pub(super) fn longue_suite(c: &[char], i: usize) -> bool {
    tant_que(c, i, |x| x.is_ascii_hexdigit()) - i >= HEXA_MIN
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

/// Où commence et finit la valeur annoncée : tout ce qui suit le mot annonceur, jusqu'à la
/// fin du champ, quoi qu'elle contienne (lettres, chiffres, blancs, signes). Le prix : une phrase
/// ordinaire après un mot annonceur est cachée aussi (« une série de 3 essais » perd « de 3
/// essais »).
fn champ(c: &[char], valeur: Valeur) -> Option<(usize, usize)> {
    let debut = valeur.debut;
    let fin = fin_du_champ(c, valeur);
    // Rien, ou une marque déjà posée et rien d'autre : rien à cacher.
    (fin > debut && marques::longueur(c, debut) != Some(fin - debut)).then_some((debut, fin))
}

/// La valeur qu'annonce un mot.
#[derive(Clone, Copy)]
pub(super) struct Valeur {
    /// Où elle commence.
    debut: usize,
    /// Ce qui la fermera, si elle s'ouvre par un guillemet ou une parenthèse.
    ferme: Option<char>,
    /// Derrière la virgule d'une liste, `ferme` referme tout un groupe ([`groupes`]).
    groupe: bool,
    /// L'annonceur était seul au bout de sa ligne : la valeur est toute la ligne qui suit.
    ligne_suivante: bool,
    /// Le mot est dans le nom d'une option : aucun mot annonceur de la ligne ne coupe la valeur, sauf
    /// celui qui annonce la ligne d'après.
    d_une_option: bool,
}

/// La valeur qu'annonce le mot écrit à `i`, s'il en annonce une.
fn valeur_annoncee(c: &[char], i: usize) -> Option<Valeur> {
    let option = option(c, i);
    let a_l_option = option.and_then(|cle| valeur_d_une_option(c, cle));
    // Un groupe derrière une option part en entier, même derrière un mot ordinaire (`"--api-key", (…)`) ;
    // ce qui le suit se lit alors, même si le mot sans tiret le cachait. Sinon, le mot se lit d'abord comme
    // sans tiret : à ce passage, une option ne cache pas moins que lui. Au suivant, la marque d'un autre mot
    // peut faire annoncer ce mot, ou celui que l'option a déjà pris pour valeur (`--cle number`) : les deux
    // exceptions sont dans `docs/DECISIONS.md`, n° 31.
    let valeur = a_l_option
        .filter(|valeur| valeur.groupe)
        .or_else(|| valeur_d_un_annonceur(c, i))
        .or(a_l_option)?;
    Some(Valeur {
        d_une_option: option.is_some(),
        ..valeur
    })
}

/// La valeur qu'annonce le mot d'[`ANNONCEURS`] écrit à `i`, s'il en annonce une.
fn valeur_d_un_annonceur(c: &[char], i: usize) -> Option<Valeur> {
    if marques::mot_d_une_marque(c, i) {
        return None;
    }
    let (cle, annonceur) = cle_valable(c, i)?;
    let mut debut = entre_deux(c, cle);
    if !annonceur.signe
        && let Some(fin) = suite(c, debut)
    {
        // « série n° 12 », « serial number : 12 ».
        debut = entre_deux(c, fin);
    }
    // Ce qui ferme le mot (`«série» : …`, `(numéro) 4C4C-4544`) : le mot finit derrière lui, et
    // ce qui le suit doit pouvoir suivre un mot annonceur (`«série», vue` n'annonce rien), ou
    // être collé, chiffre ou lettre, et ressembler à un numéro (`[SN]7XYZ1234`, et aussi
    // `[SN]ABC123`, quand `SNABC123` reste : la lettre y prolonge « SN »).
    let mut mot_fini = cle;
    let seul = tant_que(c, debut, |x| FERMANTS.contains(x));
    // Une paire de signes (`**Série**: …`, `{serial} …`) ferme aussi le mot, si ce qui la suit annonce.
    let fermant = ferme_par_une_paire(c, debut, annonceur.signe)
        .filter(|j| annonce_derriere(c, *j, annonceur.signe))
        .unwrap_or(seul);
    let paire = fermant > seul;
    if fermant > debut {
        if !annonce_derriere(c, fermant, annonceur.signe) {
            return None;
        }
        (debut, mot_fini) = (entre_deux(c, fermant), fermant);
    }
    let derriere = derriere(c, debut);
    let signe = derriere.signe;
    if annonceur.colle == Colle::AvecUnSigne && lettre(avant(c, i)) && signe.is_none() {
        return None;
    }
    // Seul un mot ordinaire sans signe pèse sa valeur ; un annonceur qui annonce toujours cache
    // tout, derrière un blanc comme derrière un point (`S/N. ABCDEFGH`). Ce qui est collé au mot est
    // pesé avant, par `cle_valable`.
    let pese = signe.is_none() && annonceur.signe;
    if let Some(valeur) = derriere.case(c, debut, pese) {
        return Some(valeur);
    }
    let apres = derriere.apres(c, debut);
    if fin_de_ligne(a(c, apres)) {
        return ligne_suivante(c, apres, pese);
    }
    if pese {
        // Ce qui est collé au mot (`n°12345678`, `[N°]12345678`) : déjà pesé. Un point, un
        // tiret, un souligné ou ce qui ouvre une valeur valent un blanc (`numéro-12345678`,
        // `n°(12345678)`).
        let separe = blanc_de_ligne(a(c, mot_fini)) || SEPARE_LA_VALEUR.contains(a(c, mot_fini));
        let annonce = !derriere_le_mot(a(c, mot_fini))
            || (separe && (signe_apres_des_mots(c, debut) || ressemble_a_un_numero(c, debut)));
        // Sans signe, la valeur commence au premier morceau, guillemets et parenthèses compris :
        // `numéro (555) 000-0000` part en entier.
        return annonce.then_some(Valeur {
            debut,
            ferme: None,
            groupe: false,
            ligne_suivante: false,
            d_une_option: false,
        });
    }
    let (debut, ferme, groupe) = derriere.valeur(c, debut, paire);
    Some(Valeur {
        debut,
        ferme,
        groupe,
        ligne_suivante: false,
        d_une_option: false,
    })
}

/// Le mot écrit à `i` annonce-t-il un secret, dans le nom d'une option (`--api-key`, `-token`), et où
/// finit-il ? Un annonceur, même collé (`--apikey`), ou un de [`SECRETS`]. Le nom commence par `-`,
/// derrière un blanc ou ce qui ouvre une valeur : ce n'est pas la fin d'un nom de dossier
/// (`D:\x-key`).
pub(super) fn option(c: &[char], i: usize) -> Option<usize> {
    let secret = || {
        let fin = SECRETS.iter().find_map(|mot| suit_mot(c, i, mot))?;
        (!lettre(a(c, fin)) || a(c, fin).is_numeric()).then_some(fin)
    };
    let cle = apres_la_cle(c, i).map(|(fin, _)| fin).next().or_else(secret)?;
    let nom = (i.saturating_sub(RELUES)..i)
        .rev()
        .take_while(|j| lettre(a(c, *j)) || "-_.".contains(a(c, *j)))
        .last()?;
    let devant = avant(c, nom);
    (a(c, nom) == '-' && (vide(devant) || DEVANT_UNE_OPTION.contains(devant))).then_some(cle)
}

/// Où commence la valeur derrière la virgule d'une liste (`"serial", "…"`, comme Rust écrit des
/// arguments), si un guillemet ferme le mot entre `debut` et `ferme` : la virgule y vaut un signe pour un
/// mot qui annonce toujours ou une option ; un mot ordinaire y pèse sa valeur. Sans guillemet, elle
/// sépare une énumération (`SN, n° 4`).
fn virgule_d_une_liste(c: &[char], debut: usize, ferme: usize) -> Option<usize> {
    let derriere = entre_deux(c, ferme);
    (ferme > debut && a(c, derriere) == ',').then_some(derriere + 1)
}

/// Où commence la valeur écrite à `debut`, ou derrière la `virgule` d'une liste, ce qui la ferme, et si
/// c'est tout un groupe (`('4C53', '0001')`) : seule la virgule en annonce un ([`groupes`]). Une
/// parenthèse passée derrière elle, sans en ouvrir un (`"serial", : (usb) …`), ne ferme rien.
fn valeur_ou_groupe(c: &[char], debut: usize, virgule: Option<usize>) -> (usize, Option<char>, bool) {
    if let Some((debut, ferme)) = virgule.and_then(|v| groupes::ouvert(c, v)) {
        return (debut, Some(ferme), true);
    }
    let (debut, ferme) = valeur(c, virgule.unwrap_or(debut));
    let ferme = ferme.filter(|x| virgule.is_none() || !matches!(x, ')' | ']'));
    (debut, ferme, false)
}

/// La valeur d'une option dont le nom finit d'annoncer à `cle` : tout ce qui suit, avec ou sans
/// chiffre, derrière un signe, un blanc ou la virgule d'une liste ([`virgule_d_une_liste`]).
fn valeur_d_une_option(c: &[char], cle: usize) -> Option<Valeur> {
    // Ce qui ferme, collé au nom (`(--api-key) …`, `{--token} …`) : le nom finit derrière lui.
    let seul = tant_que(c, cle, |x| FERMANTS.contains(x));
    let fermant = ferme_par_une_paire(c, cle, false).unwrap_or(seul);
    let paire = fermant > seul;
    let debut = entre_deux(c, fermant);
    let derriere = derriere(c, debut);
    if let Some(valeur) = derriere.case(c, debut, false) {
        return Some(valeur);
    }
    if !derriere_le_mot(a(c, cle)) && !lettre(a(c, cle)) && !paire {
        return None;
    }
    let apres = derriere.apres(c, debut);
    if fin_de_ligne(a(c, apres)) {
        let sans_signe = derriere.signe.or(derriere.virgule).is_none();
        return ligne_suivante(c, apres, sans_signe);
    }
    // Pas derrière le signe : `#` en est un, et il commence aussi une marque déjà posée.
    let (debut, ferme, groupe) = derriere.valeur(c, debut, paire);
    // Rien avant `;`, `|` ou ce qui ferme (`-key()…`) : le mot se lit comme sans tiret.
    let vide = (!groupe && matches!(a(c, debut), ';' | '|')) || Some(a(c, debut)) == ferme;
    (!vide).then_some(Valeur {
        debut,
        ferme,
        groupe,
        ligne_suivante: false,
        d_une_option: false,
    })
}

/// Un annonceur seul au bout de sa ligne (derrière lui, rien que des blancs et des `_ - ° .`, puis au
/// plus un signe permis, et des blancs : « série. » en fin de ligne aussi) annonce la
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
        groupe: false,
        ligne_suivante: true,
        d_une_option: false,
    })
}

/// Le mot annonceur écrit à `i`, s'il est suivi de ce qui le fait annoncer (un blanc, une fin de
/// ligne, un signe, ce qui ouvre une valeur ou ferme le mot, ou ce qui est collé et se pèse), et
/// où il finit. Un chiffre collé, derrière n'importe quel annonceur, se pèse comme derrière un mot
/// ordinaire et un blanc : les morceaux qui commencent à lui doivent ressembler à un numéro
/// ([`ressemble_a_un_numero`]). Une lettre collée aussi, derrière un annonceur écrit avec un
/// signe ([`apres_la_cle`]). `n°12345678`, `n°06 12 34 56 78`, `Serial7XYZ1234`, `N°ABC123`
/// annoncent ; `n°2`, `page n°3 sur 12`, `serial0`, `key1`, `N°ABC` restent lisibles. Un mot
/// qui finit par un point (« S.N. », « Ser. No. ») annonce quoi qui le suive (sauf `;`, qui finit le
/// champ) : son point vaut un point juste derrière l'annonceur ([`finit_par_un_point`]). Un mot suivi
/// de `|`, de `}` ou de `*` annonce si une valeur vient derrière eux (`entourage.rs`). Quand plusieurs
/// mots de la table sont écrits à `i`, le premier qui annonce l'emporte.
fn cle_valable(c: &[char], i: usize) -> Option<(usize, Annonceur)> {
    apres_la_cle(c, i).find(|(cle, annonceur)| {
        finit_par_un_point(annonceur)
            || annonce_derriere(c, *cle, annonceur.signe)
            || ferme_par_une_paire(c, *cle, annonceur.signe)
                .is_some_and(|j| annonce_derriere(c, j, annonceur.signe))
    })
}

/// Le mot de l'annonceur finit-il par un point (« S.N. », « Ser. No. », donc aussi « SN. ») ? Ce
/// point vaut un point juste derrière un annonceur qui annonce toujours : ce qui le suit, collé
/// ou non, est caché (`S.N.ABCDEFGH`, `S.N.123`, comme `S.N. ABCDEFGH`), sauf derrière `;`, qui finit le
/// champ. Derrière `|`, c'est la case suivante qui se cache (`S.N.|ABCDEFGH`, `entourage.rs`),
/// sauf si un `>` ou un `/` les sépare (`S.N.>|ABCDEFGH`).
fn finit_par_un_point(annonceur: &Annonceur) -> bool {
    annonceur.mot.ends_with('.')
}

/// Ce qui est écrit à `j`, juste derrière un mot annonceur (ou le guillemet qui le ferme), le
/// fait-il annoncer ? Ce qui peut suivre le mot ([`derriere_le_mot`]), ou une lettre ou un
/// chiffre collés dont les morceaux ressemblent à un numéro, ou la valeur dans la case qui suit
/// ([`valeur_d_une_case`]), qui se `pese` derrière un mot ordinaire.
fn annonce_derriere(c: &[char], j: usize, pese: bool) -> bool {
    derriere_le_mot(a(c, j))
        || (lettre(a(c, j)) && ressemble_a_un_numero(c, j))
        || valeur_d_une_case(c, j, pese).is_some()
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

/// Où finit, à `j`, une des [`SUITES`], si aucune lettre ne la prolonge ; un chiffre collé, si
/// (`SerialNumber7XYZ1234`), comme derrière l'annonceur.
fn suite(c: &[char], j: usize) -> Option<usize> {
    SUITES
        .iter()
        .filter_map(|s| suit_mot(c, j, s))
        .find(|fin| !lettre(a(c, *fin)) || a(c, *fin).is_numeric())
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
/// la valeur est à lui. Un mot sans fin ([`fin_du_mot`]) vaut un signe.
fn signe_apres_des_mots(c: &[char], debut: usize) -> bool {
    let mut j = debut;
    for _ in 0..MOTS_MAX {
        let Some(fin) = fin_du_mot(c, j, |x| !x.is_whitespace() && !signe_seul(x)) else {
            return !annonce_toujours(c, j);
        };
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
/// écriture. Un annonceur qui annonce toujours arrête le compte : la suite est à lui. Un morceau sans
/// fin ([`fin_du_mot`]) passe pour un numéro.
fn ressemble_a_un_numero(c: &[char], debut: usize) -> bool {
    let (mut j, mut chiffres) = (debut, 0);
    for _ in 0..MORCEAUX {
        if annonce_toujours(c, j) {
            break;
        }
        let Some(fin) = fin_du_mot(c, j, |x| !x.is_whitespace()) else {
            return true;
        };
        if fin == j {
            break;
        }
        let (dedans, numero) = morceau(c, j, fin);
        if numero {
            return true;
        }
        chiffres += dedans;
        j = tant_que(c, fin, blanc_de_ligne);
    }
    chiffres >= CHIFFRES_MIN
}

/// Où finit le mot qui commence à `j`, fait de ce que `dedans` accepte ; `None` s'il a plus de
/// [`RELUES`] signes : le lire en entier à chaque annonceur (`n°n°n°…`) prendrait un temps qui croît
/// comme le carré de la ligne.
fn fin_du_mot(c: &[char], j: usize, dedans: impl Fn(char) -> bool) -> Option<usize> {
    let lus = entre(c, j, c.len().min(j + RELUES + 1));
    let fin = lus.iter().position(|x| !dedans(*x));
    fin.or((lus.len() <= RELUES).then_some(lus.len())).map(|n| j + n)
}

/// Le morceau écrit de `j` à `fin` : combien il a de chiffres
/// (de toute écriture), et s'il ressemble à lui seul à un numéro : un chiffre et au moins
/// [`MORCEAU_MIN`] signes (lettres, chiffres, `-`). Un morceau qui contient une de nos marques à
/// empreinte y ressemble toujours : sinon, une empreinte sans aucun chiffre (une sur 350 environ)
/// changerait ce qui est caché autour d'elle, d'après le seul sel.
fn morceau(c: &[char], j: usize, fin: usize) -> (usize, bool) {
    let morceau = entre(c, j, fin);
    let chiffres = morceau.iter().filter(|x| x.is_numeric()).count();
    let signes = morceau.iter().filter(|x| lettre(**x) || **x == '-').count();
    let empreinte = (j..fin).any(|k| marques::a_empreinte(c, k));
    (chiffres, empreinte || (chiffres > 0 && signes >= MORCEAU_MIN))
}

/// Un annonceur qui annonce toujours (« série », « S/N ») est-il écrit à `j` ? Suivi d'un
/// chiffre collé (`SN7XYZ1234`), il n'arrête pas le compte : son morceau se compte comme les
/// autres. Le peser ici reviendrait à peser chaque morceau suivant, de proche en proche. Un mot
/// qui finit par un point (`S.N.7XYZ`) l'arrête, comme suivi d'un blanc.
fn annonce_toujours(c: &[char], j: usize) -> bool {
    apres_la_cle(c, j).any(|(cle, annonceur)| {
        !annonceur.signe && (finit_par_un_point(&annonceur) || derriere_le_mot(a(c, cle)))
    })
}

/// Où commence vraiment la valeur : derrière ses blancs, ses signes, ses guillemets, même vides (`«»`),
/// et ses enveloppes ; et ce qui la fermera, si le dernier signe passé l'ouvre.
fn valeur(c: &[char], i: usize) -> (usize, Option<char>) {
    let mut debut = i;
    let mut ferme = None;
    loop {
        loop {
            let x = a(c, debut);
            let vide = Some(x) == ferme && "»”".contains(x);
            if !vide && !blanc_de_ligne(x) && !DEVANT_LA_VALEUR.contains(x) {
                break;
            }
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

/// La fin du champ d'une valeur : la fin de la ligne ; `;` ou `|` ; ce qui la ferme si elle s'est
/// ouverte (`"…"`, `(…)`, ou un groupe entier : [`groupes::bout`]) ; ou le mot annonceur suivant,
/// derrière un blanc, sauf dans la balise qui ferme (`<serial>7XYZ1234</serial>` part en entier). Un mot annonceur collé à la valeur par un signe
/// (`clé "serial", "…"`) ne la finit pas, sauf s'il annonce la ligne d'après : la marque se collerait à
/// lui, et sa valeur se lirait. Un
/// signe collé entre deux lettres ou chiffres (`AB12;34`, `"AB12"34`) ne la finit pas : sans cela, la
/// fin de la valeur resterait lisible. Une valeur sur la ligne suivante va jusqu'au bout de cette ligne, quoi qu'elle contienne. Celle d'une
/// option passe les mots annonceurs : `morceau_d_un_nom` peut les écarter (`D:\x --password: D:\Clé : …`),
/// et leur valeur se lirait. Seul l'arrête celui qui annonce la ligne d'après. Une marque déjà posée
/// (`#numéro-1a2b3c`) se passe en entier : le mot qu'elle contient n'annonce rien. Les blancs juste
/// avant la fin restent.
fn fin_du_champ(c: &[char], valeur: Valeur) -> usize {
    let bout = bout_du_champ(c, valeur, c.len());
    let mut fin = bout;
    while fin > valeur.debut && blanc_de_ligne(avant(c, fin)) {
        fin -= 1;
    }
    // Le signe collé au mot qui annonce la ligne d'après (`AB12"serial`) reste : la marque, qui finit par
    // une lettre ou un chiffre, se collerait à lui, et il n'annoncerait plus rien au second nettoyage.
    let colle_au_suivant = fin == bout && fin > valeur.debut && !lettre(avant(c, fin));
    if colle_au_suivant && lettre(a(c, fin)) {
        fin -= 1;
    }
    fin
}

/// Le bout du champ, blancs de la fin compris ; la lecture s'arrête à `max`.
fn bout_du_champ(c: &[char], valeur: Valeur, max: usize) -> usize {
    if let (true, Some(ferme)) = (valeur.groupe, valeur.ferme) {
        // Le mot qui annonce la ligne d'après garde sa valeur : il arrête le groupe.
        let arrete = |j| {
            let autre = || valeur_annoncee(c, j).is_some_and(|autre| autre.ligne_suivante);
            !lettre(avant(c, j)) && autre()
        };
        return groupes::bout(c, (valeur.debut, ferme), max, arrete, ressemble_a_un_numero);
    }
    let (mut fin, mut ferme) = (valeur.debut, valeur.ferme);
    while fin < max
        && let Some(&x) = c.get(fin)
    {
        if fin_de_ligne(x) {
            break;
        }
        if let Some(n) = marques::longueur(c, fin) {
            fin += n;
            continue;
        }
        let colle = lettre(avant(c, fin)) && lettre(a(c, fin + 1));
        let coupe = (matches!(x, ';' | '|') || Some(x) == ferme) && !colle;
        if coupe && !valeur.ligne_suivante {
            break;
        }
        let balise = entre(c, fin.saturating_sub(2), fin) == ['<', '/'];
        if !valeur.ligne_suivante && !balise && !lettre(avant(c, fin)) {
            let lire = if valeur.d_une_option {
                valeur_annoncee
            } else {
                valeur_d_un_annonceur
            };
            let colle_au_champ = fin > valeur.debut && !blanc_de_ligne(avant(c, fin));
            match lire(c, fin) {
                // Le guillemet qui suit ce mot peut ouvrir sa valeur : il ne ferme plus celle-ci.
                Some(autre) if (valeur.d_une_option || colle_au_champ) && !autre.ligne_suivante => {
                    ferme = None
                }
                Some(_) => break,
                None => {}
            }
        }
        fin += 1;
    }
    fin
}

/// Les mots annonceurs d'[`ANNONCEURS`] écrits à `i`, dans l'ordre de la table, et où chacun
/// finit (derrière sa suite collée, pour un annonceur qui annonce toujours : « serialNumber »).
/// Une lettre collée prolonge un mot qui n'est fait que de lettres (« SNMP », « serialize ») :
/// ce n'est plus lui. Un chiffre collé ne prolonge aucun mot, et une lettre collée ne prolonge
/// pas un annonceur écrit avec un signe (« S/N », « N° », « Nº », « S.N. », « Ser. No. ») :
/// c'est [`cle_valable`] qui les pèse.
fn apres_la_cle(c: &[char], i: usize) -> impl Iterator<Item = (usize, Annonceur)> + '_ {
    let premiere = plier(a(c, i)).next();
    let colle = lettre(avant(c, i));
    ANNONCEURS.iter().filter_map(move |annonceur| {
        if (colle && annonceur.colle == Colle::Jamais) || premiere != annonceur.mot.chars().next() {
            return None;
        }
        let mut fin = mot_ecrit(c, i, annonceur.mot)?;
        if annonceur.colle == Colle::Toujours {
            fin = suite(c, fin).unwrap_or(fin);
        }
        let derriere = a(c, fin);
        (!lettre(derriere) || derriere.is_numeric() || ecrit_avec_un_signe(annonceur))
            .then_some((fin, *annonceur))
    })
}

/// Le mot de l'annonceur a-t-il un signe (`/`, `°`, `º`, `.`) ? Aucune lettre ne le prolonge
/// alors en un autre mot.
fn ecrit_avec_un_signe(annonceur: &Annonceur) -> bool {
    annonceur
        .mot
        .chars()
        .any(|x| !x.is_ascii_alphabetic() && x != JOINTURE)
}

/// Où finit `mot` (plié) écrit à `i`, échappé ou mal lu compris, comme un nom ; un blanc du mot
/// vaut un ou plusieurs blancs, tirets, points, soulignés ou `+` (`texte::jointure`), ou rien. Un mot
/// de moins de [`MAL_LU_MIN`] lettres se cherche tel quel.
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
