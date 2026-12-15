//! Les fils des essais : chacun s'attend `LONGTEMPS` au plus, jamais sans fin.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::thread::{self, JoinHandle};

use super::outils::{BordImpose, LONGTEMPS};
use crate::bord::Bord;

/// Un fil de l'essai : son résultat s'attend `LONGTEMPS` au plus, et on sait s'il a fini.
pub struct FilDEssai<T> {
    resultat: Receiver<T>,
    fini: Arc<AtomicBool>,
    fil: JoinHandle<()>,
}

/// Ce que fait un fil de l'essai en finissant, même en plantant : il se dit fini, puis lit
/// l'heure s'il a une montre ; dans cet ordre, pour que qui attend la lecture le voie fini.
struct Fin {
    fini: Arc<AtomicBool>,
    montre: Option<BordImpose>,
}

impl Drop for Fin {
    fn drop(&mut self) {
        self.fini.store(true, Ordering::SeqCst);
        if let Some(montre) = &self.montre {
            montre.ecoule();
        }
    }
}

/// Lance un fil de l'essai.
pub fn lancer<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> FilDEssai<T> {
    FilDEssai::new(f, None)
}

impl BordImpose {
    /// Lance un fil de l'essai qui lit l'heure en finissant, même en plantant : l'essai qui
    /// avance le temps jusqu'à sa fin ([`BordImpose::avancer_jusqu_a`]) l'apprend sans délai.
    pub fn lancer<T: Send + 'static>(&self, f: impl FnOnce() -> T + Send + 'static) -> FilDEssai<T> {
        FilDEssai::new(f, Some(self.clone()))
    }
}

impl<T: Send + 'static> FilDEssai<T> {
    fn new(f: impl FnOnce() -> T + Send + 'static, montre: Option<BordImpose>) -> Self {
        let (envoi, resultat) = channel();
        let fini = Arc::new(AtomicBool::new(false));
        let fin = Fin {
            fini: Arc::clone(&fini),
            montre,
        };
        let fil = thread::spawn(move || {
            // Défaits à rebours : la fin dite d'abord, l'envoi fermé ensuite.
            let envoi = envoi;
            let _fin = fin;
            // L'essai qui n'attend plus ce résultat n'en a plus besoin.
            match envoi.send(f()) {
                Ok(()) | Err(_) => {}
            }
        });
        Self { resultat, fini, fil }
    }

    /// Il a fini, ou planté.
    pub fn fini(&self) -> bool {
        self.fini.load(Ordering::SeqCst)
    }

    /// Son résultat ; sa panique, s'il a planté ; un échec qui le dit, s'il n'a pas fini en
    /// `LONGTEMPS`.
    pub fn finir(self, quoi: &str) -> T {
        self.issue(quoi)
            .unwrap_or_else(|panique| std::panic::resume_unwind(panique))
    }

    /// Son résultat, ou sa panique ; un échec qui le dit, s'il n'a pas fini en `LONGTEMPS`.
    pub fn issue(self, quoi: &str) -> thread::Result<T> {
        match self.resultat.recv_timeout(LONGTEMPS) {
            Ok(r) => Ok(r),
            Err(RecvTimeoutError::Timeout) => panic!("jamais fini : {quoi}"),
            // Il a planté : il n'a plus qu'à finir de se dérouler.
            Err(RecvTimeoutError::Disconnected) => match self.fil.join() {
                Err(panique) => Err(panique),
                Ok(()) => panic!("{quoi} : fini sans rien rendre"),
            },
        }
    }
}
