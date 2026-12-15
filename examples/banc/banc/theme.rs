//! C-127 : le thème suit Windows.

use std::time::{Duration, Instant};

use super::{Banc, Juge, secondes};
use crate::bord::{self, Fenetre, Mesure, attendre, fait, pause};

const PERSONNALISER: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";
/// La teinte d'accent posée par le banc : R=0xC0, G=0x18, B=0x90.
const ACCENT: [u8; 3] = [0xC0, 0x18, 0x90];

/// Attend (`delai` au plus) que `change` soit vrai pour les points que `lire` rend ; rend le délai
/// en secondes, ou `None` si rien n'a changé. Des points pas lus ne sont pas « rien n'a changé ».
pub(super) fn suivre(
    delai: Duration,
    lire: impl Fn() -> Mesure<Vec<[u8; 3]>>,
    change: impl Fn(&[[u8; 3]]) -> bool,
) -> Mesure<Option<f64>> {
    let mut absente = None;
    let vu = attendre(delai, || match lire() {
        Ok(p) => change(&p).then_some(()),
        Err(raison) => {
            absente = Some(raison);
            None
        }
    });
    match (vu, absente) {
        (Some(((), d)), _) => Ok(Some(d.as_secs_f64())),
        (None, Some(raison)) => Err(raison),
        (None, None) => Ok(None),
    }
}

/// Annonce un changement de thème à toutes les fenêtres ; rend le temps de l'envoi, en secondes.
fn annoncer_le_theme() -> Mesure<f64> {
    let t = Instant::now();
    fait(bord::diffuser(Some("ImmersiveColorSet")), "l'annonce du thème")?;
    Ok(t.elapsed().as_secs_f64())
}

/// Écrit le thème des applications (1 : clair).
fn ecrire_le_theme(clair: u32) -> Mesure<()> {
    fait(
        bord::ecrire_dword(PERSONNALISER, "AppsUseLightTheme", clair),
        "le thème écrit au registre",
    )
}

impl Banc {
    /// Les points d'une fenêtre, sans son bord ni ce que `dessus` recouvre.
    pub(super) fn points_de(f: &Fenetre, dessus: Option<&Fenetre>) -> Mesure<Vec<[u8; 3]>> {
        let mut r = [f.rect[0] + 10, f.rect[1] + 10, f.rect[2] - 10, f.rect[3] - 10];
        if let Some(d) = dessus {
            let croise = d.rect[0] < r[2] && d.rect[2] > r[0] && d.rect[1] < r[3] && d.rect[3] > r[1];
            if croise {
                if d.rect[0] - r[0] > 60 {
                    r[2] = r[2].min(d.rect[0] - 1);
                } else {
                    r[3] = r[3].min(d.rect[1] - 1);
                }
            }
        }
        bord::points(r)
    }

    pub(super) fn c127(&mut self) {
        let juge = self.juger_le_theme();
        self.verdict("C-127", &juge);
    }

