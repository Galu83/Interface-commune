//! Le disque et le PC imités.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use journal_commun_coeur::forme::{Heure, en_tete};
use journal_commun_coeur::nettoyage::DossierDuProfil;
use journal_commun_coeur::rapport::Windows;
use journal_commun_coeur::tenue::{Raccord, reprendre};

pub use super::fils::lancer;
use crate::bord::{Bord, Compte};
use crate::disque::{Disque, Lu, Ouvert};
use crate::journal::Journal;
use crate::partage::{File, attendre as attendre_au_plus, verrou};
use crate::plantage::{Fil, ce_fil};
use crate::plume::LignePrete;
use crate::reglages::ReglagesDuJournal;
use crate::relecture;

/// Le temps laissé à ce qui doit arriver, quelle que soit la vitesse du PC.
pub const LONGTEMPS: Duration = Duration::from_secs(120);
/// Les avances du temps arrêté au plus, pour une même attente.
const AVANCES_MAX: usize = 1000;

/// Une porte : qui arrive attend qu'elle s'ouvre, et on sait qu'il est là.
pub struct Porte {
    /// Ouverte, et le nombre de ceux arrivés depuis qu'elle est fermée.
    etat: Mutex<(bool, u32)>,
    change: Condvar,
    /// Un fil y a attendu `LONGTEMPS` en vain. Son échec, sur un fil que le journal rattrape
    /// (le fil « journal »), ne se voit pas : le banc le dit à la fin de l'essai.
    delaissee: AtomicBool,
}

impl Porte {
    pub fn ouverte() -> Self {
        Self {
            etat: Mutex::new((true, 0)),
            change: Condvar::new(),
            delaissee: AtomicBool::new(false),
        }
    }

    pub fn fermer(&self) {
        *self.etat.lock().unwrap() = (false, 0);
    }

    pub fn ouvrir(&self) {
        self.etat.lock().unwrap().0 = true;
        self.change.notify_all();
    }

    /// Arrive, et attend qu'elle s'ouvre : `LONGTEMPS` au plus, puis échoue en le disant.
    pub fn passer(&self) {
        let mut e = self.etat.lock().unwrap();
        e.1 += 1;
        self.change.notify_all();
        let (e, attente) = self.change.wait_timeout_while(e, LONGTEMPS, |e| !e.0).unwrap();
        // Le verrou rendu avant d'échouer : la porte sert encore aux autres fils.
        drop(e);
        if attente.timed_out() {
            self.delaissee.store(true, Ordering::SeqCst);
            panic!("la porte ne s'est jamais rouverte");
        }
    }

    /// Attend que quelqu'un soit arrivé.
    pub fn attendre(&self) {
        self.attendre_les(1);
    }

    /// Attend qu'ils soient tant à être arrivés.
    pub fn attendre_les(&self, combien: u32) {
        let e = self.etat.lock().unwrap();
        let (e, attente) = self
            .change
            .wait_timeout_while(e, LONGTEMPS, |e| e.1 < combien)
            .unwrap();
        drop(e);
        assert!(!attente.timed_out(), "personne n'est arrivé");
    }
}

