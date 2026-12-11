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
    _fin: mpsc::Sender<()>,
}

impl FauxFil {
    /// Lance le faux fil, et attend qu'il soit inscrit et au repos.
    pub fn lancer() -> FauxFil {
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
        let (pret, est_pret) = mpsc::channel();
        let (fin, finir) = mpsc::channel::<()>();
        std::thread::spawn(move || {
            let _surveille = sonde::inscrire("fenêtres", None);
            sonde::etape(ETAPE);
            sonde::au_repos();
            let _ = pret.send(());
            let _ = finir.recv();
        });
        assert!(est_pret.recv().is_ok(), "le faux fil n'a pas démarré");
        assert_eq!(sonde::fil_au_repos("fenêtres"), Some(true));
        FauxFil { journal, _fin: fin }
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
