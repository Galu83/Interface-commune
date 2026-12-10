//! Ce que se partagent le logiciel, le fil « journal » et le crochet de plantage : la file des
//! messages, ce qu'il faut cacher, les dernières lignes. Trois verrous, tenus le temps d'une
//! copie, jamais pendant une écriture.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use journal_commun_coeur::forme::{Heure, Niveau};
use journal_commun_coeur::nettoyage::{Caches, NomRefuse, Sel, borner};
use journal_commun_coeur::rapport::LIGNES_MAX;
use journal_commun_coeur::tenue::{self, ATTENTE_MAX, Noms};

use crate::bord::{ACacher, Bord};
use crate::disque::Disque;
use crate::plantage::PATIENCE;
use crate::plume::{Cahier, Plume};
use crate::reglages::Reglages;

/// Le temps entre deux essais d'un verrou qu'on n'attend pas sans fin.
const ENTRE_DEUX: Duration = Duration::from_millis(1);
/// Le fil se réveille au moins à ce rythme : bilans, mode détaillé, pertes à dire.
pub(crate) const MINUTE: Duration = Duration::from_secs(60);

/// Un message déposé, pas encore nettoyé.
pub(crate) struct Message {
    pub(crate) cahier: Cahier,
    pub(crate) heure: Heure,
    pub(crate) niveau: Niveau,
    pub(crate) auteur: &'static str,
    pub(crate) texte: String,
}

/// Une chose demandée au fil « journal ».
pub(crate) enum Ordre {
    /// Ce lancement est le principal.
    Principal,
    /// Le mode détaillé : allumé à cette heure, ou éteint.
    Detaille(Option<u64>),
    /// Tout effacer.
    Effacer,
}

/// Ce qui attend dans la file.
pub(crate) enum Depot {
    Message(Message),
    Ordre(Ordre),
}

/// Ce que le fil « journal » a à faire.
pub(crate) enum Tour {
    /// Ceci.
    Depot(Depot),
    /// Les bilans de chaque minute.
    Minute,
    /// Finir.
    Arret,
}

/// La file.
#[derive(Default)]
pub(crate) struct File {
    pub(crate) attente: VecDeque<Depot>,
    /// Les messages perdus, pas encore dits.
    pub(crate) perdus: u64,
    /// Le fil « journal » a retiré une chose de la file et ne l'a pas finie.
    pub(crate) en_cours: bool,
    /// L'arrêt est demandé : plus rien n'entre.
    arret: bool,
    /// Le fil « journal » ne tourne plus.
    pub(crate) finie: bool,
    detaille: Option<u64>,
    principal: bool,
}

/// Ce qu'il faut cacher.
#[derive(Default)]
struct Secrets {
    caches: Arc<Caches>,
    /// `None` : les noms de ce PC ne sont pas encore connus, rien ne s'écrit.
    sel: Option<Sel>,
}

/// Ce que tous se partagent.
pub(crate) struct Partage {
    pub(crate) reglages: Reglages,
    pub(crate) noms: Noms,
    pub(crate) disque: Arc<dyn Disque>,
    // VERROU : le crochet de plantage doit pouvoir vider la file.
    pub(crate) file: Mutex<File>,
    // VERROU : le logiciel ajoute des noms, le fil « journal » et le crochet les lisent.
    secrets: Mutex<Secrets>,
    // VERROU : le logiciel les lit pour le rapport, le fil « journal » les ajoute.
    dernieres: Mutex<VecDeque<String>>,
    /// Il y a à faire.
    a_faire: Condvar,
    /// Il n'y a plus rien à faire, ou plus personne pour le faire.
    calme: Condvar,
}

impl Partage {
    pub(crate) fn new(reglages: Reglages, noms: Noms, disque: Arc<dyn Disque>) -> Self {
        let file = File {
            detaille: reglages.detaille,
            ..File::default()
        };
        Self {
            reglages,
            noms,
            disque,
            file: Mutex::new(file),
            secrets: Mutex::default(),
            dernieres: Mutex::default(),
            a_faire: Condvar::new(),
            calme: Condvar::new(),
        }
    }

    pub(crate) fn bord(&self) -> &dyn Bord {
        self.reglages.bord.as_ref()
    }

    pub(crate) fn plume(&self) -> Plume {
        Plume::new(
            Arc::clone(&self.disque),
            self.reglages.logiciel,
            self.noms.clone(),
        )
    }

    // ----- La file, côté logiciel : déposer et repartir.