/// Le PC imité : une heure fixe, un temps qu'on fait avancer.
pub struct Pc {
    secondes: AtomicU64,
    /// Le temps écoulé passe vraiment : une attente bornée finit d'elle-même. L'essai l'avance en
    /// plus, d'un coup, de ce qu'il veut (`avance`, en millisecondes) ; ou bien il l'arrête
    /// (`arrete`), et seul l'essai le fait avancer : une attente bornée ne finit alors qu'à son
    /// signal, jamais selon la vitesse du PC.
    depart: Instant,
    avance: AtomicU64,
    arrete: AtomicBool,
    /// Quand le temps a été arrêté ou avancé la dernière fois (millisecondes de vrai temps depuis
    /// `depart`) : arrêté et immobile depuis `LONGTEMPS`, l'essai est pris (`Pc::pris`).
    touche: AtomicU64,
    /// L'essai a été pris (`Pc::pris`) : le banc le dit à la fin de l'essai, même si l'échec est
    /// tombé sur un fil que le journal rattrape.
    pris: AtomicBool,
    /// Combien de fois le temps écoulé a été lu : qui le lit est en train d'attendre ou de
    /// compter, et l'essai peut l'attendre.
    lectures: Mutex<u64>,
    lu: Condvar,
    /// Devant l'heure : un essai y arrête qui la demande.
    pub heure: Porte,
    /// Devant les noms à cacher, qui peuvent se faire attendre.
    pub noms: Porte,
    /// Devant le plus lent.
    pub lents: Porte,
    pub compte: Mutex<Compte>,
    /// Demander les noms plante.
    pub noms_plantent: AtomicBool,
    /// Windows ne tire pas de hasard.
    pub sans_hasard: AtomicBool,
    /// Ce que le fil « journal » a dit de lui-même au crochet de plantage, vu à sa première
    /// demande de l'heure en secondes.
    pub fil_journal: Mutex<Option<Fil>>,
}

#[derive(Clone)]
pub struct BordImpose(pub Arc<Pc>);

impl Pc {
    /// Le temps vient d'être arrêté ou avancé.
    fn toucher(&self) {
        let ms = u64::try_from(self.depart.elapsed().as_millis()).unwrap();
        self.touche.store(ms, Ordering::SeqCst);
    }

    /// Le temps arrêté n'a ni avancé ni été arrêté de nouveau depuis `LONGTEMPS` : l'essai est
    /// pris dans une attente qui ne finira qu'avec une avance qui ne viendra plus. Qui lit l'heure
    /// échoue en le disant ; s'il échoue déjà (l'essai se déroule, et son journal s'arrête en
    /// mesurant `ARRET` à cette montre), le temps repart pour lui : l'arrêt finit à son terme,
    /// l'essai sort et dit pourquoi, au lieu d'attendre sans fin.
    fn pris(&self) -> bool {
        let touche = Duration::from_millis(self.touche.load(Ordering::SeqCst));
        if self.depart.elapsed().saturating_sub(touche) < LONGTEMPS {
            return false;
        }
        self.pris.store(true, Ordering::SeqCst);
        assert!(
            thread::panicking(),
            "le temps arrêté n'a pas bougé depuis {LONGTEMPS:?} : l'essai est pris"
        );
        true
    }
}

/// L'heure d'allumage du mode détaillé dans ces essais, et celle où démarre le PC imité (assez
/// loin de 1970 pour qu'un fichier y date de plusieurs mois).
pub const ALLUME: u64 = 1_000_000_000;

/// L'heure locale du PC imité.
pub fn heure_du_pc() -> Heure {
    Heure::new(2001, 2, 3, 4, 5, 6, 7).unwrap()
}

impl BordImpose {
    pub fn new() -> Self {
        Self(Arc::new(Pc {
            secondes: AtomicU64::new(ALLUME),
            depart: Instant::now(),
            avance: AtomicU64::new(0),
            arrete: AtomicBool::new(false),
            touche: AtomicU64::new(0),
            pris: AtomicBool::new(false),
            lectures: Mutex::new(0),
            lu: Condvar::new(),
            heure: Porte::ouverte(),
            noms: Porte::ouverte(),
            lents: Porte::ouverte(),
            compte: Mutex::new(Compte::Utilisateur),
            noms_plantent: AtomicBool::new(false),
            sans_hasard: AtomicBool::new(false),
            fil_journal: Mutex::new(None),
        }))
    }

    pub fn avancer(&self, minutes: u64) {
        self.avancer_de(Duration::from_secs(minutes * 60));
    }

    /// Avance le temps de ce qu'on veut ; l'heure, des secondes entières.
    pub fn avancer_de(&self, temps: Duration) {
        self.0.secondes.fetch_add(temps.as_secs(), Ordering::SeqCst);
        let ms = u64::try_from(temps.as_millis()).unwrap();
        self.0.avance.fetch_add(ms, Ordering::SeqCst);
        self.0.toucher();
    }

