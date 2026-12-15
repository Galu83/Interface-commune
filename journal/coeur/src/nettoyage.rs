//! Le nettoyage : retirer d'un message tout ce qui mènerait à l'utilisateur ou à son matériel.
//!
//! Les règles passent toujours dans le même ordre, celui de `REGLES` : appareils Windows, chemins
//! et adresses (ensemble), numéros, noms ; puis seulement le message trop long est coupé. Ce qu'une
//! règle retire ne coupe jamais une autre donnée en deux. Dans le doute, on remplace.
//!
//! [`Nettoye`] ne se fabrique qu'ici, et [`crate::composer`] n'accepte que lui : écrire une ligne
//! qui n'est pas nettoyée ne se compile pas.

mod adresses;
mod appareils;
mod caches;
mod chemins;
pub(crate) mod marques;
mod noms;
mod numeros;
mod plantage;
mod reseau;

pub use caches::{Caches, DossierDuProfil, NOMS_MAX, NomRefuse, Sel};
pub use numeros::{ANNONCEURS, Annonceur, Colle};
pub use plantage::{plantage, sans_citations};

use crate::texte::{a, avant, couper, entre, lettre, remplacer, separe, tant_que, visibles};

/// Le message le plus long gardé, en caractères (coupé **après** le nettoyage) : la ligne la plus
/// longue, qu'il ne peut pas dépasser.
pub const MESSAGE_MAX: usize = crate::forme::LIGNE_MAX;

/// Le texte le plus long donné au nettoyage, en octets (64 Kio) : voir [`borner`].
pub const ENTREE_MAX: usize = 64 * 1024;

/// Les passages au plus : ce que retire une règle peut en découvrir une autre ; presque toujours,
/// le deuxième passage ne trouve plus rien.
const PASSAGES: usize = 4;

/// À combien de lettres au plus de la fin d'un chemin ou d'une adresse commence une donnée qu'ils
/// couperaient : voir [`sans_couper`].
const COUPEE_MAX: usize = 256;

/// Un message nettoyé. Seul ce module sait en fabriquer un : le compilateur empêche d'écrire au
/// journal une ligne qui n'est pas passée par lui.
///
/// ```compile_fail
/// let n = journal_commun_coeur::Nettoye("pas nettoyé".to_string()); // refusé : champ privé
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Nettoye(String);

impl Nettoye {
    /// Le texte nettoyé.
    pub fn texte(&self) -> &str {
        &self.0
    }

    /// Le bilan d'une erreur répétée (`fois` s'ajoute à un message déjà nettoyé).
    pub(crate) fn repete(&self, fois: u64) -> Nettoye {
        Nettoye(couper(&format!("répété {fois} fois : {}", self.0), MESSAGE_MAX))
    }

    /// La ligne qui dit combien de plantages ont été passés sous silence.
    pub(crate) fn plantages(combien: u64) -> Nettoye {
        Nettoye(if combien > 1 {
            format!("{combien} autres plantages, non notés")
        } else {
            "1 autre plantage, non noté".to_string()
        })
    }

    /// La ligne qui dit combien de lignes n'ont pas pu être écrites.
    pub(crate) fn perdues(lignes: u64) -> Nettoye {
        Nettoye(if lignes > 1 {
            format!("{lignes} lignes perdues")
        } else {
            "1 ligne perdue".to_string()
        })
    }
}

/// Un texte de 64 Kio au plus, coupé à un blanc : ce que l'appelant fait, sans attendre, avant de
/// déposer un message. Jamais au milieu d'un mot : la moitié d'un nom ou d'un numéro ne se
/// reconnaîtrait plus. Un mot seul plus long que cela n'est pas gardé.
pub fn borner(texte: &str) -> &str {
    if texte.len() <= ENTREE_MAX {
        return texte;
    }
    let fin = (0..=ENTREE_MAX)
        .rev()
        .find(|n| texte.is_char_boundary(*n))
        .unwrap_or(0);
    texte
        .get(..fin)
        .and_then(|debut| debut.rsplit_once(char::is_whitespace))
        .map_or("(texte trop long, non gardé)", |(garde, _)| garde)
}

/// La ligne qui remplace un message de plantage quand les noms à cacher manquent : le fichier du
/// code (sans son dossier) et la ligne, rien de ce que dit le message. Elle passe, comme toute
/// autre, par les règles (sans noms à cacher) : rien ne fabrique un [`Nettoye`] sans elles.
pub fn plantage_seul(fichier: &str, ligne: u32) -> Nettoye {
    nettoyer(
        &plantage::lieu(fichier, ligne),
        &Caches::default(),
        &Sel::new([0; 16]),
    )
}

/// Le message nettoyé : `caches` dit les dossiers et les noms de ce PC à remplacer, `sel` entre
/// dans les empreintes. Nettoyer un message déjà nettoyé ne change plus rien.
pub fn nettoyer(texte: &str, caches: &Caches, sel: &Sel) -> Nettoye {
    let mut propre = visibles(texte);
    for _ in 0..PASSAGES {
        let passe = un_passage(&propre, caches, sel);
        if passe == propre {
            break;
        }
        propre = passe;
    }
    Nettoye(couper(&propre, MESSAGE_MAX))
}

