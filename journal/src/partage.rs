//! Ce que se partagent le logiciel, le fil « journal » et le crochet de plantage : la file des
//! messages et ce qu'il faut cacher. Deux verrous, tenus le temps d'une copie, jamais pendant une
//! écriture.

use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError, TryLockError};
use std::thread::sleep;
use std::time::Duration;

use journal_commun_coeur::forme::{Heure, NiveauDeLigne};
use journal_commun_coeur::nettoyage::{Caches, Nettoye, NomRefuse, Sel, borner};
use journal_commun_coeur::repetitions::Rafale;
use journal_commun_coeur::tenue::{self, ATTENTE_MAX, Noms, PertesDuJournal};

use crate::bord::{ACacher, Bord};
use crate::disque::Disque;
use crate::noms::{GRACE, LENTS};
use crate::plume::{Cahier, Plume};
use crate::reglages::ReglagesDuJournal;

/// Le temps entre deux essais d'un verrou qu'on n'attend pas sans fin.
const ENTRE_DEUX: Duration = Duration::from_millis(1);
/// Le fil se réveille au moins à ce rythme : bilans, mode détaillé, pertes à dire.
pub(crate) const MINUTE: Duration = Duration::from_secs(60);

/// Un message déposé, pas encore nettoyé.
pub(crate) struct Message {
    pub(crate) cahier: Cahier,
    pub(crate) heure: Heure,
    pub(crate) niveau: NiveauDeLigne,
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
    /// Cette chose est un ordre.
    ordre: bool,
    /// Les plantages en train d'écrire ce qu'ils ont repris de la file.
    secours: u32,
    /// L'arrêt est demandé : plus rien n'entre.
    arret: bool,
    /// Le fil « journal » ne tourne plus.
    pub(crate) finie: bool,
    detaille: Option<u64>,
    principal: bool,
    /// Les plantages de la dernière minute.
    plantages: Rafale,
    /// Où on en est des noms à cacher.
    pub(crate) savoir: Savoir,
}

/// Ce qu'on sait des noms à cacher sur ce PC.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Savoir {
    /// Rien encore.
    #[default]
    Rien,
    /// Tous, sauf ceux qui peuvent se faire attendre. En production, un instant seulement : aucun
    /// ne se fait attendre (`BordWindows::noms_lents`).
    Rapides,
    /// Tous.
    Tout,
    /// On ne le saura jamais : les demander a échoué.
    Jamais,
}

/// Ce qu'il faut cacher.
#[derive(Default)]
struct Secrets {
    caches: Arc<Caches>,
    /// `None` : on n'en sait pas assez, rien ne s'écrit.
    sel: Option<Sel>,
}

/// Ce que tous se partagent.
pub(crate) struct Partage {
    pub(crate) reglages: ReglagesDuJournal,
    pub(crate) noms: Noms,
    pub(crate) disque: Arc<dyn Disque>,
    // VERROU : le crochet de plantage doit pouvoir vider la file.
    pub(crate) file: Mutex<File>,
    // VERROU : le logiciel ajoute des noms, le fil « journal » et le crochet les lisent.
    secrets: Mutex<Secrets>,
    /// Il y a à faire.
    a_faire: Condvar,
    /// Il n'y a plus rien à faire, ou plus personne pour le faire.
    pub(crate) calme: Condvar,
}

