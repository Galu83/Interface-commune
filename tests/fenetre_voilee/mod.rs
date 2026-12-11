//! Le montage des essais à vraie fenêtre de la sonde (`repos_sans_reveil`,
//! `fenetre_ouverte_sans_image`) : un logiciel inventé, sa fenêtre du volet voilée
//! (`volet::observer`) sur un fil inscrit à la sonde comme le fait `Horloge`, une écoute de
//! Windows comme celle de l'icône, et la sonde réglée pour passer toutes les 100 ms (5 s
//! d'ordinaire) et dire un fil bloqué après 1 s. Aucune icône n'est donnée à Windows.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::fenetres::{Demande, Demandes, Liens, Ouvert, canal, inscrire_le_fil_des_fenetres};
use interface_commune::sonde::{self, Delais};
use interface_commune::theme::Surface;
use interface_commune::volet::{ImageVue, observer, veiller};
use interface_commune::{
    Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, apparence, polices, systeme,
};

/// Le plus long qu'on attend un signe (fenêtre prête, volet ouvert, repos, ligne au journal) :
/// au-delà, l'essai échoue et dit ce qui manque.
pub const PLAFOND: Duration = Duration::from_secs(10);

/// Un endroit où un fil peut rester pris : tant qu'il est fermé, [`Barrage::passer`] ne rend pas
/// la main, comme un logiciel pris dans un verrou ou un pilote graphique dans l'échange des
/// tampons.
#[derive(Clone, Default)]
pub struct Barrage(Arc<(Mutex<bool>, Condvar)>);

impl Barrage {
    pub fn passer(&self) {
        let (ferme, signal) = &*self.0;
        let passe = ferme.lock().map(|b| signal.wait_while(b, |b| *b).is_ok());
        assert!(matches!(passe, Ok(true)), "verrou empoisonné");
    }

    fn mettre(&self, ferme: bool) {
        if let Ok(mut b) = self.0.0.lock() {
            *b = ferme;
        }
        self.0.1.notify_all();
    }
}

/// Le logiciel d'essai : son état, lu à chaque image du volet, passe le barrage.
struct Essai {
    identite: Identite,
    journal: Arc<Mutex<Vec<String>>>,
    barrage: Barrage,
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
    }
    fn action(&self, _: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> Communs {
        Communs::default()
    }
    fn changer(&self, _: &str, _: Valeur) {}
}