    /// Le temps ne passe plus que quand l'essai l'avance.
    pub fn arreter_le_temps(&self) {
        let ecoule = self.ecoule();
        self.0.toucher();
        self.0.arrete.store(true, Ordering::SeqCst);
        // Il reprend où il en était, sans sauter en arrière.
        let ms = u64::try_from(ecoule.as_millis()).unwrap();
        self.0.avance.store(ms, Ordering::SeqCst);
    }

    /// Combien de fois le temps écoulé a été lu.
    pub fn lectures(&self) -> u64 {
        *self.0.lectures.lock().unwrap()
    }

    /// Attend qu'il ait été lu tant de fois en tout.
    pub fn attendre_les_lectures(&self, combien: u64) {
        let n = self.0.lectures.lock().unwrap();
        let (n, attente) = self
            .0
            .lu
            .wait_timeout_while(n, LONGTEMPS, |n| *n < combien)
            .unwrap();
        drop(n);
        assert!(!attente.timed_out(), "le temps n'a pas été lu");
    }

    /// Avance le temps arrêté de `pas`, autant de fois qu'il le faut, jusqu'à ce que `fait` soit
    /// vrai : une attente qui a lu son départ après une avance attend la suivante, et l'essai n'a
    /// pas à savoir combien de fois l'heure est lue avant. Entre deux avances, il attend une
    /// lecture de plus (celle de qui se réveille, ou qui a fini) : un événement, jamais un délai.
    ///
    /// `fait` doit être devenu vrai **avant** la lecture qui suit : sinon, l'essai la voit, trouve
    /// `fait` encore faux, avance, et attend une lecture qui ne vient plus. Un fil qui doit finir se
    /// lance donc par [`BordImpose::lancer`], qui se dit fini, puis lit l'heure ; jamais
    /// `JoinHandle::is_finished`, vrai seulement un peu après sa dernière lecture.
    pub fn avancer_jusqu_a(&self, pas: Duration, quoi: &str, fait: impl Fn() -> bool) {
        for _ in 0..AVANCES_MAX {
            let lu = self.lectures();
            if fait() {
                return;
            }
            self.avancer_de(pas);
            self.attendre_les_lectures(lu + 1);
        }
        assert!(fait(), "jamais arrivé : {quoi}");
    }
}

impl Bord for BordImpose {
    fn heure(&self) -> Heure {
        self.0.heure.passer();
        heure_du_pc()
    }
    fn secondes(&self) -> u64 {
        if std::thread::current().name() == Some("journal") {
            self.0.fil_journal.lock().unwrap().get_or_insert(ce_fil());
        }
        self.0.secondes.load(Ordering::SeqCst)
    }
    fn ecoule(&self) -> Duration {
        let pc = &self.0;
        let avance = Duration::from_millis(pc.avance.load(Ordering::SeqCst));
        let temps = if pc.arrete.load(Ordering::SeqCst) && !pc.pris() {
            avance
        } else {
            pc.depart.elapsed() + avance
        };
        *pc.lectures.lock().unwrap() += 1;
        pc.lu.notify_all();
        temps
    }
    fn dossiers(&self) -> Vec<(PathBuf, DossierDuProfil)> {
        vec![(PathBuf::from(r"C:\Users\exemple"), DossierDuProfil::Profil)]
    }
    fn noms(&self) -> Vec<String> {
        self.0.noms.passer();
        let plante = self.0.noms_plantent.load(Ordering::SeqCst);
        assert!(!plante, "des noms qui plantent (voulu par l'essai)");
        vec!["Exemple".into(), "POSTE-INVENTE".into()]
    }
    fn noms_lents(&self) -> Vec<String> {
        self.0.lents.passer();
        vec!["Hélène Durand".into()]
    }
    fn compte(&self) -> Compte {
        *self.0.compte.lock().unwrap()
    }
    fn declarations(&self) -> Option<PathBuf> {
        None
    }
    fn windows(&self) -> Windows {
        Windows::Onze
    }
    fn hasard(&self) -> Option<[u8; 16]> {
        (!self.0.sans_hasard.load(Ordering::SeqCst)).then_some(*b"un sel d'essai !")
    }
}

