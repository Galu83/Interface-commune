//! Les fenêtres de `demo` : celles qui se voient, celles qu'un second lancement ouvre, leur
//! fermeture.

use std::process::Command;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

use super::Banc;
use crate::bord::{self, Fenetre, attendre, pause};

impl Banc {
    /// Un second lancement de `demo` avec ces arguments (il les passe à l'instance en cours).
    pub(super) fn demander(&self, args: &[&str]) -> bool {
        Command::new(&self.exe)
            .args(args)
            .status()
            .is_ok_and(|s| s.success())
    }

    pub(super) fn vues(&self) -> Vec<Fenetre> {
        bord::fenetres(self.pid(), true)
            .into_iter()
            .filter(|f| f.classe != bord::CLASSE_CACHEE && f.largeur() > 0 && !self.au_repos.contains(&f.h))
            .collect()
    }

    pub(super) fn vue(&self, h: isize) -> Option<Fenetre> {
        self.vues().into_iter().find(|f| f.h == h)
    }

    pub(super) fn volet_vu(&self) -> Option<Fenetre> {
        self.vue(self.volet?)
    }

    pub(super) fn disparue(&self, h: isize) -> bool {
        attendre(Duration::from_secs(6), || self.vue(h).is_none().then_some(())).is_some()
    }

    /// Ce qui est montré de la fenêtre du volet : `V` le volet, `M` le petit menu, `-` rien.
    pub(super) fn surface(&self) -> char {
        match self.volet_vu() {
            None => '-',
            Some(f) if (f.largeur(), f.hauteur()) == self.taille_volet => 'V',
            Some(_) => 'M',
        }
    }

    pub(super) fn tout_fermer(&self) {
        for f in self.vues() {
            if Some(f.h) == self.volet {
                let _ = bord::premier_plan(f.h);
                bord::touche(VK_ESCAPE.0);
            } else {
                bord::fermer(f.h);
            }
        }
        let _ = attendre(Duration::from_secs(4), || self.vues().is_empty().then_some(()));
        pause(500);
    }

    /// La première fenêtre visible absente d'`avant`. La fenêtre du volet n'en est pas une tant
    /// que Windows la dit voilée : pour ouvrir une autre fenêtre, la bibliothèque la montre
    /// ainsi quelques millisecondes (`systeme::reveiller`), et rien n'apparaît à l'écran. Sans
    /// voile, elle compterait, et l'ouverture serait ratée.
    pub(super) fn neuve(&self, avant: &[isize], voile_vu: &std::cell::Cell<bool>) -> Option<Fenetre> {
        self.vues().into_iter().find(|f| {
            let volet = Some(f.h) == self.volet && bord::voilee(f.h);
            if volet {
                voile_vu.set(true);
            }
            !volet && !avant.contains(&f.h)
        })
    }

    /// Lance `args`, attend la fenêtre neuve qui se montre (et sa place posée) ; sinon, dit ce
    /// qui a manqué.
    pub(super) fn ouvrir_ou_dire(&self, args: &[&str]) -> Result<Fenetre, String> {
        let avant: Vec<isize> = self.vues().iter().map(|f| f.h).collect();
        if !self.demander(args) {
            return Err("le second lancement a fini en erreur".into());
        }
        let voile_vu = std::cell::Cell::new(false);
        let neuve = attendre(Duration::from_secs(6), || self.neuve(&avant, &voile_vu));
        if voile_vu.get() {
            self.volets_voiles.set(self.volets_voiles.get() + 1);
        }
        let Some((f, d)) = neuve else {
            return Err("aucune fenêtre en 6 s".into());
        };
        pause(400);
        self.vue(f.h).ok_or_else(|| {
            let laquelle = if Some(f.h) == self.volet {
                "le volet, sans voile,"
            } else {
                "une fenêtre"
            };
            format!("{laquelle} vue à {} ms, plus visible 400 ms après", d.as_millis())
        })
    }

    pub(super) fn ouvrir(&self, args: &[&str]) -> Option<Fenetre> {
        self.ouvrir_ou_dire(args).ok()
    }

    pub(super) fn fermer_et_attendre(&self, h: isize) -> bool {
        bord::fermer(h);
        self.disparue(h)
    }
}
