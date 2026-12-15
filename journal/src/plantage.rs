//! Le crochet de plantage : le geste que Rust appelle quand un fil plante. Il écrit les messages
//! en attente, puis « plantage, fichier:ligne, message ». Le message n'est écrit que si le code le
//! contient tout entier : composé pendant la marche, il peut citer un texte de l'utilisateur.
//!
//! Le travail se fait sur un fil à part, que celui qui plante attend un instant : un disque qui ne
//! répond plus ne le retient pas, et un défaut du journal lui-même ne replante pas pendant le
//! plantage (Rust arrêterait tout net).

use std::any::Any;
use std::cell::Cell;
use std::panic::{PanicHookInfo, set_hook, take_hook};
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use journal_commun_coeur::forme::NiveauDeLigne;
use journal_commun_coeur::nettoyage::{Caches, Nettoye, Sel, borner, nettoyer, plantage, plantage_seul};

use crate::ecrivain::AUTEUR;
use crate::fil;
use crate::partage::{Partage, verrou};
use crate::plume::{Cahier, Note};

/// Ce qu'on attend un verrou, au plus.
pub(crate) const PATIENCE: Duration = Duration::from_millis(200);
/// Ce que le fil qui plante attend, en tout, au plus ; un ordre aussi.
pub(crate) const ATTENTE: Duration = Duration::from_secs(1);

/// Ce qui remplace un message composé pendant la marche.
const COMPOSE: &str = "message non noté";

/// Ce que fait un fil, pour le crochet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Fil {
    /// Un fil du logiciel.
    Autre,
    /// Le fil « journal ».
    Journal,
    /// Celui qui écrit un plantage : s'il plante aussi, on n'insiste pas.
    Secours,
}

thread_local! {
    // ÉTAT GLOBAL : un par fil. Le crochet de Rust est appelé sans paramètre, sur le fil qui
    // plante : seul ce fil peut dire s'il est le fil « journal » ou celui d'un plantage
    // (`docs/ORGANIGRAMME-JOURNAL.md` §6).
    static CE_FIL: Cell<Fil> = const { Cell::new(Fil::Autre) };
}

/// À dire au début du fil « journal ».
pub(crate) fn ce_fil_est_le_journal() {
    CE_FIL.set(Fil::Journal);
}

/// Ce que fait le fil qui appelle.
pub(crate) fn ce_fil() -> Fil {
    CE_FIL.try_with(Cell::get).unwrap_or(Fil::Autre)
}

/// Un plantage.
pub(crate) struct Accident {
    pub(crate) fichier: String,
    pub(crate) ligne: u32,
    pub(crate) message: String,
    /// C'est le fil « journal » qui plante.
    pub(crate) le_sien: bool,
}

/// Pose le crochet de ce journal, devant celui déjà là, qui garde son rôle.
pub(crate) fn poser(partage: &Arc<Partage>) {
    // ÉTAT GLOBAL : le crochet de Rust l'est ; deux journaux ouverts à la fois ne doivent pas
    // s'en faire perdre un (`docs/ORGANIGRAMME-JOURNAL.md` §5 et §6 : le troisième verrou).
    static UN_A_LA_FOIS: Mutex<()> = Mutex::new(());
    if std::thread::panicking() {
        return; // Rust refuse qu'on y touche pendant un plantage.
    }
    let _un = verrou(&UN_A_LA_FOIS);
    let partage = Arc::downgrade(partage);
    let ancien = take_hook();
    set_hook(Box::new(move |info| {
        if let Some(le_sien) = a_noter(ce_fil())
            && let Some(partage) = partage.upgrade()
        {
            noter(&partage, info, le_sien);
        }
        ancien(info);
    }));
}

/// Le plantage de ce fil est-il à noter, et est-ce celui du fil « journal » (`Some(true)`) ? Celui
/// qui écrit un plantage et plante à son tour n'est pas noté : on n'insiste pas.
pub(crate) fn a_noter(fil: Fil) -> Option<bool> {
    match fil {
        Fil::Autre => Some(false),
        Fil::Journal => Some(true),
        Fil::Secours => None,
    }
}

