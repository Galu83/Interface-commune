//! Le nettoyage : retirer d'un message tout ce qui mènerait à l'utilisateur ou à son matériel.
//!
//! Repérer d'abord, remplacer ensuite : chaque règle de `REGLES` lit seule le texte d'origine ; les
//! morceaux qui se chevauchent sont réunis, puis remplacés d'un coup. Ce qu'une règle reconnaît est
//! donc caché, quoi que trouvent les autres, à trois exceptions près (`morceau_d_un_nom`). Puis
//! seulement le message trop long est coupé. Dans le doute, on remplace.
//!
//! [`Nettoye`] ne se fabrique qu'ici, et [`crate::composer`] n'accepte que lui : écrire une ligne
//! qui n'est pas nettoyée ne se compile pas.

mod adresses;
mod appareils;
mod caches;
mod chemins;
mod entourage;
mod groupes;
pub(crate) mod marques;
mod noms;
mod numeros;
mod plantage;
mod reseau;

pub use caches::{Caches, DossierDuProfil, NOMS_MAX, NomRefuse, Sel};
pub use numeros::{ANNONCEURS, Annonceur, Colle};
pub use plantage::{plantage, sans_citations};

use numeros::Valeur;

use crate::texte::{Morceau, RELUES, avant, couper, depuis, entre, poser, reperer, reunir, separe, visibles};

/// Le message le plus long gardé, en caractères (coupé **après** le nettoyage) : la ligne la plus
/// longue, qu'il ne peut pas dépasser.
pub const MESSAGE_MAX: usize = crate::forme::LIGNE_MAX;

/// Le texte le plus long donné au nettoyage, en octets (64 Kio) : voir [`borner`].
pub const ENTREE_MAX: usize = 64 * 1024;

/// Les passages au plus. Le premier trouve tout ce que les règles reconnaissent dans le texte
/// d'origine ; les suivants, ce qui ne se reconnaît qu'à côté d'une marque. Ils ne rendent rien
/// lisible : ils cachent davantage, ou changent une empreinte. Presque toujours, le deuxième ne
/// trouve rien.
const PASSAGES: usize = 4;

/// Un message nettoyé. Seul ce module sait en fabriquer un : le compilateur empêche d'écrire au
/// journal un texte reçu qui n'est pas passé par lui. Les comptes (répétitions, plantages, lignes
/// perdues), dont le texte est écrit ici, n'ont pas besoin des règles.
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
/// autre, par les règles (sans noms à cacher) : aucun texte reçu ne devient un [`Nettoye`] sans
/// elles.
pub fn plantage_seul(fichier: &str, ligne: u32) -> Nettoye {
    nettoyer(
        &plantage::lieu(fichier, ligne),
        &Caches::default(),
        &Sel::new([0; 16]),
    )
}

/// Le message nettoyé : `caches` dit les dossiers et les noms de ce PC à remplacer, `sel` entre
/// dans les empreintes. Nettoyer un message déjà nettoyé ne change plus rien, sauf de rares lignes
/// (`docs/SECURITE.md`, « Ce qui n'est pas couvert ») : une empreinte y change, ou davantage est caché ; rien ne
/// s'y lit de plus.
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

/// Une règle : à la lettre `i` du message, ce qu'elle reconnaît (d'où à où) et par quoi elle le
/// remplace ; elle reçoit les noms à cacher, le sel, et ce que les règles d'avant ont repéré, qu'elle
/// s'en serve ou non.
type Regle = fn(&[char], usize, &Caches, &Sel, &[Morceau]) -> Option<Morceau>;

/// Les règles (celles de l'organigramme, §2). Chacune lit le texte d'origine. Leur ordre compte :
/// - quand deux commencent à la même lettre, la première donne la marque ;
/// - les numéros passent après les règles qui repèrent un chemin, une adresse ou un appareil :
///   [`morceau_d_un_nom`] regarde ce qu'elles ont trouvé. Plus tôt, `D:\Série : accès refusé`
///   perdrait l'erreur. Une règle neuve qui repère un nom où « série » peut être écrit passe donc
///   avant eux.
///
/// Une donnée privée de plus : sa règle prend sa place ici, et nulle part ailleurs ; oubliée ici, le
/// compilateur dit qu'elle ne sert à rien. Une marque neuve qu'elle pose va dans
/// `marques::MARQUES`, et une donnée qu'elle reconnaît dans `SEULES` (`tests/essais/formes.rs`).
const REGLES: [Regle; 6] = [
    |c, i, _, sel, _| depuis(i, appareils::ici(c, i, sel)),
    |c, i, _, _, _| depuis(i, reseau::ici(c, i)),
    |c, i, caches, sel, _| {
        // Un identifiant d'appareil a des `\`, mais n'est pas un chemin : il garde sa marque.
        depuis(
            i,
            appareils::ici(c, i, sel).or_else(|| chemins::dossier_connu(c, i, caches)),
        )
        .or_else(|| chemins::ici(c, i))
    },
    |c, i, _, _, _| depuis(i, adresses::ici(c, i)),
    |c, i, _, sel, trouves| numeros::ici(c, i, sel, |valeur| morceau_d_un_nom(c, i, valeur, trouves)),
    |c, i, caches, sel, _| depuis(i, noms::ici(c, i, caches, sel)),
];

