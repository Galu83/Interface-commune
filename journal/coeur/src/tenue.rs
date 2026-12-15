//! La tenue des fichiers : que faire à l'ouverture, avant chaque écriture, à chaque réglage.
//! Rien n'est fait ici : des [`Operation`] sont rendues, dans l'ordre, à qui touche au disque.

use std::time::Duration;

use crate::forme::{en_tete, relire};
use crate::nettoyage::Nettoye;

pub mod declaration;

/// La taille au-delà de laquelle un fichier tourne : 1 Mio.
pub const TAILLE_MAX: u64 = 1024 * 1024;
/// La taille que ne dépasse jamais un journal qui ne peut pas tourner.
pub const TAILLE_LIMITE: u64 = 2 * TAILLE_MAX;
/// Les messages en attente au plus ; les suivants sont perdus, et comptés.
pub const ATTENTE_MAX: usize = 512;
/// Le temps gardé d'un journal mis de côté.
pub const ANCIEN_GARDE: Duration = Duration::from_secs(30 * 24 * 3600);
/// La durée du mode détaillé, en secondes : 24 h.
pub const DETAILLE_SECONDES: u64 = 24 * 3600;

/// Les noms des fichiers, dans le dossier de données du logiciel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Noms {
    journal: String,
    copies: Vec<String>,
}

impl Noms {
    /// Le nom du journal et ceux de ses copies, de la plus récente à la plus vieille.
    pub fn new(journal: &str, copies: &[&str]) -> Self {
        Self {
            journal: journal.to_string(),
            copies: copies.iter().map(|c| (*c).to_string()).collect(),
        }
    }

    /// Le journal.
    pub fn journal(&self) -> &str {
        &self.journal
    }

    /// Ses copies, de la plus récente à la plus vieille.
    pub fn copies(&self) -> &[String] {
        &self.copies
    }

    /// Le journal mis de côté, qui n'était pas à nous.
    pub fn ancien(&self) -> String {
        format!("{}-ancien", self.journal)
    }

    /// Le journal détaillé.
    pub fn detaille(&self) -> String {
        format!("{}-detaille", self.journal)
    }
}

/// Une opération à faire sur le disque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operation {
    /// Effacer ce fichier, s'il existe.
    Effacer(String),
    /// Renommer ce fichier, s'il existe, en remplaçant celui qui a déjà ce nom.
    Renommer {
        /// Son nom.
        de: String,
        /// Son nouveau nom.
        vers: String,
    },
    /// Créer ce fichier, avec sa première ligne ([`en_tete`]).
    Commencer(String),
}

/// Ce que contient un fichier déjà là.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContenuLu {
    /// Absent, ou vide.
    Rien,
    /// Notre première ligne, et toutes les autres se relisent.
    ANous,
    /// Autre chose : jamais déclaré ni repris.
    Inconnu,
    /// On n'a pas pu le lire (un autre programme le tient) : on n'en fait rien, et on réessaiera.
    Illisible,
}

/// Ce que contient ce texte, lu en entier. Une seule ligne inconnue suffit : elle peut venir
/// d'une ancienne version du logiciel, qui ne nettoyait rien. Une dernière ligne sans fin ne
/// compte pas : une coupure de courant laisse ainsi une ligne coupée, ou des zéros.
pub fn reconnaitre(texte: &str, logiciel: &'static str) -> ContenuLu {
    let (entieres, reste) = lignes_entieres(texte);
    let mut lignes = entieres.lines();
    match lignes.next() {
        None if en_tete(logiciel).starts_with(reste.trim_end_matches('\0')) => ContenuLu::Rien,
        None => ContenuLu::Inconnu,
        Some(premiere) if premiere == en_tete(logiciel) && lignes.all(|l| relire(l).is_some()) => {
            ContenuLu::ANous
        }
        Some(_) => ContenuLu::Inconnu,
    }
}

/// Les lignes entières de ce texte, et ce qui les suit.
fn lignes_entieres(texte: &str) -> (&str, &str) {
    let fin = texte.rfind('\n').map_or(0, |n| n + 1);
    texte.split_at_checked(fin).unwrap_or((texte, ""))
}

/// Comment reprendre un fichier dont la dernière ligne n'a pas de fin, avant d'y ajouter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raccord {
    /// Rien à reprendre.
    Continuer,
    /// Retirer ce qui dépasse de cette longueur, en octets.
    Couper(u64),
    /// Ajouter une fin de ligne : ce fichier n'est pas à nous, on n'en retire rien.
    Finir,
}