/// Ce qu'on peut écrire d'un message de plantage : lui-même s'il est fixe, écrit d'avance dans le
/// code (Rust le donne alors en `&'static str`). Composé pendant la marche (une `String`), il peut
/// contenir un texte de l'utilisateur, qu'aucun nettoyage ne reconnaît : il n'est pas écrit.
fn message(charge: &(dyn Any + Send)) -> &str {
    charge
        .downcast_ref::<&'static str>()
        .map_or(COMPOSE, |m| borner(m))
}

/// Fait écrire ce plantage, et l'attend un instant ; s'il y en a trop, il est seulement compté.
fn noter(partage: &Arc<Partage>, info: &PanicHookInfo<'_>, le_sien: bool) {
    if !partage.admettre_un_plantage(PATIENCE) {
        return;
    }
    let lieu = info.location();
    let accident = Accident {
        fichier: lieu.map_or("", |l| l.file()).to_string(),
        ligne: lieu.map_or(0, |l| l.line()),
        message: message(info.payload()).to_string(),
        le_sien,
    };
    // Rien n'y passe : il se ferme quand le fil a fini, ou planté.
    let (garde, fini) = sync_channel::<()>(1);
    let partage = Arc::clone(partage);
    let lance = fil::lancer("journal-plantage", move || {
        let _garde = garde;
        CE_FIL.set(Fil::Secours);
        secourir(&partage, &accident);
    });
    if lance.is_ok() {
        fini.recv_timeout(ATTENTE).unwrap_or_default();
    }
}

/// Écrit les messages en attente, puis le plantage. Sans ce qu'il faut cacher, rien d'autre que
/// son lieu : les messages attendent.
pub(crate) fn secourir(partage: &Partage, accident: &Accident) {
    let sait_cacher = partage.secrets_patients(accident.le_sien, PATIENCE).is_some();
    let heure = partage.bord().heure();
    let mut reprise = partage.reprendre(sait_cacher, accident.le_sien, PATIENCE);
    let messages = std::mem::take(&mut reprise.messages);
    // Pris une fois les messages repris, jamais avant : un nom caché avant qu'une ligne soit notée
    // y est forcément.
    let secrets = if sait_cacher {
        partage.secrets_patients(accident.le_sien, PATIENCE)
    } else {
        None
    };
    let pertes = &mut reprise.pertes;
    let mut plume = partage.plume();
    let mut ecrire = |cahier, heure, niveau, auteur, message: &Nettoye| {
        let note = Note {
            heure,
            niveau,
            auteur,
            message,
        };
        // Jamais en principal : tourner n'est pas urgent.
        plume.ecrire(cahier, false, &note)
    };
    let dit = match secrets {
        Some((caches, sel)) => {
            for m in messages {
                let propre = nettoyer(&m.texte, &caches, &sel);
                if !ecrire(m.cahier, m.heure, m.niveau, m.auteur, &propre) {
                    pertes.perdre(1);
                }
            }
            let dit = plantage(&accident.fichier, accident.ligne, &accident.message);
            nettoyer(&dit, &caches, &sel)
        }
        None => {
            pertes.perdre(u64::try_from(messages.len()).unwrap_or(u64::MAX));
            plantage_seul(&accident.fichier, accident.ligne)
        }
    };
    if let Some(perdues) = pertes.a_dire()
        && ecrire(
            Cahier::Ordinaire,
            heure,
            NiveauDeLigne::Attention,
            AUTEUR,
            &perdues,
        )
    {
        pertes.dites();
    }
    if let Some(attendent) = ils_attendent(reprise.restent) {
        ecrire(
            Cahier::Ordinaire,
            heure,
            NiveauDeLigne::Attention,
            AUTEUR,
            &attendent,
        );
    }
    if !ecrire(Cahier::Ordinaire, heure, NiveauDeLigne::Erreur, AUTEUR, &dit) {
        pertes.perdre(1);
    }
}

/// La ligne qui dit combien de messages restent dans la file : un texte d'ici, qui n'a rien à
/// cacher.
fn ils_attendent(combien: usize) -> Option<Nettoye> {
    let dit = match combien {
        0 => return None,
        1 => "1 ligne attend encore d'être écrite".to_string(),
        n => format!("{n} lignes attendent encore d'être écrites"),
    };
    Some(nettoyer(&dit, &Caches::default(), &Sel::new([0; 16])))
}
