//! Un fil des fenêtres pris exprès ([`Barrage`]), pour les essais de la sonde
//! (`repos_sans_reveil`, `fenetre_ouverte_sans_image`).

use std::sync::{Arc, Condvar, Mutex};

use crate::fenetre_voilee::Montage;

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

impl Montage {
    /// La sonde garde son but : `barrage` fermé, le fil des fenêtres que `declencher` fait
    /// travailler est dit bloqué ; le barrage rouvert, il est dit reparti. Rend le nombre de lignes
    /// qui l'ont dit bloqué ; celles d'avant (un démarrage lent) ne comptent pas.
    pub fn dit_bloque_puis_reparti(&self, barrage: &Barrage, declencher: impl Fn()) -> usize {
        let (bloque, reparti) = ("« fenêtres » ne répond plus", "« fenêtres » repart");
        let (bloques, repartis) = (self.lignes(bloque), self.lignes(reparti));
        barrage.mettre(true);
        declencher();
        self.attendre("le fil des fenêtres dit bloqué", || {
            self.lignes(bloque) > bloques
        });
        barrage.mettre(false);
        self.attendre("le fil des fenêtres dit reparti", || {
            self.lignes(reparti) > repartis
        });
        self.lignes(bloque) - bloques
    }
}