/// Le contenu d'un fichier : qui l'a ouvert le garde, même renommé ou effacé.
type Contenu = Arc<Mutex<String>>;

/// Ce que le disque imité peut refuser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action {
    Ajouter,
    Renommer,
    Effacer,
    Declarer,
    Reprendre,
    /// Garder le sel.
    Sel,
}

/// Le disque imité.
pub struct DisqueImite {
    fichiers: Mutex<BTreeMap<String, Contenu>>,
    /// La date de chaque fichier daté (secondes, comme `Bord::secondes`) ; un fichier qui n'en a
    /// pas vient d'être écrit.
    dates: Mutex<BTreeMap<String, u64>>,
    /// Combien de fois il a changé : un essai attend un changement, jamais un délai.
    changements: Mutex<u64>,
    change: Condvar,
    refus: Mutex<BTreeSet<Action>>,
    pub sel: Mutex<Option<String>>,
    /// Un autre lancement crée ce sel juste avant celui de l'essai, après sa lecture.
    pub sel_d_un_autre: Mutex<Option<String>>,
    pub declaration: Mutex<Option<String>>,
    pub adopte: Mutex<bool>,
    /// Les fichiers qu'un autre programme tient : on ne peut pas les lire.
    pub tenus: Mutex<BTreeSet<&'static str>>,
    /// Devant chaque écriture : un disque qui traîne.
    pub porte: Porte,
    /// Les prochaines écritures qui plantent.
    pub plante: AtomicU32,
    /// Combien de fois on a voulu reprendre une fin abîmée.
    pub reprises: AtomicU32,
}

impl DisqueImite {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            fichiers: Mutex::default(),
            dates: Mutex::default(),
            changements: Mutex::default(),
            change: Condvar::new(),
            refus: Mutex::default(),
            sel: Mutex::default(),
            sel_d_un_autre: Mutex::default(),
            declaration: Mutex::default(),
            adopte: Mutex::default(),
            tenus: Mutex::default(),
            porte: Porte::ouverte(),
            plante: AtomicU32::new(0),
            reprises: AtomicU32::new(0),
        })
    }

    pub fn refuser(&self, action: Action) {
        self.refus.lock().unwrap().insert(action);
    }

    pub fn accepter(&self, action: Action) {
        self.refus.lock().unwrap().remove(&action);
    }

    fn essayer(&self, action: Action) -> io::Result<()> {
        if self.refus.lock().unwrap().contains(&action) {
            return Err(io::Error::new(ErrorKind::PermissionDenied, "refusé"));
        }
        Ok(())
    }

    pub fn poser(&self, nom: &str, texte: &str) {
        let contenu = Arc::new(Mutex::new(texte.to_string()));
        self.fichiers.lock().unwrap().insert(nom.to_string(), contenu);
        self.dates.lock().unwrap().remove(nom);
        self.changer();
    }

    /// Pose un fichier daté de ce moment (secondes).
    pub fn poser_date(&self, nom: &str, texte: &str, date: u64) {
        self.poser(nom, texte);
        self.dates.lock().unwrap().insert(nom.to_string(), date);
    }

    /// Le disque a changé : qui l'attend regarde de nouveau. Jamais un verrou du disque tenu ici.
    fn changer(&self) {
        *self.changements.lock().unwrap() += 1;
        self.change.notify_all();
    }

    /// Attend, à chaque changement du disque, que ce soit vrai.
    pub fn attendre(&self, quoi: &str, mut vrai: impl FnMut() -> bool) {
        let mut n = self.changements.lock().unwrap();
        while !vrai() {
            let (suite, attente) = self.change.wait_timeout(n, LONGTEMPS).unwrap();
            assert!(!attente.timed_out(), "jamais arrivé : {quoi}");
            n = suite;
        }
    }

    pub fn texte(&self, nom: &str) -> Option<String> {
        let f = self.fichiers.lock().unwrap().get(nom).cloned()?;
        let texte = f.lock().unwrap().clone();
        Some(texte)
    }

    pub fn noms(&self) -> Vec<String> {
        self.fichiers.lock().unwrap().keys().cloned().collect()
    }

    /// Tout ce qui est sur le disque, bout à bout.
    pub fn tout(&self) -> String {
        self.noms().iter().filter_map(|n| self.texte(n)).collect()
    }
}

