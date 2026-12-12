//! Les essais du bord de la sonde : les vrais fils, le journal branché (C-110), la vraie boucle
//! de surveillance avec des délais courts (200 ms, jamais 15 s), le chien des créations, les
//! paniques. La décision elle-même est essayée dans le cœur, à fausse horloge.

use std::sync::{Condvar, LockResult, MutexGuard};
use std::time::Duration;

use super::chien::{SurveillanceDesFils, regler_le_seuil_de_creation};
use super::*;
use crate::bords::ignorer::ignorer;

mod repos;

/// Les essais qui touchent à l'état global (journal, fils inscrits, délais) se suivent, avec
/// des délais courts : la surveillance réelle n'est lancée qu'une fois pour le programme.
// ÉTAT GLOBAL (essais seulement) : un verrou qui fait passer ces essais l'un après l'autre.
static GLOBAL: Mutex<()> = Mutex::new(());

fn courts() {
    regler(Delais {
        pas: Duration::from_millis(50),
        blocage: Duration::from_millis(200),
    });
}

/// Un journal qui garde ses lignes et prévient à chacune : un essai attend la ligne voulue sans
/// regarder l'heure.
#[derive(Default)]
struct Journal {
    lignes: Mutex<Vec<String>>,
    nouvelle: Condvar,
}

impl Journal {
    fn lock(&self) -> LockResult<MutexGuard<'_, Vec<String>>> {
        self.lignes.lock()
    }
}

/// Un journal qui garde ses lignes, branché.
fn journal() -> Arc<Journal> {
    let journal: Arc<Journal> = Arc::default();
    let j = journal.clone();
    brancher_le_journal(move |l| {
        j.lignes.lock().unwrap().push(l);
        j.nouvelle.notify_all();
    });
    journal
}

fn debrancher() {
    *SORTIE.write().unwrap() = None;
}

fn tour(s: &mut SurveillanceDesFils, t: Instant, fils: &[Arc<Fil>]) -> Vec<String> {
    let mut v = Vec::new();
    s.tour(t, fils, &mut |l| v.push(l));
    v
}

/// Le relevé des vrais fils arrive au cœur : compteur, étape, boucle imbriquée. L'heure est
/// donnée à la main (`Instant` + écart) : aucune attente.
#[test]
fn la_surveillance_lit_les_vrais_fils() {
    let t0 = Instant::now();
    let sec = Duration::from_secs;
    let f = Fil::nouveau("icône", None);
    f.battre();
    f.poser("Shell_NotifyIcon");
    let fils = [f.clone()];
    let mut s = SurveillanceDesFils::new(sec(15));
    assert!(tour(&mut s, t0, &fils).is_empty());
    let avant = f.entrer("TrackPopupMenu", t0 + sec(2));
    assert_eq!(avant, None);
    assert_eq!(
        tour(&mut s, t0 + sec(20), &fils),
        [
            "Le fil « icône » ne répond plus depuis 20 s : dans « TrackPopupMenu » depuis 18 s, \
             dernière étape : Shell_NotifyIcon."
        ]
    );
    f.sortir(avant);
    assert_eq!(f.etat().imbriquee, None);
    f.battre();
    assert_eq!(
        tour(&mut s, t0 + sec(25), &fils),
        ["Le fil « icône » repart après 25 s de blocage."]
    );
}

/// Deux vrais fils : deux clés distinctes (leurs adresses), un seul est dit bloqué.
#[test]
fn deux_vrais_fils_un_seul_bloque() {
    let t0 = Instant::now();
    let a = Fil::nouveau("icône", None);
    let b = Fil::nouveau("fenêtres", None);
    let fils = [a.clone(), b.clone()];
    let mut s = SurveillanceDesFils::new(Duration::from_secs(15));
    let mut lignes = Vec::new();
    for i in 0..5u64 {
        a.battre();
        lignes.extend(tour(&mut s, t0 + Duration::from_secs(5 * i), &fils));
    }
    assert_eq!(
        lignes,
        ["Le fil « fenêtres » ne répond plus depuis 15 s : dernière étape : aucune."]
    );
}

