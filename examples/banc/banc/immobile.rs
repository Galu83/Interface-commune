//! C-132 : une fenêtre ouverte et immobile ne dessine rien.

use std::time::Duration;

use super::{Banc, oui, secondes};
use crate::bord::{self, attendre, pause};

impl Banc {
    fn immobile(&self, quoi: &str) -> (bool, String) {
        let ouverte = match quoi {
            "volet" => {
                // Loin du volet, et plus touchée ensuite : pour l'appui court.
                let (x, y) = Self::loin_du_volet();
                let _ = bord::poser_la_souris(x, y);
                pause(500);
                bord::clic_icone(self.cachee, true);
                attendre(Duration::from_secs(4), || self.volet_vu()).map(|(f, _)| f)
            }
            "Paramètres" => self.ouvrir(&["--parametres"]),
            _ => self.ouvrir(&["--action", "lecture"]),
        };
        let Some(f) = ouverte else {
            return (false, format!("{quoi} : pas ouvert"));
        };
        pause(3000);
        let l0 = self.nouvelle_ligne();
        let p0 = self.cpu();
        let f0 = bord::fils(self.pid());
        std::thread::sleep(self.immobile);
        let f1 = bord::fils(self.pid());
        let l1 = self.nouvelle_ligne();
        let p1 = self.cpu();
        let gourmands = bord::fils_gourmands(&f0, &f1, 3);
        let encore = self.vue(f.h).is_some();
        let (court, dire_court) = if quoi == "volet" {
            self.appui_court()
        } else {
            (true, String::new())
        };
        self.tout_fermer();
        let memoire = l1.memoire as i64 - l0.memoire as i64;
        let ok = court && encore && l1.images == l0.images && memoire <= 100 && p1 - p0 < 0.5;
        (
            ok,
            format!(
                "{quoi} : images {}→{}, mémoire {memoire:+} Ko, processeur +{:.3} s (fils : {gourmands}), encore ouvert {}{}{dire_court}",
                l0.images,
                l1.images,
                p1 - p0,
                oui(encore),
                if dire_court.is_empty() { "" } else { ", " }
            ),
        )
    }

    fn loin_du_volet() -> (i32, i32) {
        let (l, h) = bord::ecran();
        (l / 4, h / 4)
    }

    /// Le volet ouvert et la souris immobile depuis longtemps (le filet « clic en dehors » est au
    /// pas du calme) : l'appui le plus court, dehors, sur une fenêtre qui ne prend pas le
    /// focus. Seul le filet peut alors fermer le volet.
    fn appui_court(&self) -> (bool, String) {
        let (x, y) = Self::loin_du_volet();
        let Some(cible) = bord::SansFocus::autour(x, y) else {
            return (false, "appui court : pas de fenêtre où appuyer".into());
        };
        pause(500);
        let avant = self.volet_vu().is_some();
        let envoye = bord::appui_court(x, y);
        let devant = bord::au_premier_plan() == cible.poignee();
        let ferme = attendre(Duration::from_secs(2), || self.volet_vu().is_none().then_some(()));
        let delai = ferme.map(|(_, d)| d.as_secs_f64());
        (
            avant && envoye && !devant && delai.is_some(),
            format!(
                "appui court dehors au calme : volet ouvert avant {}, focus laissé {}, fermé en {}",
                oui(avant),
                oui(!devant),
                secondes(delai)
            ),
        )
    }

    pub(super) fn c132(&mut self) {
        let (a, da) = self.immobile("Fenêtre de lecture");
        let (b, db) = self.immobile("Paramètres");
        let (c, dc) = self.immobile("volet");
        self.verdict(
            "C-132",
            a && b && c,
            &format!(
                "{} s immobiles chacun : {da} ; {db} ; {dc}",
                self.immobile.as_secs()
            ),
        );
    }
}