/// Une règle : à la lettre `i` du message, ce qu'elle reconnaît (jusqu'où) et par quoi elle le
/// remplace ; elle reçoit les noms à cacher et le sel, qu'elle s'en serve ou non.
type Regle = fn(&[char], usize, &Caches, &Sel) -> Option<(usize, String)>;

/// Les règles, dans l'ordre où elles passent (celui de l'organigramme, §2). Une donnée privée de
/// plus : sa règle prend sa place ici, et nulle part ailleurs ; oubliée ici, le compilateur dit
/// qu'elle ne sert à rien. Une marque neuve qu'elle pose va dans `marques::MARQUES`.
const REGLES: [Regle; 3] = [
    // Ensemble, pour que la première donnée commencée dans la ligne l'emporte : cherchées à part,
    // l'une couperait l'autre, et la moitié qui reste ne se reconnaîtrait plus.
    |c, i, caches, sel| {
        if let Some(appareil) = appareils::ici(c, i, sel) {
            return sans_couper(c, i, appareil, caches, sel);
        }
        let trouve = un_chemin(c, i, caches)
            .or_else(|| adresses::ici(c, i))
            .or_else(|| un_nom_entame(c, i, caches, sel))?;
        let (fin, neuf) = sans_couper(c, i, trouve, caches, sel)?;
        let bout = chemins::dernier_dossier(c, i, fin);
        sans_couper(c, i, (bout, neuf), caches, sel)
    },
    |c, i, _, sel| numeros::ici(c, i, sel),
    |c, i, caches, sel| noms::ici(c, i, caches, sel),
];

/// Toutes les règles, une fois, dans l'ordre de `REGLES`.
fn un_passage(texte: &str, caches: &Caches, sel: &Sel) -> String {
    REGLES.iter().fold(texte.to_string(), |t, regle| {
        remplacer(&t, |c, i| regle(c, i, caches, sel))
    })
}

/// Un chemin, réseau ou non.
fn un_chemin(c: &[char], i: usize, caches: &Caches) -> Option<(usize, String)> {
    reseau::ici(c, i)
        .or_else(|| chemins::dossier_connu(c, i, caches))
        .or_else(|| chemins::ici(c, i))
}

/// Un nom à cacher dont un chemin prendrait la fin (`Nom Prénom\a\b`), ou qu'il suivrait sans rien
/// entre eux (`Nom\\?\C:\a`, qui deviendrait `NomC:\…`) : il part avec lui.
fn un_nom_entame(c: &[char], i: usize, caches: &Caches, sel: &Sel) -> Option<(usize, String)> {
    let (nom, _) = noms::ici(c, i, caches, sel)?;
    (i + 1..=nom).find_map(|j| un_chemin(c, j, caches).filter(|(fin, _)| *fin > nom))
}

/// Ce qu'une règle a trouvé à `i` (un appareil, un chemin, une adresse), mené jusqu'au bout : jamais
/// au milieu d'une donnée qu'une autre règle aurait cachée en entier (`\\Nom Prénom`,
/// `\\00:11:…`). La moitié qui resterait ne se reconnaîtrait plus : elle part avec le reste.
fn sans_couper(
    c: &[char],
    i: usize,
    (mut fin, neuf): (usize, String),
    caches: &Caches,
    sel: &Sel,
) -> Option<(usize, String)> {
    // Le mot qui annonce un numéro part avec la phrase derrière un chemin (`D:\x, série : …`) : le
    // numéro aussi. Un dossier d'un chemin complet (`D:\Série : …`), seulement devant ce qui
    // ressemble à un numéro : sans cela, l'erreur qui suit ne se lirait plus.
    let mot = tant_que(c, i, separe);
    let seul = mot > i && !entre(c, mot, fin).iter().any(|x| separe(*x));
    let tout_annonce = seul || neuf.ends_with(marques::CHEMIN);
    let annonce = |j, fin| {
        let blanc = avant(c, j).is_whitespace() || ",;(".contains(avant(c, j));
        // Le serveur lui-même (`\\S/N AB12`, qui a son propre `/`).
        let serveur = j == mot && mot > i;
        tout_annonce || blanc || serveur || numeros::annonce_un_numero(c, j, fin)
    };
    // Ce qui commence juste derrière une marque finie par une lettre (`#numéro-…`) y serait collé,
    // et ne se reconnaîtrait plus : il part aussi.
    let collee = neuf.ends_with(lettre);
    let mut j = i + 1;
    while j < fin || (collee && j == fin && lettre(a(c, j))) {
        // Plus loin de la fin, tout relire à chaque lettre traînerait.
        j = j.max(fin.saturating_sub(COUPEE_MAX));
        if let Some(n) = marques::longueur(c, j) {
            j += n;
            continue;
        }
        let bouts = [
            un_chemin(c, j, caches),
            adresses::ici(c, j),
            noms::ici(c, j, caches, sel),
            numeros::ici(c, j, sel).filter(|_| annonce(j, fin)),
        ];
        fin = bouts.into_iter().flatten().fold(fin, |f, (bout, _)| f.max(bout));
        j += 1;
    }
    Some((fin, neuf))
}
