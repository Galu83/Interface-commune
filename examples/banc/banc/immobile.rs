//! C-132 : une fenêtre ouverte et immobile ne dessine rien.

use std::time::Duration;

use super::{Banc, Juge, oui, secondes};
use crate::bord::{self, fait, pause};

impl Banc {
    fn immobile(&self, quoi: &str) -> Juge {
        let ouverte = match quoi {
            "volet" => {
                // Loin du volet, et plus touchée ensuite : pour l'appui court.
                let (x, y) = Self::loin_du_volet();
                fait(bord::poser_la_souris(x, y), "la souris posée loin du volet")?;
                pause(500);
                bord::clic_icone(self.cachee, true);
                self.volet_avant(Duration::from_secs(4))
                    .ok_or_else(|| "pas vu en 4 s".to_string())
            }
            "Paramètres" => self.ouvrir(&["--parametres"]),
            _ => self.ouvrir(&["--action", "lecture"]),
        };
        let f = match ouverte {
            Ok(f) => f,
            Err(cause) => return Ok((false, format!("{quoi} : pas ouvert ({cause})"))),
        };
        pause(3000);
        let l0 = self.compteurs.nouvelle_ligne()?;
        let p0 = self.cpu()?;
        let f0 = bord::fils(self.pid())?;
        std::thread::sleep(self.immobile);
        let f1 = bord::fils(self.pid())?;
        let l1 = self.compteurs.nouvelle_ligne()?;
        let p1 = self.cpu()?;
        let gourmands = bord::fils_gourmands(&f0, &f1, 3);
        let encore = self.vue(f.h)?.is_some();
        let (court, dire_court) = if quoi == "volet" {
            self.appui_court()?
        } else {
            (true, String::new())
        };
        self.tout_fermer();
        let memoire = l1.memoire as i64 - l0.memoire as i64;
        let ok = court && encore && l1.images == l0.images && memoire <= 100 && p1 - p0 < 0.5;
        Ok((
            ok,
            format!(
                "{quoi} : images {}→{}, mémoire {memoire:+} Ko, processeur +{:.3} s (fils : {gourmands}), encore ouvert {}{}{dire_court}",
                l0.images,
                l1.images,
                p1 - p0,
                oui(encore),
                if dire_court.is_empty() { "" } else { ", " }
            ),
        ))
    }

    fn loin_du_volet() -> (i32, i32) {
        let (l, h) = bord::ecran();
        (l / 4, h / 4)
    }

    /// Le volet ouvert et la souris immobile depuis longtemps (le filet « clic en dehors » est au
    /// pas du calme) : l'appui le plus court, dehors, sur une fenêtre qui ne prend pas le
    /// focus. Seul le filet peut alors fermer le volet.
    fn appui_court(&self) -> Juge {
        let (x, y) = Self::loin_du_volet();
        let Some(cible) = bord::SansFocus::autour(x, y) else {
            return Ok((false, "appui court : pas de fenêtre où appuyer".into()));
        };
        pause(500);
        let avant = self.volet_vu()?.is_some();
        let envoye = bord::appui_court(x, y);
        let devant = bord::au_premier_plan() == cible.poignee();
        let ferme = self
            .volet
            .and_then(|v| self.disparue_avant(v, Duration::from_secs(2)));
        let delai = ferme.map(|d| d.as_secs_f64());
        Ok((
            avant && envoye && !devant && delai.is_some(),
            format!(
                "appui court dehors au calme : volet ouvert avant {}, focus laissé {}, fermé en {}",
                oui(avant),
                oui(!devant),
                secondes(delai)
            ),
        ))
    }

    pub(super) fn c132(&mut self) {
        // Une mesure absente d'un côté n'empêche pas de juger les deux autres.
        let un = |quoi: &str| {
            self.immobile(quoi).unwrap_or_else(|raison| {
                self.tout_fermer();
                (false, format!("{quoi} : mesure absente : {raison}"))
            })
        };
        let (a, da) = un("Fenêtre de lecture");
        let (b, db) = un("Paramètres");
        let (c, dc) = un("volet");
        let preuve = format!(
            "{} s immobiles chacun : {da} ; {db} ; {dc}",
            self.immobile.as_secs()
        );
        self.verdict("C-132", &Ok((a && b && c, preuve)));
    }
}
