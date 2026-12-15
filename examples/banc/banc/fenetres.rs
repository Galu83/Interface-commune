//! Les fenêtres de `demo` : celles qui se voient, celles qu'un second lancement ouvre, leur
//! fermeture.

use std::process::Command;
use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;

use super::Banc;
use crate::bord::{self, Fenetre, Mesure, attendre, pause};

/// Les fenêtres montrées parmi `toutes` celles de `demo`, sans sa fenêtre cachée ni celles
/// d'`au_repos`. Sans sa fenêtre cachée, `demo` est fini, ou mal lu : « plus rien de montré » ne
/// prouverait rien.
pub(super) fn montrees(toutes: Vec<Fenetre>, au_repos: &[isize]) -> Mesure<Vec<Fenetre>> {
    if !toutes.iter().any(|f| f.classe == bord::CLASSE_CACHEE) {
        return Err("fenêtres non lues (la fenêtre cachée de demo n'y est pas : il est fini ?)".into());
    }
    Ok(toutes
        .into_iter()
        .filter(|f| {
            f.montree && f.classe != bord::CLASSE_CACHEE && f.largeur() > 0 && !au_repos.contains(&f.h)
        })
        .collect())
}

impl Banc {
    /// Un second lancement de `demo` avec ces arguments (il les passe à l'instance en cours).
    pub(super) fn demander(&self, args: &[&str]) -> bool {
        Command::new(&self.exe)
            .args(args)
            .status()
            .is_ok_and(|s| s.success())
    }

    pub(super) fn vues(&self) -> Mesure<Vec<Fenetre>> {
        montrees(bord::fenetres(self.pid())?, &self.au_repos)
    }

    /// Les poignées des fenêtres montrées.
    pub(super) fn poignees(&self) -> Mesure<Vec<isize>> {
        Ok(self.vues()?.iter().map(|f| f.h).collect())
    }

    pub(super) fn vue(&self, h: isize) -> Mesure<Option<Fenetre>> {
        Ok(self.vues()?.into_iter().find(|f| f.h == h))
    }

    pub(super) fn volet_vu(&self) -> Mesure<Option<Fenetre>> {
        self.vue(self.volet.ok_or("la fenêtre du volet n'a jamais été vue")?)
    }

    /// Attend (au plus `delai`) que le volet se montre ; pas lu, il n'est pas vu.
    pub(super) fn volet_avant(&self, delai: Duration) -> Option<Fenetre> {
        attendre(delai, || self.volet_vu().ok().flatten()).map(|(f, _)| f)
    }

    /// Attend (au plus `delai`) que la fenêtre ne se montre plus ; pas lue, elle n'a pas disparu.
    pub(super) fn disparue_avant(&self, h: isize, delai: Duration) -> Option<Duration> {
        attendre(delai, || matches!(self.vue(h), Ok(None)).then_some(())).map(|((), d)| d)
    }

    pub(super) fn disparue(&self, h: isize) -> bool {
        self.disparue_avant(h, Duration::from_secs(6)).is_some()
    }

    /// Ce qui est montré de la fenêtre du volet : `V` le volet, `M` le petit menu, `-` rien.
    pub(super) fn surface(&self) -> Mesure<char> {
        Ok(match self.volet_vu()? {
            None => '-',
            Some(f) if (f.largeur(), f.hauteur()) == self.taille_volet => 'V',
            Some(_) => 'M',
        })
    }

    pub(super) fn tout_fermer(&self) {
        for f in self.vues().into_iter().flatten() {
            if Some(f.h) == self.volet {
                let _ = bord::premier_plan(f.h);
                bord::touche(VK_ESCAPE.0);
            } else {
                bord::fermer(f.h);
            }
        }
        let _ = attendre(Duration::from_secs(4), || {
            self.vues().is_ok_and(|v| v.is_empty()).then_some(())
        });
        pause(500);
    }

    /// La première fenêtre visible absente d'`avant`. La fenêtre du volet n'en est pas une tant
    /// que Windows la dit voilée : pour ouvrir une autre fenêtre, la bibliothèque la montre
    /// ainsi quelques millisecondes (`systeme::reveiller`), et rien n'apparaît à l'écran. Sans
    /// voile, elle compterait, et l'ouverture serait ratée.
    pub(super) fn neuve(&self, avant: &[isize], voile_vu: &std::cell::Cell<bool>) -> Option<Fenetre> {
        self.vues().ok()?.into_iter().find(|f| {
            let volet = Some(f.h) == self.volet && bord::voilee(f.h);
            if volet {
                voile_vu.set(true);
            }
            !volet && !avant.contains(&f.h)
        })
    }

    /// Lance `args`, attend la fenêtre neuve qui se montre (et sa place posée) ; sinon, dit ce
    /// qui a manqué.
    pub(super) fn ouvrir(&self, args: &[&str]) -> Mesure<Fenetre> {
        let avant = self.poignees()?;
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
        self.vue(f.h)?.ok_or_else(|| {
            let laquelle = if Some(f.h) == self.volet {
                "le volet, sans voile,"
            } else {
                "une fenêtre"
            };
            format!("{laquelle} vue à {} ms, plus visible 400 ms après", d.as_millis())
        })
    }

    pub(super) fn fermer_et_attendre(&self, h: isize) -> bool {
        bord::fermer(h);
        self.disparue(h)
    }
}