/// C-110 : le journal branché reçoit les lignes de la sonde ; rebranché, seul le dernier les
/// reçoit ; débranché, les lignes sont perdues sans rien casser.
#[test]
fn le_journal_branche_recoit_les_lignes() {
    let _g = verrou(&GLOBAL);
    let premier = journal();
    clic("essai");
    let second = journal();
    noter("une ligne d'essai".into());
    debrancher();
    noter("perdue".into());
    let p = premier.lock().unwrap().clone();
    assert_eq!(p, ["Icône : clic essai reçu."], "ni heure ni fuseau");
    assert_eq!(*second.lock().unwrap(), ["une ligne d'essai"]);
}

/// La garde d'une boucle imbriquée écrit ses deux lignes et rend l'état ; un fil qui sort de
/// la surveillance ne laisse rien derrière lui.
#[test]
fn la_garde_ecrit_debut_et_fin_et_rend_l_etat() {
    let _g = verrou(&GLOBAL);
    courts();
    let lignes = journal();
    let inscription = inscrire("essai", None);
    etape("avant le menu");
    assert_eq!(etape_du_fil(), Some("avant le menu"));
    {
        let _g = imbriquee("menu d'essai");
        assert_eq!(
            inscription.fil.etat().imbriquee.map(|(n, _)| n),
            Some("menu d'essai")
        );
    }
    assert_eq!(inscription.fil.etat().imbriquee, None);
    assert_eq!(inscription.fil.etat().etape, "avant le menu");
    battement();
    assert_eq!(inscription.fil.battements.load(Ordering::Acquire), 1);
    let v = lignes.lock().unwrap().clone();
    assert!(
        v.iter()
            .any(|l| l == "Boucle imbriquée « menu d'essai » : début."),
        "{v:?}"
    );
    assert!(
        v.iter()
            .any(|l| l.starts_with("Boucle imbriquée « menu d'essai » : fin après ") && l.ends_with(" ms.")),
        "{v:?}"
    );
    let fil = inscription.fil.clone();
    drop(inscription);
    assert!(!FILS.lock().unwrap().iter().any(|f| Arc::ptr_eq(f, &fil)));
    assert_eq!(etape_du_fil(), None, "le fil n'est plus surveillé");
    debrancher();
}

/// Un réveil qui reste pris pour toujours (un verrou jamais rendu) n'empêche pas la
/// surveillance de dire le blocage d'un autre fil, et ne la fait jamais attendre.
#[test]
fn un_reveil_bloque_ne_bloque_pas_la_surveillance() {
    let t0 = Instant::now();
    let verrou: Arc<Mutex<()>> = Arc::default();
    let garde = verrou.lock().unwrap();
    let v2 = verrou.clone();
    let a = Fil::nouveau("fenêtres", Some(Box::new(move || drop(v2.lock()))));
    let b = Fil::nouveau("icône", None);
    b.battre();
    b.poser("attente d'un message");
    let fils = [a.clone(), b.clone()];
    let mut s = SurveillanceDesFils::new(Duration::from_secs(15));
    let mut lignes = Vec::new();
    let debut = Instant::now();
    for i in 0..5u64 {
        a.battre();
        s.tour_et_reveils(t0 + Duration::from_secs(5 * i), &fils, &mut |l| lignes.push(l));
    }
    assert!(
        debut.elapsed() < Duration::from_secs(5),
        "la surveillance a attendu"
    );
    assert_eq!(lignes.len(), 1, "{lignes:?}");
    assert!(lignes[0].contains("« icône »"), "{lignes:?}");
    drop(garde);
}

/// Attend qu'une ligne du journal, à partir du rang `depuis`, vérifie `f`, et rend son rang. Un
/// événement, pas une durée : la borne ne compte qu'en cas d'échec, si lent que soit le PC.
fn attendre_depuis(journal: &Journal, depuis: usize, f: &dyn Fn(&str) -> bool) -> Option<usize> {
    const BORNE: Duration = Duration::from_secs(60);
    let trouvee = |v: &Vec<String>| {
        v.iter()
            .enumerate()
            .skip(depuis)
            .find(|(_, l)| f(l))
            .map(|(i, _)| i)
    };
    let lignes = journal.lignes.lock().unwrap();
    let (lignes, _) = journal
        .nouvelle
        .wait_timeout_while(lignes, BORNE, |v| trouvee(v).is_none())
        .unwrap();
    trouvee(&lignes)
}

