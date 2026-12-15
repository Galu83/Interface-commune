//! Le montage des essais à vraie fenêtre du volet (`repos_sans_reveil`,
//! `fenetre_ouverte_sans_image`, `volet_cache_au_repos`, `volet_apres_parametres`) : un logiciel
//! inventé, sa fenêtre du volet voilée
//! (`volet::observer`) sur un fil inscrit à la sonde comme le fait `Horloge`, une écoute de
//! Windows comme celle de l'icône, et la sonde réglée pour passer toutes les 100 ms (5 s
//! d'ordinaire) et dire un fil bloqué après 1 s. Aucune icône n'est donnée à Windows.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::fenetres::{Demande, Demandes, Liens, Ouvert, canal, inscrire_le_fil_des_fenetres};
use interface_commune::horloge::lancer_le_fil_des_fenetres;
use interface_commune::sonde::{self, Delais};
use interface_commune::theme::Surface;
use interface_commune::volet::{ImageVue, observer, veiller};
use interface_commune::{
    Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, apparence, polices, systeme,
};

/// Le plus long qu'on attend un signe (fenêtre prête, volet ouvert, repos, ligne au journal) :
/// au-delà, l'essai échoue et dit ce qui manque.
pub const PLAFOND: Duration = Duration::from_secs(10);

/// Ce que l'essai fait à chaque lecture de l'état du logiciel (à chaque image du volet).
type ALaLecture = Box<dyn Fn(&Liens) + Send + Sync>;

/// Le logiciel d'essai : son état, lu à chaque image du volet, appelle d'abord l'essai.
struct Essai {
    identite: Identite,
    journal: Arc<Mutex<Vec<String>>>,
    liens: Arc<Liens>,
    a_la_lecture: ALaLecture,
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
        (self.a_la_lecture)(&self.liens);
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
    pub demandes: Demandes,
    /// Les images vues depuis la dernière ouverture ([`Montage::ouvrir`]).
    pub vues: Arc<Mutex<Vec<ImageVue>>>,
    journal: Arc<Mutex<Vec<String>>>,
    fin: mpsc::Receiver<Result<(), String>>,
    _ecoute: apparence::EcouteDeWindows,
}

impl Montage {
    /// Prépare la fenêtre du volet et attend qu'elle soit prête. `a_la_lecture` est appelée à
    /// chaque lecture de l'état du logiciel, donc à chaque image du volet.
    pub fn lancer(a_la_lecture: impl Fn(&Liens) + Send + Sync + 'static) -> Montage {
        Montage::lancer_avec(false, a_la_lecture)
    }

    /// `supervisee` : le fil des fenêtres entier, comme dans un logiciel (perdue, la boucle est
    /// relancée) ; sinon la fenêtre principale seule, sans filet (une panique l'arrête).
    pub fn lancer_avec(supervisee: bool, a_la_lecture: impl Fn(&Liens) + Send + Sync + 'static) -> Montage {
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
        let (demandes, fin) = lancer_le_volet(supervisee, &liens, &journal, Box::new(a_la_lecture));
        let mut montage = Montage {
            liens,
            fenetre: 0,
            demandes,
            vues,
            journal,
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

    /// Un clic sur l'icône, gauche (le volet) ou droit (le petit menu) ; comme l'icône, la
    /// fenêtre prête est montrée tout de suite, encore invisible.
    pub fn cliquer(&self, surface: Surface) {
        let ecran = systeme::ecran_autour(0, 0).map(|(e, _)| e);
        assert!(ecran.is_some(), "aucun écran");
        let e = ecran.unwrap_or_default();
        let icone = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
        let clic = Instant::now();
        let envoi = self.demandes.send(match surface {
            Surface::Volet => Demande::Volet { icone, clic },
            Surface::Menu => Demande::Menu {
                icone,
                ancre: [icone[0], icone[1]],
                clic,
            },
        });
        assert!(envoi.is_ok(), "demande non envoyée");
        systeme::reveiller(self.fenetre);
    }

    /// Un clic ouvre la surface, jusqu'au bout de son animation.
    pub fn ouvrir(&self, surface: Surface) {
        if let Ok(mut v) = self.vues.lock() {
            v.clear();
        }
        self.cliquer(surface);
        self.attendre(&format!("{surface:?} ouvert jusqu'au bout"), || {
            self.vues
                .lock()
                .map(|v| v.iter().any(|i| i.surface == surface && i.finie))
                .unwrap_or(false)
        });
    }

    /// Ferme la surface montrée.
    pub fn fermer(&self) {
        self.liens.fermer_la_fenetre();
        self.attendre("la surface fermée", || self.liens.ouvert() == Ouvert::Rien);
    }

    /// Ferme le volet et sa boucle, qui doit rendre la main sans erreur ; rend tout le journal,
    /// pris avant la fermeture.
    pub fn finir(&self) -> Vec<String> {
        self.liens.fermer_la_fenetre();
        let toutes = self.tout_le_journal();
        drop(self.demandes.send(Demande::Quitter));
        let fin = self.fin.recv_timeout(PLAFOND);
        observer(None);
        assert!(matches!(fin, Ok(Ok(()))), "la boucle des fenêtres : {fin:?}");
        toutes
    }
}

/// Lance le fil des fenêtres, inscrit à la sonde comme le fait `Horloge` (ou le sien, supervisé) :
/// de quoi lui envoyer des demandes, et le signal de sa fin.
fn lancer_le_volet(
    supervisee: bool,
    liens: &Arc<Liens>,
    journal: &Arc<Mutex<Vec<String>>>,
    a_la_lecture: ALaLecture,
) -> (Demandes, mpsc::Receiver<Result<(), String>>) {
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
        liens: liens.clone(),
        a_la_lecture,
    });
    let polices = polices::polices();
    assert!(polices.is_ok(), "polices de Windows absentes");
    let polices = polices.unwrap_or_default();
    let (demandes, reception) = canal();
    let (fini, fin) = mpsc::channel();
    let liens = liens.clone();
    std::thread::spawn(move || {
        let r = if supervisee {
            lancer_le_fil_des_fenetres(logiciel, liens, reception, Box::new(|_| {})).and_then(|f| {
                f.join()
                    .ok()
                    .ok_or_else(|| "le fil des fenêtres a paniqué".into())
            })
        } else {
            let _surveille = inscrire_le_fil_des_fenetres(&liens);
            veiller(logiciel, liens, polices, &reception, None)
                .map(|_| ())
                .map_err(|e| e.0)
        };
        drop(fini.send(r));
    });
    (demandes, fin)
}