struct OuvertImite {
    disque: Arc<DisqueImite>,
    contenu: Contenu,
}

/// Un exemplaire du disque imité, à donner au journal.
pub struct Le(pub Arc<DisqueImite>);

impl Disque for Le {
    fn lire(&self, nom: &str) -> Lu {
        if self.0.tenus.lock().unwrap().contains(nom) {
            return Lu::Illisible;
        }
        self.0.texte(nom).map_or(Lu::Absent, Lu::Texte)
    }

    fn ouvrir(&self, nom: &str) -> io::Result<Box<dyn Ouvert>> {
        let contenu = self.0.fichiers.lock().unwrap().get(nom).cloned();
        let contenu = contenu.ok_or_else(|| io::Error::new(ErrorKind::NotFound, "absent"))?;
        Ok(Box::new(OuvertImite {
            disque: Arc::clone(&self.0),
            contenu,
        }))
    }

    fn commencer(&self, nom: &str, logiciel: &'static str) -> io::Result<()> {
        self.0.essayer(Action::Ajouter)?;
        if self.0.texte(nom).is_none_or(|t| t.is_empty()) {
            self.0.poser(nom, &format!("{}\n", en_tete(logiciel)));
        }
        Ok(())
    }

    fn reprendre(&self, nom: &str, logiciel: &'static str) -> io::Result<()> {
        self.0.reprises.fetch_add(1, Ordering::SeqCst);
        self.0.essayer(Action::Reprendre)?;
        let f = self.0.fichiers.lock().unwrap().get(nom).cloned().unwrap();
        let mut texte = f.lock().unwrap();
        match reprendre(texte.as_bytes(), logiciel) {
            Raccord::Continuer => {}
            Raccord::Couper(taille) => texte.truncate(taille as usize),
            Raccord::Finir => texte.push('\n'),
        }
        drop(texte);
        self.0.changer();
        Ok(())
    }

    fn effacer(&self, nom: &str) -> io::Result<()> {
        self.0.essayer(Action::Effacer)?;
        self.0.fichiers.lock().unwrap().remove(nom);
        self.0.dates.lock().unwrap().remove(nom);
        self.0.changer();
        Ok(())
    }

    /// Comme un vrai disque : le fichier renommé garde sa date.
    fn renommer(&self, de: &str, vers: &str) -> io::Result<()> {
        self.0.essayer(Action::Renommer)?;
        let mut fichiers = self.0.fichiers.lock().unwrap();
        if let Some(f) = fichiers.remove(de) {
            fichiers.insert(vers.to_string(), f);
            let mut dates = self.0.dates.lock().unwrap();
            match dates.remove(de) {
                Some(date) => dates.insert(vers.to_string(), date),
                None => dates.remove(vers),
            };
        }
        drop(fichiers);
        self.0.changer();
        Ok(())
    }

    fn dater(&self, nom: &str, secondes: u64) -> io::Result<()> {
        self.0.dates.lock().unwrap().insert(nom.to_string(), secondes);
        Ok(())
    }

    /// Comme un vrai disque : une date à venir compte pour maintenant.
    fn depuis(&self, nom: &str, maintenant: u64) -> Option<Duration> {
        self.0.texte(nom)?;
        let date = self.0.dates.lock().unwrap().get(nom).copied();
        Some(Duration::from_secs(
            date.map_or(0, |d| maintenant.saturating_sub(d)),
        ))
    }

