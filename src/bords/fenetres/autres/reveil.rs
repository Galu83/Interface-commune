//! Le réveil de la fenêtre principale, qui dessine les autres : le contexte egui de la boucle, la
//! demande d'une image, tout de suite ou plus tard.

use egui::ViewportId;

use super::AutresFenetres;
use crate::bords::fenetres::surveillance::FIL_DES_FENETRES;
use crate::bords::sonde::attendre_le_fil;
use crate::bords::verrou::verrou;

impl AutresFenetres {
    /// Le contexte egui de la boucle (fixé par la bibliothèque) : une ouverture ou une
    /// fermeture la réveille.
    pub fn lier(&self, ctx: Option<egui::Context>) {
        *verrou(&self.contexte) = ctx;
        // Les fenêtres demandées avant que la boucle soit prête s'ouvrent maintenant.
        self.reveiller();
    }

    /// La fenêtre principale de la boucle (0 : aucune), fixée par le volet.
    pub(crate) fn racine(&self, h: isize) {
        self.racine.store(h, std::sync::atomic::Ordering::Release);
    }

    /// Réveille la fenêtre principale, pour qu'elle ouvre, ferme ou redessine. Cachée au repos,
    /// elle ne répond pas à une simple demande de dessin venue d'un autre fil : elle est
    /// montrée voilée (rien n'apparaît), dessine, puis se recache.
    ///
    /// Pendant un réveil de Windows (`bords::reprise`), elle n'est pas montrée : le réveil
    /// est remis à plus tard.
    pub(crate) fn reveiller(&self) {
        // Du travail attend le fil des fenêtres : si ce réveil se perd, la sonde le refait par une
        // image (C-132 : une fenêtre ouverte, elle ne demande sinon qu'un signe de vie).
        attendre_le_fil(FIL_DES_FENETRES);
        // Le verrou rendu avant d'appeler egui (C-133).
        let contexte = verrou(&self.contexte).clone();
        if let Some(c) = contexte {
            c.request_repaint_of(ViewportId::ROOT);
        }
        if let Some(d) = crate::bords::reprise::attente_avant_dessin() {
            self.reveiller_dans(d);
            return;
        }
        #[cfg(windows)]
        crate::systeme::reveiller(self.racine.load(std::sync::atomic::Ordering::Acquire));
    }

    /// Redessine les fenêtres (l'état du logiciel a changé).
    pub fn redessiner(&self) {
        self.reveiller();
    }

    /// Réveille la fenêtre principale dans `d`, **par [`AutresFenetres::reveiller`]** et pas
    /// par une minuterie de repeinture d'egui.
    ///
    /// Une fenêtre ne peut être créée que dans une image que winit fait dans son
    /// contexte (un message de la fenêtre) ; eframe peint les fenêtres cachées hors de ce
    /// contexte (minuterie, toutes les 100 ms) : une création tentée là ne trouve pas la
    /// boucle de winit, eframe rend la main sans dessiner et egui panique (« the user callback
    /// was never called »). Le réveil de `reveiller` passe par un message de la fenêtre : il
    /// est dans le bon contexte. Un seul réveil programmé à la fois (le plus proche) : s'il
    /// reste quelque chose à attendre, l'image qu'il provoque en reprogramme un.
    pub(crate) fn reveiller_dans(&self, d: std::time::Duration) {
        self.reveiller_dans_par(d, |travail| {
            crate::bords::lanceur::lancer("reveil-des-fenetres", travail).is_some()
        });
    }

    /// [`AutresFenetres::reveiller_dans`], avec le lanceur donné, qui rend vrai si le fil est
    /// parti (les essais le font échouer). Un fil qui n'a pas pu partir (lancement refusé, déjà
    /// noté) ne garde pas l'heure : sinon, tout réveil plus lointain serait pris pour déjà
    /// programmé, et perdu sans trace.
    pub(super) fn reveiller_dans_par(
        &self,
        d: std::time::Duration,
        lancer: impl FnOnce(Box<dyn FnOnce() + Send>) -> bool,
    ) {
        let heure = std::time::Instant::now() + d;
        {
            let mut a = verrou(&self.reveil_a);
            if a.is_some_and(|t| t <= heure) {
                return;
            }
            *a = Some(heure);
        }
        let moi = self.clone();
        let parti = lancer(Box::new(move || {
            std::thread::sleep(d);
            moi.oublier(heure);
            #[cfg(test)]
            moi.reveils.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
            moi.reveiller();
        }));
        if !parti {
            self.oublier(heure);
        }
    }

    /// Rend la place à un autre réveil, si `heure` est encore celle qui est programmée.
    fn oublier(&self, heure: std::time::Instant) {
        let mut a = verrou(&self.reveil_a);
        if *a == Some(heure) {
            *a = None;
        }
    }
}