impl Partage {
    pub(crate) fn new(reglages: ReglagesDuJournal, noms: Noms, disque: Arc<dyn Disque>) -> Self {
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
            Arc::clone(&self.reglages.bord),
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
        niveau: NiveauDeLigne,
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
    /// même genre qui attendait. `false` : il n'y a plus personne pour le suivre.
    pub(crate) fn ordonner(&self, ordre: Ordre) -> bool {
        let mut f = verrou(&self.file);
        if f.arret || f.finie {
            return false;
        }
        match &ordre {
            Ordre::Principal => {
                if std::mem::replace(&mut f.principal, true) {
                    return true;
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
        true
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
        self.vider_selon(au_plus, self.bord())
    }

    /// [`Partage::vider`], `au_plus` ce temps mesuré à cette `montre` : un essai au temps arrêté
    /// borne son attente à une vraie montre.
    pub(crate) fn vider_selon(&self, au_plus: Duration, montre: &dyn Bord) -> bool {
        let f = verrou(&self.file);
        let occupe = |f: &mut File| f.secours > 0 || !f.finie && (f.en_cours || !f.attente.is_empty());
        let f = attendre(&self.calme, f, au_plus, montre, occupe);
        f.attente.is_empty() && !f.en_cours && f.secours == 0
    }

    /// Demande l'arrêt, et l'attend `au_plus` ce temps.
    pub(crate) fn arreter(&self, au_plus: Duration) {
        let mut f = verrou(&self.file);
        f.arret = true;
        self.a_faire.notify_one();
        drop(attendre(&self.calme, f, au_plus, self.bord(), |f| {
            !f.finie || f.secours > 0
        }));
    }

    // ----- La file, côté fil « journal ».

    /// La chose suivante à faire ; attend qu'il y en ait une. `minute` : quand, au plus tard.
    pub(crate) fn prendre(&self, minute: Duration) -> Tour {
        let mut f = verrou(&self.file);
        loop {
            f.en_cours = true;
            f.ordre = false;
            if let Some(reste) = minute.checked_sub(self.bord().ecoule()).filter(|r| !r.is_zero()) {
                if let Some(depot) = f.attente.pop_front() {
                    f.ordre = matches!(depot, Depot::Ordre(_));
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
        let messages = f.attente.drain(..).filter(|d| matches!(d, Depot::Message(_)));
        let combien = u64::try_from(messages.count()).unwrap_or(u64::MAX);
        f.perdus = f.perdus.saturating_add(combien);
        drop(f);
        self.calme.notify_all();
    }

    /// Les messages perdus depuis la dernière fois.
    pub(crate) fn perdus(&self) -> u64 {
        std::mem::take(&mut verrou(&self.file).perdus)
    }

    /// La ligne qui dit combien de plantages n'ont pas été notés ; tout de suite, ou une fois la
    /// rafale passée.
    pub(crate) fn plantages_tus(&self, tout_de_suite: bool) -> Option<Nettoye> {
        let mut f = verrou(&self.file);
        if tout_de_suite {
            f.plantages.arreter()
        } else {
            f.plantages.a_dire(self.bord().ecoule())
        }
    }

    // ----- Le crochet de plantage : jamais d'attente sans fin.

    /// Un plantage de plus : le noter, ou seulement le compter ?
    pub(crate) fn admettre_un_plantage(&self, au_plus: Duration) -> bool {
        let maintenant = self.bord().ecoule();
        verrou_patient(&self.file, au_plus, self.bord()).is_none_or(|mut f| f.plantages.admettre(maintenant))
    }

    /// Reprend les messages en attente, pour les écrire à la place du fil « journal » : ceux d'avant
    /// le premier ordre, qui ne doit pas être doublé (un effacement) ; aucun, si un ordre est en
    /// cours. Sans ce qu'il faut cacher (`sait_cacher`), ils restent tous : le fil les écrira, si le
    /// logiciel survit.
    ///
    /// Attend d'abord que le fil ait fini le sien (`le_sien` : c'est lui qui plante). `au_plus` ce
    /// temps pour le verrou, autant pour le fil.
    pub(crate) fn reprendre(&self, sait_cacher: bool, le_sien: bool, au_plus: Duration) -> Reprise<'_> {
        let mut reprise = Reprise {
            partage: None,
            messages: Vec::new(),
            restent: 0,
            pertes: PertesDuJournal::default(),
        };
        let Some(f) = verrou_patient(&self.file, au_plus, self.bord()) else {
            return reprise;
        };
        let mut f = attendre(&self.calme, f, au_plus, self.bord(), |f| f.en_cours && !le_sien);
        let un_ordre_tarde = f.en_cours && f.ordre;
        while sait_cacher && !un_ordre_tarde && matches!(f.attente.front(), Some(Depot::Message(_))) {
            if let Some(Depot::Message(m)) = f.attente.pop_front() {
                reprise.messages.push(m);
            }
        }
        reprise.restent = f
            .attente
            .iter()
            .filter(|d| matches!(d, Depot::Message(_)))
            .count();
        reprise.pertes.perdre(std::mem::take(&mut f.perdus));
        f.secours = f.secours.saturating_add(1);
        reprise.partage = Some(self);
        reprise
    }

    /// Un ordre ne double pas ce qu'un plantage est en train d'écrire : attend qu'il ait fini,
    /// `au_plus` ce temps.
    pub(crate) fn attendre_le_secours(&self, au_plus: Duration) {
        drop(attendre(
            &self.calme,
            verrou(&self.file),
            au_plus,
            self.bord(),
            |f| f.secours > 0,
        ));
    }

    // ----- Ce qu'il faut cacher.

    /// Cache un nom de plus.
    pub(crate) fn cacher(&self, nom: &str) -> Result<(), NomRefuse> {
        Arc::make_mut(&mut verrou(&self.secrets).caches).nom(nom)
    }

    /// Cache ce qui désigne ce PC ; on en sait maintenant autant.
    pub(crate) fn apprendre(&self, pc: &ACacher, savoir: Savoir) {
        pc.verser(Arc::make_mut(&mut verrou(&self.secrets).caches));
        verrou(&self.file).savoir = savoir;
        self.a_faire.notify_one();
    }

    /// Demander les noms a échoué.
    pub(crate) fn renoncer_aux_noms(&self) {
        let mut f = verrou(&self.file);
        if f.savoir == Savoir::Rien {
            f.savoir = Savoir::Jamais;
        }
        drop(f);
        self.a_faire.notify_one();
    }

    /// Le fil « journal » attend que les noms à cacher soient connus : tous (`Some(true)`), ou tous
    /// sauf les plus lents ; `None` : ils ne le seront pas.
    pub(crate) fn attendre_les_noms(&self) -> Option<bool> {
        let depart = self.bord().ecoule();
        let mut arret = None;
        let mut f = verrou(&self.file);
        loop {
            let reste = match f.savoir {
                Savoir::Tout => return Some(true),
                Savoir::Jamais => return None,
                Savoir::Rapides => LENTS.saturating_sub(self.bord().ecoule().saturating_sub(depart)),
                Savoir::Rien => MINUTE,
            };
            let reste = if f.arret {
                let maintenant = self.bord().ecoule();
                let depuis = maintenant.saturating_sub(*arret.get_or_insert(maintenant));
                reste.min(GRACE.saturating_sub(depuis))
            } else {
                reste
            };
            if reste.is_zero() {
                return (f.savoir == Savoir::Rapides).then_some(false);
            }
            f = self
                .a_faire
                .wait_timeout(f, reste)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }

    /// On en sait assez : on peut écrire.
    pub(crate) fn connaitre(&self, sel: Sel) {
        verrou(&self.secrets).sel = Some(sel);
    }

    /// Ce qu'il faut cacher, si on en sait assez.
    pub(crate) fn secrets(&self) -> Option<(Arc<Caches>, Sel)> {
        verrou(&self.secrets).copier()
    }

    /// [`Partage::secrets`], qu'on attend `au_plus` ce temps (`le_sien` : le fil « journal », qui
    /// les apprend, est celui qui plante ; seul le verrou s'attend).
    pub(crate) fn secrets_patients(&self, le_sien: bool, au_plus: Duration) -> Option<(Arc<Caches>, Sel)> {
        let montre = self.bord();
        let depart = montre.ecoule();
        loop {
            let reste = au_plus.saturating_sub(montre.ecoule().saturating_sub(depart));
            let secrets = verrou_patient(&self.secrets, reste, montre)?.copier();
            if secrets.is_some() || le_sien || reste.is_zero() {
                return secrets;
            }
            sleep(ENTRE_DEUX);
        }
    }

    /// Les noms donnés par le logiciel, que ceux de ce PC soient connus ou non.
    pub(crate) fn caches(&self) -> Arc<Caches> {
        Arc::clone(&verrou(&self.secrets).caches)
    }
}

/// Ce qu'un plantage a repris de la file, et qu'il écrit ; tant qu'il le tient, le journal n'est
/// pas vidé.
pub(crate) struct Reprise<'a> {
    /// À prévenir à la fin ; `None` : rien n'a pu être repris.
    partage: Option<&'a Partage>,
    pub(crate) messages: Vec<Message>,
    /// Les messages laissés dans la file.
    pub(crate) restent: usize,
    /// Les messages perdus, pas encore dits : ceux qui le restent retournent à la file.
    pub(crate) pertes: PertesDuJournal,
}

impl Drop for Reprise<'_> {
    fn drop(&mut self) {
        if let Some(partage) = self.partage {
            let mut f = verrou(&partage.file);
            f.secours = f.secours.saturating_sub(1);
            f.perdus = f.perdus.saturating_add(self.pertes.reste());
            drop(f);
            partage.calme.notify_all();
        }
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

/// Prend un verrou, ou y renonce au bout de ce temps, mesuré à la `montre` du bord.
fn verrou_patient<'a, T>(m: &'a Mutex<T>, au_plus: Duration, montre: &dyn Bord) -> Option<MutexGuard<'a, T>> {
    let depart = montre.ecoule();
    loop {
        match m.try_lock() {
            Ok(g) => return Some(g),
            Err(TryLockError::Poisoned(g)) => return Some(g.into_inner()),
            Err(TryLockError::WouldBlock) if montre.ecoule().saturating_sub(depart) >= au_plus => {
                return None;
            }
            Err(TryLockError::WouldBlock) => sleep(ENTRE_DEUX),
        }
    }
}

/// Attend, `au_plus` ce temps mesuré à la `montre` du bord, que `encore` ne soit plus vrai.
///
/// Pas `Condvar::wait_timeout_while` : avec un verrou empoisonné, elle rend la main au premier
/// réveil, que `encore` soit vrai ou non.
pub(crate) fn attendre<'a, T>(
    signal: &Condvar,
    mut g: MutexGuard<'a, T>,
    au_plus: Duration,
    montre: &dyn Bord,
    mut encore: impl FnMut(&mut T) -> bool,
) -> MutexGuard<'a, T> {
    let depart = montre.ecoule();
    while encore(&mut g) {
        let reste = au_plus.saturating_sub(montre.ecoule().saturating_sub(depart));
        if reste.is_zero() {
            break;
        }
        g = signal
            .wait_timeout(g, reste)
            .unwrap_or_else(PoisonError::into_inner)
            .0;
    }
    g
}