    fn lire_sel(&self) -> Lu {
        if self.0.tenus.lock().unwrap().contains("journal-sel") {
            return Lu::Illisible;
        }
        let sel = self.0.sel.lock().unwrap().clone();
        sel.map_or(Lu::Absent, Lu::Texte)
    }

    fn creer_sel(&self, texte: &str) -> io::Result<()> {
        self.0.essayer(Action::Sel)?;
        let mut sel = self.0.sel.lock().unwrap();
        if let Some(autre) = self.0.sel_d_un_autre.lock().unwrap().take() {
            *sel = Some(autre);
        }
        if sel.is_some() {
            return Err(io::Error::new(ErrorKind::AlreadyExists, "déjà là"));
        }
        *sel = Some(texte.to_string());
        drop(sel);
        self.0.changer();
        Ok(())
    }

    fn garder_sel(&self, texte: &str) -> io::Result<()> {
        self.0.essayer(Action::Sel)?;
        *self.0.sel.lock().unwrap() = Some(texte.to_string());
        self.0.changer();
        Ok(())
    }

    fn adopte(&self) -> bool {
        *self.0.adopte.lock().unwrap()
    }

    fn adopter(&self) -> io::Result<()> {
        *self.0.adopte.lock().unwrap() = true;
        Ok(())
    }

    fn lire_declaration(&self) -> Lu {
        let d = self.0.declaration.lock().unwrap().clone();
        d.map_or(Lu::Absent, Lu::Texte)
    }

    fn poser_declaration(&self, texte: &str) -> io::Result<()> {
        self.0.essayer(Action::Declarer)?;
        *self.0.declaration.lock().unwrap() = Some(texte.to_string());
        self.0.changer();
        Ok(())
    }

    fn retirer_declaration(&self) -> io::Result<()> {
        self.0.essayer(Action::Declarer)?;
        *self.0.declaration.lock().unwrap() = None;
        self.0.changer();
        Ok(())
    }

    fn chemin_du_journal(&self) -> Option<&str> {
        Some(r"C:\Exemple\essai.log")
    }
}

impl Ouvert for OuvertImite {
    fn taille(&self) -> io::Result<u64> {
        Ok(self.contenu.lock().unwrap().len() as u64)
    }

    fn bien_fini(&self) -> io::Result<bool> {
        let texte = self.contenu.lock().unwrap();
        Ok(texte.is_empty() || texte.ends_with('\n'))
    }

    fn ajouter(&mut self, ligne: &LignePrete) -> io::Result<()> {
        self.disque.porte.passer();
        let plante = &self.disque.plante;
        if plante.load(Ordering::SeqCst) > 0 {
            plante.fetch_sub(1, Ordering::SeqCst);
            panic!("un disque qui plante (voulu par l'essai)");
        }
        self.disque.essayer(Action::Ajouter)?;
        let ligne = std::str::from_utf8(ligne.octets()).unwrap();
        self.contenu.lock().unwrap().push_str(ligne);
        self.disque.changer();
        Ok(())
    }
}

/// Le nom du logiciel de ces essais, et la première ligne de son journal.
pub const LOGICIEL: &str = "Essai";
pub const EN_TETE: &str = "Journal de Essai, format 1\n";
/// Les noms de ses fichiers.
pub const JOURNAL: &str = "essai.log";
pub const COPIES: &[&str] = &["essai.log.1", "essai.log.2"];
pub const ANCIEN: &str = "essai.log-ancien";
pub const DETAILLE: &str = "essai.log-detaille";

/// Un banc d'essai : un disque, un PC, et les réglages d'un journal.
pub struct Banc {
    pub disque: Arc<DisqueImite>,
    pub bord: BordImpose,
}

impl Banc {
    pub fn new() -> Self {
        Self {
            disque: DisqueImite::new(),
            bord: BordImpose::new(),
        }
    }