    /// Dépose un message. Il est perdu, et compté, si la file est pleine.
    pub(crate) fn deposer(
        &self,
        cahier: Cahier,
        heure: Heure,
        niveau: Niveau,
        auteur: &'static str,
        m: &str,
    ) {
        let message = Message {
            cahier,
            heure,
            niveau,
            auteur,
            texte: borner(m).to_string(),
        };
        let mut f = verrou(&self.file);
        if f.arret || f.finie || f.attente.len() >= ATTENTE_MAX {
            f.perdus = f.perdus.saturating_add(1);
            return;
        }
        f.attente.push_back(Depot::Message(message));
        drop(f);
        self.a_faire.notify_one();
    }

    /// Demande quelque chose au fil « journal ». Un ordre passe toujours ; il remplace celui du
    /// même genre qui attendait.
    pub(crate) fn ordonner(&self, ordre: Ordre) {
        let mut f = verrou(&self.file);
        if f.arret || f.finie {
            return;
        }
        match &ordre {
            Ordre::Principal => {
                if std::mem::replace(&mut f.principal, true) {
                    return;
                }
            }
            Ordre::Detaille(depuis) => {
                f.detaille = *depuis;
                let eteint = depuis.is_none();
                f.attente.retain(|d| match d {
                    Depot::Message(m) => !(eteint && m.cahier == Cahier::Detaille),
                    Depot::Ordre(o) => !matches!(o, Ordre::Detaille(_)),
                });
            }
            // Ce qui attendait était à effacer aussi.
            Ordre::Effacer => f.attente.retain(|d| match d {
                Depot::Message(_) => false,
                Depot::Ordre(o) => !matches!(o, Ordre::Effacer),
            }),
        }
        f.attente.push_back(Depot::Ordre(ordre));
        drop(f);
        self.a_faire.notify_one();
    }

    /// Le mode détaillé est-il allumé ?
    pub(crate) fn detaille(&self) -> bool {
        let depuis = verrou(&self.file).detaille;
        tenue::detaille(depuis, self.bord().secondes())
    }

    /// Le mode détaillé s'est éteint seul.
    pub(crate) fn eteindre(&self, depuis: Option<u64>) {
        let mut f = verrou(&self.file);
        if f.detaille == depuis {
            f.detaille = None;
        }
    }

    /// Attend que tout ce qui est déposé soit écrit, `au_plus` ce temps ; l'est-il ?
    pub(crate) fn vider(&self, au_plus: Duration) -> bool {
        let f = verrou(&self.file);
        let occupe = |f: &mut File| !f.finie && (f.en_cours || !f.attente.is_empty());
        let f = attendre(&self.calme, f, au_plus, occupe);
        f.attente.is_empty() && !f.en_cours
    }

    /// Demande l'arrêt, et l'attend `au_plus` ce temps.
    pub(crate) fn arreter(&self, au_plus: Duration) {
        let mut f = verrou(&self.file);
        f.arret = true;
        self.a_faire.notify_one();
        drop(attendre(&self.calme, f, au_plus, |f| !f.finie));
    }

    // ----- La file, côté fil « journal ».

    /// La chose suivante à faire ; attend qu'il y en ait une. `minute` : quand, au plus tard.
    pub(crate) fn prendre(&self, minute: Duration) -> Tour {
        let mut f = verrou(&self.file);
        loop {
            f.en_cours = true;
            if let Some(reste) = minute.checked_sub(self.bord().ecoule()).filter(|r| !r.is_zero()) {
                if let Some(depot) = f.attente.pop_front() {
                    return Tour::Depot(depot);
                }
                if f.arret {
                    return Tour::Arret;
                }
                f.en_cours = false;
                self.calme.notify_all();
                f = self
                    .a_faire
                    .wait_timeout(f, reste.min(MINUTE))
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            } else {
                return Tour::Minute;
            }
        }
    }

    /// Rien n'attend plus.
    pub(crate) fn vide(&self) -> bool {
        verrou(&self.file).attente.is_empty()
    }

    /// Le fil « journal » vient de planter : ce qu'il faisait est perdu.
    pub(crate) fn tombe(&self) {
        let mut f = verrou(&self.file);
        if std::mem::take(&mut f.en_cours) {
            f.perdus = f.perdus.saturating_add(1);
        }
    }

    /// Le fil « journal » ne tourne plus : ce qui attendait est perdu.
    pub(crate) fn finir(&self) {
        let mut f = verrou(&self.file);
        f.finie = true;
        f.en_cours = false;
        let restent = f
            .attente
            .drain(..)
            .filter(|d| matches!(d, Depot::Message(_)))
            .count();
        f.perdus = f
            .perdus
            .saturating_add(u64::try_from(restent).unwrap_or(u64::MAX));
        drop(f);
        self.calme.notify_all();
    }