impl Logiciel for Essai {
    fn etat(&self) -> Etat {
        self.barrage.passer();
        Etat {
            genre: GenreEtat::Pret,
            titre: "Essai".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn quitter(&self) {}
    fn noter(&self, ligne: String) {
        if let Ok(mut j) = self.journal.lock() {
            j.push(ligne);
        }
    }
}

/// La fenêtre du volet préparée, sur son fil, et de quoi l'observer.
pub struct Montage {
    pub liens: Arc<Liens>,
    /// La fenêtre principale (celle du volet).
    pub fenetre: isize,
    demandes: Demandes,
    journal: Arc<Mutex<Vec<String>>>,
    vues: Arc<Mutex<Vec<ImageVue>>>,
    fin: mpsc::Receiver<()>,
    _ecoute: apparence::EcouteDeWindows,
}

impl Montage {
    /// Prépare la fenêtre du volet et attend qu'elle soit prête. L'état du logiciel passe
    /// `barrage` à chaque image du volet.
    pub fn lancer(barrage: Barrage) -> Montage {
        sonde::regler(Delais {
            pas: Duration::from_millis(100),
            blocage: Duration::from_secs(1),
        });
        let journal = Arc::new(Mutex::new(Vec::<String>::new()));
        let pour_la_sonde = journal.clone();
        sonde::brancher_le_journal(move |l| {
            if let Ok(mut j) = pour_la_sonde.lock() {
                j.push(l);
            }
        });
        let ecoute = apparence::ecouter_windows();
        let vues: Arc<Mutex<Vec<ImageVue>>> = Arc::default();
        let v2 = vues.clone();
        // Mode d'essai : rien n'est montré, le clavier reste où il est.
        observer(Some(Box::new(move |i| {
            if let Ok(mut v) = v2.lock() {
                v.push(i);
            }
        })));
        let liens = Arc::new(Liens::default());
        let (demandes, fin) = lancer_le_volet(&liens, &journal, barrage);
        let mut montage = Montage {
            liens,
            fenetre: 0,
            demandes,
            journal,
            vues,
            fin,
            _ecoute: ecoute,
        };
        let prete = |m: &Montage| m.liens.surface_prete.load(Ordering::Acquire);
        montage.attendre("la fenêtre principale préparée", || prete(&montage) != 0);
        montage.fenetre = prete(&montage);
        montage
    }

    /// Attend que `vu` soit vrai, au plus [`PLAFOND`] ; sinon l'essai échoue en disant quoi.
    pub fn attendre(&self, quoi: &str, vu: impl Fn() -> bool) {
        let debut = Instant::now();
        while !vu() {
            assert!(
                debut.elapsed() < PLAFOND,
                "{quoi} : pas vu en {} s ; journal : {:#?}",
                PLAFOND.as_secs(),
                self.tout_le_journal()
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    pub fn tout_le_journal(&self) -> Vec<String> {
        self.journal.lock().map(|j| j.clone()).unwrap_or_default()
    }

    /// Le nombre de lignes du journal qui contiennent `texte`.
    pub fn lignes(&self, texte: &str) -> usize {
        let j = self.tout_le_journal();
        j.iter().filter(|l| l.contains(texte)).count()
    }

    /// Un clic sur l'icône, pour le volet ; comme l'icône, la fenêtre prête est montrée tout de
    /// suite, encore invisible.
    pub fn cliquer(&self) {
        let ecran = systeme::ecran_autour(0, 0).map(|(e, _)| e);
        assert!(ecran.is_some(), "aucun écran");
        let e = ecran.unwrap_or_default();
        let envoi = self.demandes.send(Demande::Volet {
            icone: [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16],
            clic: Instant::now(),
        });
        assert!(envoi.is_ok(), "demande non envoyée");
        systeme::reveiller(self.fenetre);
    }

    /// Un clic ouvre le volet jusqu'au bout, puis il se ferme.
    pub fn ouvrir_et_fermer_le_volet(&self) {
        self.cliquer();
        self.attendre("le volet ouvert jusqu'au bout", || {
            self.vues
                .lock()
                .map(|v| v.iter().any(|i| i.surface == Surface::Volet && i.finie))
                .unwrap_or(false)
        });
        self.liens.fermer_la_fenetre();
        self.attendre("le volet fermé", || self.liens.ouvert() == Ouvert::Rien);
    }

    /// La sonde garde son but : `barrage` fermé, le fil des fenêtres que `declencher` fait
    /// travailler est dit bloqué ; le barrage rouvert, il est dit reparti.
    pub fn dit_bloque_puis_reparti(&self, barrage: &Barrage, declencher: impl Fn()) {
        barrage.mettre(true);
        declencher();
        self.attendre("le fil des fenêtres dit bloqué", || {
            self.lignes("« fenêtres » ne répond plus") >= 1
        });
        barrage.mettre(false);
        self.attendre("le fil des fenêtres dit reparti", || {
            self.lignes("« fenêtres » repart") >= 1
        });
    }

    /// Ferme le volet et sa boucle ; rend tout le journal, pris avant la fermeture.
    pub fn finir(&self) -> Vec<String> {
        self.liens.fermer_la_fenetre();
        let toutes = self.tout_le_journal();
        let _ = self.demandes.send(Demande::Quitter);
        let _ = self.fin.recv_timeout(Duration::from_secs(5));
        observer(None);
        toutes
    }
}

/// Lance le fil des fenêtres, inscrit à la sonde comme le fait `Horloge` : de quoi lui envoyer
/// des demandes, et le signal de sa fin.
fn lancer_le_volet(
    liens: &Arc<Liens>,
    journal: &Arc<Mutex<Vec<String>>>,
    barrage: Barrage,
) -> (Demandes, mpsc::Receiver<()>) {
    let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
        identite: Identite {
            nom: "Essai".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Une fenêtre voilée.".into(),
            icone: |t, _| vec![255; (t * t * 4) as usize],
            logo: None,
        },
        journal: journal.clone(),
        barrage,
    });
    let polices = polices::polices();
    assert!(polices.is_ok(), "polices de Windows absentes");
    let polices = polices.unwrap_or_default();
    let (demandes, reception) = canal();
    let (fini, fin) = mpsc::channel();
    let liens = liens.clone();
    std::thread::spawn(move || {
        let _surveille = inscrire_le_fil_des_fenetres(&liens);
        let r = veiller(logiciel, liens, polices, &reception, None);
        let _ = fini.send(());
        r.map(|_| ()).map_err(|e| e.0)
    });
    (demandes, fin)
}