    fn juger_le_theme(&self) -> Juge {
        // Valeur absente du registre : Windows est en clair.
        let clair = bord::lire_dword(PERSONNALISER, "AppsUseLightTheme")?
            .unwrap_or(1)
            .min(1);
        let parametres = self.ouvrir(&["--parametres"]);
        bord::clic_icone(self.cachee, true);
        let volet = self.volet_avant(Duration::from_secs(4));
        pause(1200);
        let (Ok(p), Some(v)) = (parametres, volet) else {
            self.tout_fermer();
            return Ok((false, "le volet ou les Paramètres ne se sont pas ouverts".into()));
        };
        let pv = || Self::points_de(&v, None);
        let pp = || Self::points_de(&p, Some(&v));
        let (cv, cp) = (bord::clarte(&pv()?), bord::clarte(&pp()?));
        let loin = |avant: f64| move |pts: &[[u8; 3]]| (bord::clarte(pts) - avant).abs() > 50.0;
        // Le registre seul, sans message : suivi ou non en 2,5 s (un relevé toutes les 2 s le
        // suivrait).
        ecrire_le_theme(1 - clair)?;
        let seul = suivre(Duration::from_millis(2500), pv, loin(cv))?;
        let envoi = annoncer_le_theme()?;
        let theme_v = suivre(Duration::from_secs(3), pv, loin(cv))?.map(|d| d + envoi);
        let theme_p = suivre(Duration::from_secs(3), pp, loin(cp))?.map(|d| d + envoi);
        // L'accent : une teinte qu'aucun thème n'a, dans les deux valeurs que lit la bibliothèque.
        let (av, ap) = (bord::points_d_accent(&pv()?), bord::points_d_accent(&pp()?));
        let [r, g, b] = ACCENT;
        let dwm = bord::ecrire_dword(
            "Software\\Microsoft\\Windows\\DWM",
            "AccentColor",
            u32::from_le_bytes([r, g, b, 0xFF]),
        );
        let palette = bord::ecrire_octets(
            "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent",
            "AccentPalette",
            &[r, g, b, 0].repeat(8),
        );
        fait(dwm && palette, "l'accent écrit au registre")?;
        let envoi = annoncer_le_theme()?;
        let assez = |avant: usize| move |pts: &[[u8; 3]]| bord::points_d_accent(pts) >= avant + 10;
        let accent_v = suivre(Duration::from_secs(3), pv, assez(av))?.map(|d| d + envoi);
        let accent_p = suivre(Duration::from_secs(3), pp, assez(ap))?.map(|d| d + envoi);
        let (av2, ap2) = (bord::points_d_accent(&pv()?), bord::points_d_accent(&pp()?));
        self.tout_fermer();
        // Les fenêtres de winit du processus, montrées ou non : chacune reçoit les messages
        // diffusés par Windows.
        let de_winit = bord::fenetres(self.pid())?
            .iter()
            .filter(|f| f.classe == "Window Class")
            .count();
        let (g, im) = self.reveils_du_theme(clair)?;
        let gardees = self.compteurs.nouvelle_ligne()?.gardees;
        let vite = |d: Option<f64>| d.is_some_and(|d| d < 0.7);
        // Suivi sans message : permis seulement s'il est aussi immédiat (une écoute du registre).
        let sans_message_ok = seul.is_none_or(|d| d < 0.7);
        let accent_ok = vite(accent_p) && vite(accent_v);
        let ok =
            vite(theme_v) && vite(theme_p) && sans_message_ok && accent_ok && g == [0, 1, 1, 1, 0, 0, 0, 0];
        Ok((
            ok,
            format!(
                "clair→sombre : volet {}, Paramètres {} (clarté {cv:.0}/{cp:.0}) ; registre seul, sans message : \
                 volet suivi en {} ; accent : volet {} ({av}→{av2} points), Paramètres {} ({ap}→{ap2} points) ; \
                 tout fermé ({gardees} fenêtre(s) gardée(s), {de_winit} fenêtre(s) de winit), reveils gagnés : rien {}, thème {}/{}/{}, \
                 taille du pointeur {}/{}, WM_SETTINGCHANGE sans rapport {}/{} (images gagnées aux mêmes pas : \
                 {im:?})",
                secondes(theme_v),
                secondes(theme_p),
                secondes(seul),
                secondes(accent_v),
                secondes(accent_p),
                g[0],
                g[1],
                g[2],
                g[3],
                g[4],
                g[5],
                g[6],
                g[7]
            ),
        ))
    }

    /// Tout fermé : ce que gagne `reveils` à chaque pas : rien, le thème rendu à `clair`, le
    /// thème changé, le thème rendu, la taille du pointeur (deux fois), un `WM_SETTINGCHANGE`
    /// sans rapport (deux fois). Chaque pas doit être parti : la moitié n'attend aucun réveil.
    fn reveils_du_theme(&self, clair: u32) -> Mesure<([u64; 8], [u64; 8])> {
        pause(3000);
        self.compteurs.nouvelle_ligne()?;
        let l = self.compteurs.nouvelle_ligne()?;
        let (mut avant, mut images_avant) = (l.reveils, l.images);
        let mut gains = [0u64; 8];
        let mut images = [0u64; 8];
        for (i, gain) in gains.iter_mut().enumerate() {
            match i {
                1 | 3 => {
                    ecrire_le_theme(clair)?;
                    annoncer_le_theme()?;
                }
                2 => {
                    ecrire_le_theme(1 - clair)?;
                    annoncer_le_theme()?;
                }
                4 => {
                    fait(bord::taille_du_pointeur(3), "la taille du pointeur changée")?;
                }
                5 => {
                    fait(bord::taille_du_pointeur(1), "la taille du pointeur rendue")?;
                }
                6 | 7 => {
                    fait(bord::diffuser(Some("Environment")), "l'annonce sans rapport")?;
                }
                _ => {}
            }
            self.compteurs.nouvelle_ligne()?;
            let l = self.compteurs.nouvelle_ligne()?;
            *gain = l.reveils.saturating_sub(avant);
            images[i] = l.images.saturating_sub(images_avant);
            (avant, images_avant) = (l.reveils, l.images);
        }
        Ok((gains, images))
    }
}