    /// Les messages perdus depuis la dernière fois.
    pub(crate) fn perdus(&self) -> u64 {
        std::mem::take(&mut verrou(&self.file).perdus)
    }

    // ----- Le crochet de plantage : jamais d'attente sans fin.

    /// Tous les messages en attente, et le nombre de ceux déjà perdus. Attend d'abord que le fil
    /// « journal » ait fini le sien (`le_sien` : c'est lui qui plante). `au_plus` ce temps pour le
    /// verrou, autant pour le fil.
    pub(crate) fn tout_prendre(&self, le_sien: bool, au_plus: Duration) -> (Vec<Message>, u64) {
        let Some(f) = verrou_patient(&self.file, au_plus) else {
            return (Vec::new(), 0);
        };
        let mut f = attendre(&self.calme, f, au_plus, |f| f.en_cours && !le_sien);
        let mut messages = Vec::new();
        let mut ordres = VecDeque::new();
        for depot in f.attente.drain(..) {
            match depot {
                Depot::Message(m) => messages.push(m),
                Depot::Ordre(_) => ordres.push_back(depot),
            }
        }
        f.attente = ordres;
        (messages, std::mem::take(&mut f.perdus))
    }

    // ----- Ce qu'il faut cacher.

    /// Cache un nom de plus.
    pub(crate) fn cacher(&self, nom: &str) -> Result<(), NomRefuse> {
        Arc::make_mut(&mut verrou(&self.secrets).caches).nom(nom)
    }

    /// Ce qu'il faut cacher sur ce PC est connu : on peut écrire.
    pub(crate) fn connaitre(&self, pc: &ACacher, sel: Sel) {
        let mut s = verrou(&self.secrets);
        pc.verser(Arc::make_mut(&mut s.caches));
        s.sel = Some(sel);
    }

    /// Ce qu'il faut cacher, si on le sait déjà.
    pub(crate) fn secrets(&self) -> Option<(Arc<Caches>, Sel)> {
        verrou(&self.secrets).copier()
    }

    /// [`Partage::secrets`], sans attendre son verrou plus que cela.
    pub(crate) fn secrets_patients(&self, au_plus: Duration) -> Option<(Arc<Caches>, Sel)> {
        verrou_patient(&self.secrets, au_plus)?.copier()
    }

    /// Les noms donnés par le logiciel, que ceux de ce PC soient connus ou non.
    pub(crate) fn caches(&self) -> Arc<Caches> {
        Arc::clone(&verrou(&self.secrets).caches)
    }

    // ----- Les dernières lignes.

    /// Retient une ligne écrite au journal. Sans attendre sans fin : le crochet de plantage passe
    /// par ici.
    pub(crate) fn retenir(&self, ligne: String) {
        let Some(mut d) = verrou_patient(&self.dernieres, PATIENCE) else {
            return;
        };
        if d.len() >= LIGNES_MAX {
            d.pop_front();
        }
        d.push_back(ligne);
    }

    pub(crate) fn oublier_les_lignes(&self) {
        verrou(&self.dernieres).clear();
    }

    pub(crate) fn dernieres(&self) -> Vec<String> {
        verrou(&self.dernieres).iter().cloned().collect()
    }
}

impl Secrets {
    fn copier(&self) -> Option<(Arc<Caches>, Sel)> {
        Some((Arc::clone(&self.caches), self.sel.clone()?))
    }
}

/// Prend un verrou. Un fil qui a planté en le tenant n'y laisse rien d'à moitié fait.
pub(crate) fn verrou<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Prend un verrou, ou y renonce au bout de ce temps.
fn verrou_patient<T>(m: &Mutex<T>, au_plus: Duration) -> Option<MutexGuard<'_, T>> {
    let depart = Instant::now();
    loop {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(g)) => return Some(g.into_inner()),
            Err(TryLockError::WouldBlock) if depart.elapsed() >= au_plus => return None,
            Err(TryLockError::WouldBlock) => sleep(ENTRE_DEUX),
        }
    }
}

/// Attend, `au_plus` ce temps, que `encore` ne soit plus vrai.
fn attendre<'a, T>(
    signal: &Condvar,
    g: MutexGuard<'a, T>,
    au_plus: Duration,
    encore: impl FnMut(&mut T) -> bool,
) -> MutexGuard<'a, T> {
    signal
        .wait_timeout_while(g, au_plus, encore)
        .unwrap_or_else(PoisonError::into_inner)
        .0
}