    pub fn reglages(&self) -> ReglagesDuJournal {
        ReglagesDuJournal::new(LOGICIEL, "1.2.3", r"C:\Exemple", JOURNAL)
            .copies(COPIES)
            .declarer("essai", true)
            .bord(self.bord.clone())
    }

    pub fn ouvrir(&self) -> Journal {
        self.ouvrir_avec(self.reglages())
    }

    pub fn ouvrir_avec(&self, reglages: ReglagesDuJournal) -> Journal {
        Journal::monter(reglages, Arc::new(Le(Arc::clone(&self.disque)))).unwrap()
    }

    pub fn principal(&self) -> Journal {
        let j = self.ouvrir();
        j.devenir_principal();
        j
    }

    /// Pose un fichier qui date d'il y a ce temps, à l'heure du PC imité.
    pub fn poser_vieux(&self, nom: &str, texte: &str, age: Duration) {
        let date = self.bord.secondes().saturating_sub(age.as_secs());
        self.disque.poser_date(nom, texte, date);
    }

    /// Attend, à chaque changement du disque, que ce soit vrai.
    pub fn attendre(&self, quoi: &str, vrai: impl Fn(&Self) -> bool) {
        self.disque.attendre(quoi, || vrai(self));
    }

    pub fn declare(&self) -> Option<String> {
        self.disque.declaration.lock().unwrap().clone()
    }

    /// Les lignes qu'un rapport relirait.
    pub fn relues(&self) -> Vec<String> {
        let noms = self.reglages().accepter().unwrap();
        relecture::dernieres(&Le(Arc::clone(&self.disque)), &noms, LOGICIEL).unwrap()
    }

    /// Ce que disent les lignes d'un fichier, sans leur heure ; la première ligne à part.
    pub fn lignes(&self, nom: &str) -> Vec<String> {
        let texte = self.disque.texte(nom).unwrap_or(EN_TETE.into());
        let reste = texte.strip_prefix(EN_TETE).expect("la première ligne");
        reste.lines().map(|l| l.chars().skip(24).collect()).collect()
    }
}

/// À la fin de l'essai, ce qui a échoué sur un fil que le journal rattrape échoue ici.
impl Drop for Banc {
    fn drop(&mut self) {
        if thread::panicking() {
            return;
        }
        let pc = &self.bord.0;
        for (porte, nom) in [
            (&self.disque.porte, "du disque"),
            (&pc.heure, "de l'heure"),
            (&pc.noms, "des noms"),
            (&pc.lents, "des noms lents"),
        ] {
            let delaissee = porte.delaissee.load(Ordering::SeqCst);
            assert!(!delaissee, "un fil a attendu en vain à la porte {nom}");
        }
        let pris = pc.pris.load(Ordering::SeqCst);
        assert!(!pris, "le temps arrêté n'a pas bougé depuis {LONGTEMPS:?}");
    }
}

/// Attend que tout soit écrit. Mesuré à une vraie montre : `LONGTEMPS`, même si le temps du PC
/// imité est arrêté.
pub fn vider(j: &Journal) {
    let montre = BordImpose::new();
    assert!(
        j.partage().vider_selon(LONGTEMPS, &montre),
        "le journal ne se vide pas"
    );
}

/// Attend, chaque fois que le journal se calme (plus rien à faire, ou plus personne pour le faire),
/// que la file soit comme voulu. Mesuré à une vraie montre : `LONGTEMPS`, même si le temps du PC
/// imité est arrêté.
pub fn attendre_le_calme(j: &Journal, quoi: &str, vrai: impl Fn(&File) -> bool) {
    let partage = j.partage();
    let montre = BordImpose::new();
    let f = attendre_au_plus(&partage.calme, verrou(&partage.file), LONGTEMPS, &montre, |f| {
        !vrai(f)
    });
    assert!(vrai(&f), "jamais arrivé : {quoi}");
}

/// Attend que le fil « journal » ait fini.
pub fn attendre_la_fin(j: &Journal) {
    attendre_le_calme(j, "la fin du fil", |f| f.finie);
}