/// Comment reprendre ce fichier, lu en entier.
pub fn reprendre(octets: &[u8], logiciel: &'static str) -> Raccord {
    let entieres = octets.iter().rposition(|o| *o == b'\n').map_or(0, |n| n + 1);
    if entieres == octets.len() {
        return Raccord::Continuer;
    }
    let debut = en_tete(logiciel);
    let a_nous = if entieres > 0 {
        let premiere = octets.split(|o| *o == b'\n').next().unwrap_or_default();
        premiere.strip_suffix(b"\r").unwrap_or(premiere) == debut.as_bytes()
    } else {
        let sans_zeros = octets.iter().rposition(|o| *o != 0).map_or(0, |n| n + 1);
        octets
            .get(..sans_zeros)
            .is_some_and(|o| debut.as_bytes().starts_with(o))
    };
    if a_nous {
        Raccord::Couper(u64::try_from(entieres).unwrap_or(u64::MAX))
    } else {
        Raccord::Finir
    }
}

/// Ce qu'on sait à l'ouverture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OuvertureDuJournal {
    /// Ce lancement est le principal : sinon, il ne fait qu'ajouter ses lignes.
    pub principal: bool,
    /// Ce que contient le journal.
    pub journal: ContenuLu,
    /// Aucun lancement principal n'a encore effacé les copies d'avant l'adoption.
    pub premiere: bool,
    /// Depuis quand un journal est de côté, s'il y en a un.
    pub ancien: Option<Duration>,
    /// Le mode détaillé est allumé.
    pub detaille: bool,
}

/// Que faire à l'ouverture, et quand un lancement devient le principal.
pub fn ouvrir(noms: &Noms, etat: OuvertureDuJournal) -> Vec<Operation> {
    let mut gestes = Vec::new();
    if etat.principal {
        let inconnu = etat.journal == ContenuLu::Inconnu;
        // Les copies d'un journal qui n'est pas à nous n'ont pas été nettoyées non plus.
        if inconnu || (etat.premiere && etat.journal != ContenuLu::Illisible) {
            gestes.extend(noms.copies.iter().cloned().map(Operation::Effacer));
        }
        if inconnu {
            gestes.push(Operation::Renommer {
                de: noms.journal.clone(),
                vers: noms.ancien(),
            });
        } else if etat.ancien.is_some_and(|depuis| depuis >= ANCIEN_GARDE) {
            gestes.push(Operation::Effacer(noms.ancien()));
        }
        if !etat.detaille {
            gestes.push(Operation::Effacer(noms.detaille()));
        }
    }
    let neuf = match etat.journal {
        ContenuLu::Rien => true,
        ContenuLu::ANous | ContenuLu::Illisible => false,
        ContenuLu::Inconnu => etat.principal,
    };
    if neuf {
        gestes.push(Operation::Commencer(noms.journal.clone()));
    }
    gestes
}

/// Ce que l'écrivain retient du journal, d'une ouverture ([`ouvert`]) ou d'un effacement
/// ([`efface`]) à l'autre.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EtatDuJournal {
    /// Toutes ses lignes ont été nettoyées : il peut être déclaré.
    pub a_nous: bool,
    /// Il n'a pas pu être lu : il est rouvert chaque minute.
    pub a_rouvrir: bool,
}

impl EtatDuJournal {
    /// Ce lancement peut-il faire tourner le journal ? Le principal seul, et pas un journal qu'il
    /// n'a pas pu lire : il n'est peut-être pas à nous.
    pub fn peut_tourner(self, principal: bool) -> bool {
        principal && !self.a_rouvrir
    }
}

/// Ce qui suit l'ouverture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ApresOuverture {
    /// Ce qu'on retient du journal.
    pub journal: EtatDuJournal,
    /// Le journal détaillé reste à effacer : à refaire chaque minute.
    pub detaille_a_effacer: bool,
    /// Les copies d'avant l'adoption sont effacées : le noter, pour ne plus y revenir.
    pub adopter: bool,
}

/// Ce qu'on sait une fois faites les opérations d'[`ouvrir`] (`etat`, ce qu'on lui a donné) ;
/// `fait` : toutes ont réussi.
pub fn ouvert(etat: OuvertureDuJournal, fait: bool) -> ApresOuverture {
    let a_rouvrir = etat.principal && etat.journal == ContenuLu::Illisible;
    let a_nous = match etat.journal {
        ContenuLu::Rien | ContenuLu::ANous => true,
        // Mis de côté, un neuf commence à sa place ; sinon, on y ajoute à des lignes inconnues.
        ContenuLu::Inconnu => etat.principal && fait,
        ContenuLu::Illisible => false,
    };
    ApresOuverture {
        journal: EtatDuJournal { a_nous, a_rouvrir },
        detaille_a_effacer: etat.principal && !fait && !etat.detaille,
        // Refusé ou pas lu, on y reviendra : rien d'avant l'adoption ne doit rester.
        adopter: etat.premiere && etat.principal && fait && !a_rouvrir,
    }
}