/// Comme [`attendre_depuis`], dans tout le journal.
fn attendre(journal: &Journal, f: &dyn Fn(&str) -> bool) -> bool {
    attendre_depuis(journal, 0, f).is_some()
}

/// La vraie boucle de surveillance, avec des délais courts : un fil inscrit qui ne bat plus
/// est dit une fois, puis dit reparti. (Seul essai qui lance la boucle réelle.)
///
/// Rien n'y dépend de la vitesse du PC : l'essai attend des lignes, pas des durées. Un fil d'essai
/// trop lent à poser son étape (plus que le délai de blocage) serait dit bloqué une première fois
/// sans elle, puis reparti à son battement : l'essai attend donc la ligne qui nomme l'étape, et
/// compte les lignes de blocage entre elle et la reprise qui la suit.
#[test]
fn la_boucle_reelle_dit_le_blocage_et_la_reprise() {
    let _g = verrou(&GLOBAL);
    courts();
    let lignes = journal();
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let fil = std::thread::spawn(move || {
        let _i = inscrire("fil d'essai", None);
        etape("étape d'essai");
        battement();
        // Bloqué : plus de battement, jusqu'au signal.
        ignorer(rx.recv(), "signal reçu ou canal fermé : le fil repart");
        // Reparti : il bat de nouveau, jusqu'à ce que l'essai ferme le canal.
        while !matches!(rx.try_recv(), Err(std::sync::mpsc::TryRecvError::Disconnected)) {
            battement();
            // Un pas pour ne pas occuper le processeur ; l'essai ne compte que jusqu'à la
            // première reprise, quel que soit ce pas.
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let bloque = attendre_depuis(&lignes, 0, &|l| {
        l.contains("« fil d'essai » ne répond plus") && l.contains("étape d'essai")
    });
    let Some(bloque) = bloque else {
        panic!("blocage jamais dit : {:?}", lignes.lock().unwrap());
    };
    tx.send(()).unwrap();
    let repart = attendre_depuis(&lignes, bloque, &|l| l.contains("« fil d'essai » repart"));
    drop(tx);
    fil.join().unwrap();
    let v = lignes.lock().unwrap().clone();
    let Some(repart) = repart else {
        panic!("reprise jamais dite : {v:?}");
    };
    let n = v[bloque..repart]
        .iter()
        .filter(|l| l.contains("« fil d'essai » ne répond plus"))
        .count();
    assert_eq!(n, 1, "dit une seule fois tant qu'il est bloqué : {v:?}");
    debrancher();
}

/// C-108, le vrai fil : une création qui ne finit pas est écrite au journal, puis sa fin aussi.
#[test]
fn le_chien_ecrit_la_creation_qui_dure() {
    let _g = verrou(&GLOBAL);
    let lignes = journal();
    regler_le_seuil_de_creation(Duration::from_millis(100));
    let c = creation("Fenêtre d'essai du chien");
    let dure = |l: &str| l.starts_with("Fenêtre « Fenêtre d'essai du chien » : sa création dure depuis");
    assert!(attendre(&lignes, &dure), "{:?}", lignes.lock().unwrap());
    drop(c);
    assert!(
        attendre(&lignes, &|l| l.contains("s'est enfin terminée")),
        "{:?}",
        lignes.lock().unwrap()
    );
    regler_le_seuil_de_creation(coeur::SEUIL_DE_CREATION);
    debrancher();
}

/// C-109 : une panique attrapée ; son lieu est gardé pour ce fil, court (sans le chemin du
/// PC), et lu une seule fois.
#[test]
fn lieu_de_la_panique_garde_pour_le_fil() {
    retenir_les_paniques();
    let r = std::thread::spawn(|| {
        ignorer(
            std::panic::catch_unwind(|| panic!("essai")),
            "la panique est voulue, seul son lieu compte",
        );
        (lieu_de_la_derniere_panique(), lieu_de_la_derniere_panique())
    })
    .join()
    .unwrap();
    assert!(
        r.0.as_deref().is_some_and(|l| l.starts_with("sonde/essais.rs:")),
        "{r:?}"
    );
    assert_eq!(r.1, None);
}