/// Toutes les règles, une fois : repérer d'abord tout ce qu'elles reconnaissent, puis remplacer
/// d'un coup. Aucune ne peut ainsi découvrir ce qu'une autre cachait.
fn un_passage(texte: &str, caches: &Caches, sel: &Sel) -> String {
    let c: Vec<char> = texte.chars().collect();
    poser(&c, &tout_reperer(&c, caches, sel))
}

/// Les morceaux du texte à cacher, en ordre, et disjoints.
fn tout_reperer(c: &[char], caches: &Caches, sel: &Sel) -> Vec<Morceau> {
    REGLES.iter().fold(Vec::new(), |mut trouves, regle| {
        let neufs = reperer(c, |c, i| regle(c, i, caches, sel, &trouves));
        trouves.extend(neufs);
        reunir(trouves)
    })
}

/// La première des trois exceptions à la garantie (les deux autres : `reperer`, dans `src/texte.rs`,
/// passe une marque que le texte d'origine écrivait déjà, et ne relit que les `RELUES` dernières
/// lettres d'un morceau). Un mot qui annonce un numéro n'en annonce pas s'il
/// n'est qu'un morceau d'un nom déjà repéré, le dossier d'un chemin complet (`D:\Série : accès
/// refusé`), une adresse (`nas-serial.example.com : absent`) ou un identifiant d'appareil, et que ni
/// les trois premiers mots derrière ce nom, ni ce qui suit leur signe, ne ressemblent à un numéro
/// (`D:\Série : accès refusé par le lecteur 7XYZ1234` se lit donc en entier derrière le chemin). Sans
/// elle, l'erreur ne se lirait plus. Le nom d'une option
/// (`D:\x --api-key: …`) n'est pas un morceau du dossier : ce qui la suit est caché. `trouves` : ce que
/// les règles d'avant ont repéré.
fn morceau_d_un_nom(c: &[char], i: usize, valeur: Valeur, trouves: &[Morceau]) -> bool {
    let x = avant(c, i);
    if x.is_whitespace() || ",;(".contains(x) || numeros::option(c, i).is_some() {
        return false;
    }
    let devant = trouves.partition_point(|m| m.debut < i);
    let nom = trouves
        .get(..devant)
        .and_then(<[Morceau]>::last)
        // Plus loin de la fin du nom, chaque annonceur ferait relire toute la ligne.
        .filter(|m| (1..=RELUES).contains(&m.fin.saturating_sub(i)));
    nom.is_some_and(|m| {
        let devant = entre(c, m.debut, i);
        // Le serveur lui-même (`\\S/N AB12`) n'est le dossier de personne ; d'un chemin sans lecteur,
        // rien ne dit où il finit. Un chemin d'Unix avale la phrase qui le suit : l'annonceur peut en
        // venir (`/home/<x>/{"key": "…"}`, `/home/<x>/y --api-key: …`, `file:///data/x --api-key: …`),
        // et la valeur aussi (`file:///data/usb-serial 1000 : …`).
        let serveur = m.neuf == marques::RESEAU && devant.iter().all(|x| separe(*x));
        let sans_lecteur = m.neuf.ends_with(marques::CHEMIN);
        let adresse = adresses::fin_sans_blanc(c, m.debut);
        let unix = || {
            !adresses::un_fichier_de_windows(c, m.debut)
                && chemins::d_unix(c, m.debut, i, m.neuf == marques::ADRESSE)
        };
        let phrase = devant.iter().any(|x| chemins::signe(*x))
            || adresse.is_some_and(|fin| fin <= i)
            || (!chemins::dans_un_nom(devant) && (adresse.is_some() || unix()));
        let fin = adresse.map_or(m.fin, |fin| fin.min(m.fin));
        !(serveur || sans_lecteur || phrase || numeros::annonce_un_numero(c, valeur, fin))
    })
}

#[cfg(test)]
mod essais;