/// Ce qu'on sait après « Effacer » ([`effacer`]) ; `fait` : tout est effacé, un journal neuf
/// commencé.
pub fn efface(avant: EtatDuJournal, fait: bool) -> EtatDuJournal {
    EtatDuJournal {
        a_nous: avant.a_nous || fait,
        a_rouvrir: avant.a_rouvrir && !fait,
    }
}

/// Que faire d'une ligne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecriture {
    /// L'écrire.
    Ecrire,
    /// Tourner d'abord ; si c'est refusé, [`sans_tourner`] dit que faire.
    Tourner,
    /// La compter perdue.
    Perdre,
}

/// Que faire d'une ligne de `ajout` octets dans un fichier de `taille` octets. Seul le principal
/// tourne.
pub fn avant_d_ecrire(taille: u64, ajout: u64, principal: bool) -> Ecriture {
    if taille.saturating_add(ajout) <= TAILLE_MAX {
        Ecriture::Ecrire
    } else if principal {
        Ecriture::Tourner
    } else {
        sans_tourner(taille, ajout)
    }
}

/// [`avant_d_ecrire`], quand le fichier n'a pas pu tourner : on continue dedans, jusqu'à
/// [`TAILLE_LIMITE`].
pub fn sans_tourner(taille: u64, ajout: u64) -> Ecriture {
    if taille.saturating_add(ajout) <= TAILLE_LIMITE {
        Ecriture::Ecrire
    } else {
        Ecriture::Perdre
    }
}

/// Tourner le journal : il devient la première copie, et un neuf commence.
pub fn tourner(noms: &Noms) -> Vec<Operation> {
    let mut gestes = Vec::new();
    let mut vers: Option<&String> = None;
    for de in noms.copies.iter().rev().chain([&noms.journal]) {
        // La plus vieille copie est remplacée par la suivante.
        gestes.extend(vers.map(|vers| Operation::Renommer {
            de: de.clone(),
            vers: vers.clone(),
        }));
        vers = Some(de);
    }
    if noms.copies.is_empty() {
        gestes.push(Operation::Effacer(noms.journal.clone()));
    }
    gestes.push(Operation::Commencer(noms.journal.clone()));
    gestes
}

/// Tourner le journal détaillé : sans copie.
pub fn tourner_detaille(noms: &Noms) -> Vec<Operation> {
    vec![
        Operation::Effacer(noms.detaille()),
        Operation::Commencer(noms.detaille()),
    ]
}

/// Éteindre le mode détaillé.
pub fn eteindre_detaille(noms: &Noms) -> Vec<Operation> {
    vec![Operation::Effacer(noms.detaille())]
}

/// « Effacer » : tout part, et un journal neuf commence.
pub fn effacer(noms: &Noms) -> Vec<Operation> {
    let mut gestes = vec![Operation::Effacer(noms.journal.clone())];
    gestes.extend(noms.copies.iter().cloned().map(Operation::Effacer));
    gestes.push(Operation::Effacer(noms.ancien()));
    gestes.push(Operation::Effacer(noms.detaille()));
    gestes.push(Operation::Commencer(noms.journal.clone()));
    gestes
}

/// Le mode détaillé, allumé à `depuis` (secondes depuis 1970 ; `None` : éteint), l'est-il encore
/// à `maintenant` ? Une date à venir (l'horloge a reculé) ne compte pas, à une minute près.
pub fn detaille(depuis: Option<u64>, maintenant: u64) -> bool {
    depuis.is_some_and(|d| {
        d <= maintenant.saturating_add(60) && maintenant < d.saturating_add(DETAILLE_SECONDES)
    })
}

/// Les lignes qui n'ont pas pu être écrites, jusqu'à ce qu'on ait pu le dire.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PertesDuJournal(u64);

impl PertesDuJournal {
    /// Compte des lignes perdues.
    pub fn perdre(&mut self, lignes: u64) {
        self.0 = self.0.saturating_add(lignes);
    }

    /// La ligne qui les dit, s'il y en a. Le compte reste tant que [`PertesDuJournal::dites`] ne confirme
    /// pas qu'elle est écrite.
    pub fn a_dire(&self) -> Option<Nettoye> {
        (self.0 > 0).then(|| Nettoye::perdues(self.0))
    }

    /// Combien restent à dire.
    pub fn reste(&self) -> u64 {
        self.0
    }

    /// La ligne est écrite : le compte repart de zéro.
    pub fn dites(&mut self) {
        self.0 = 0;
    }
}
