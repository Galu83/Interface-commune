//! Un faux fil des fenêtres, sans aucune fenêtre (`demande_pas_lue`, `demande_refusee`) : inscrit
//! à la sonde sous le nom « fenêtres » et au repos, il ne lit jamais ses demandes. La sonde passe
//! toutes les 100 ms et dit un fil bloqué après 500 ms.

use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::fenetres::Demande;
use interface_commune::sonde;

/// La dernière étape du faux fil, que le journal doit dire.
pub const ETAPE: &str = "volet : début de l'image";

/// Le faux fil des fenêtres ; il finit quand cette valeur est lâchée.
pub struct FauxFil {
    journal: Arc<Mutex<Vec<String>>>,
    /// Un tour de sa boucle demandé, puis fait ([`FauxFil::tour`]).
    tours: mpsc::Sender<()>,
    au_repos: mpsc::Receiver<()>,
}

impl FauxFil {
    /// Lance le faux fil, et attend qu'il soit inscrit et au repos. `reveil` : ce que la sonde
    /// appelle pour le réveiller.
    pub fn lancer(reveil: impl Fn() + Send + Sync + 'static) -> FauxFil {
        sonde::regler(sonde::Delais {
            pas: Duration::from_millis(100),
            blocage: Duration::from_millis(500),
        });
        let journal: Arc<Mutex<Vec<String>>> = Arc::default();
        let j = journal.clone();
        sonde::brancher_le_journal(move |l| {
            if let Ok(mut j) = j.lock() {
                j.push(l);
            }
        });
        let (pret, au_repos) = mpsc::channel();
        let (tours, demandes) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            let _surveille = sonde::inscrire("fenêtres", Some(Box::new(reveil)));
            sonde::etape(ETAPE);
            while demandes.recv().is_ok() {
                sonde::battement();
                sonde::au_repos();
                pret.send(()).unwrap_or(());
            }
        });
        let fil = FauxFil {
            journal,
            tours,
            au_repos,
        };
        fil.tour();
        fil
    }

    /// Le faux fil fait un tour de sa boucle, et retourne au repos.
    pub fn tour(&self) {
        assert!(self.tours.send(()).is_ok(), "le faux fil est fini");
        let fait = self.au_repos.recv_timeout(Duration::from_secs(10));
        assert!(fait.is_ok(), "le faux fil n'a pas fait son tour");
        assert_eq!(sonde::fil_au_repos("fenêtres"), Some(true));
    }

    /// Les lignes du journal qui contiennent `texte`.
    pub fn lignes(&self, texte: &str) -> Vec<String> {
        let j = self.journal.lock().map(|j| j.clone()).unwrap_or_default();
        j.into_iter().filter(|l| l.contains(texte)).collect()
    }
}

/// Un clic sur l'icône.
pub fn volet() -> Demande {
    Demande::Volet {
        icone: [10, 10, 34, 34],
        clic: Instant::now(),
    }
}
