//! L'icône et le volet : C-126, C-123 et C-130.

use std::time::Duration;

use windows::Win32::UI::Input::KeyboardAndMouse::VK_RETURN;

use super::{Banc, Juge, oui, secondes};
use crate::bord::{self, Mesure, attendre, fait, pause};

impl Banc {
    // --- C-126 : la boucle de l'icône au repos ---

    pub(super) fn c126(&mut self) {
        let juge = self.juger_le_repos();
        self.verdict("C-126", &juge);
        self.tout_fermer();
    }

    fn juger_le_repos(&mut self) -> Juge {
        let n = self.compteurs.notes()?.len();
        let l0 = self.compteurs.nouvelle_ligne()?;
        let p0 = self.cpu()?;
        std::thread::sleep(self.repos);
        let l1 = self.compteurs.nouvelle_ligne()?;
        let p1 = self.cpu()?;
        let bloque = self.compteurs.notes_depuis(n, "ne répond plus")?;
        let avant = self.poignees()?;
        let poste = bord::clic_icone(self.cachee, true);
        let vu = attendre(Duration::from_secs(5), || {
            self.vues().ok()?.into_iter().find(|f| !avant.contains(&f.h))
        });
        if let Some((f, _)) = &vu {
            pause(700);
            let f = self.vue(f.h)?.unwrap_or_else(|| f.clone());
            self.volet = Some(f.h);
            self.taille_volet = (f.largeur(), f.hauteur());
        }
        let delai = vu.as_ref().map(|(_, d)| d.as_secs_f64());
        let ok = l1.images == l0.images
            && l1.reveils == l0.reveils
            && bloque == 0
            && p1 - p0 < 0.1
            && delai.is_some_and(|d| d < 1.0);
        Ok((
            ok,
            format!(
                "repos {} s : images {}→{}, reveils {}→{}, processeur +{:.3} s, « ne répond plus » {bloque} ; \
                 clic posté {} : volet vu en {} (taille {}x{})",
                self.repos.as_secs(),
                l0.images,
                l1.images,
                l0.reveils,
                l1.reveils,
                p1 - p0,
                oui(poste),
                secondes(delai),
                self.taille_volet.0,
                self.taille_volet.1
            ),
        ))
    }

    // --- C-123 : le logiciel ouvre le volet sur une alerte ---

    /// Entrée dans le volet ; rend le nombre de notes `motif` venues ensuite.
    fn entree_dans_le_volet(&self, motif: &str) -> Mesure<usize> {
        if let Some(v) = self.volet {
            let _ = bord::premier_plan(v);
        }
        let n = self.compteurs.notes()?.len();
        fait(bord::touche(VK_RETURN.0), "Entrée dans le volet")?;
        pause(1500);
        self.compteurs.notes_depuis(n, motif)
    }

    /// Les points du volet (sans son bord), lus en mémoire ; `None` s'il n'est pas montré.
    fn image_du_volet(&self) -> Mesure<Option<Vec<[u8; 3]>>> {
        self.volet_vu()?.map(|f| Self::points_de(&f, None)).transpose()
    }

    pub(super) fn c123(&mut self) {
        let juge = self.juger_l_alerte();
        self.verdict("C-123", &juge);
    }

    fn juger_l_alerte(&self) -> Juge {
        self.demander(&["--action", "alerte"]);
        let ouvert = self.volet_avant(Duration::from_secs(4)).is_some();
        pause(900);
        let focus = self.volet.is_some_and(|v| bord::au_premier_plan() == v);
        let a1 = self.image_du_volet()?;
        // Volet ouvert, la même demande : il reste ouvert, sur l'alerte.
        // `demo` note chaque action reçue : sans cette note, « rien n'a changé » ne prouverait rien.
        let n = self.compteurs.notes()?.len();
        self.demander(&["--action", "alerte"]);
        pause(1500);
        let recue = self.compteurs.notes_depuis(n, "action alerte")? > 0;
        fait(recue, "la seconde demande (demo ne l'a pas reçue)")?;
        let a2 = self.image_du_volet()?;
        // Entrée annule l'alerte (le clavier ne confirme jamais) : le volet revient à ses briques.
        let confirmees = self.entree_dans_le_volet("action bureau")?;
        pause(600);
        let apres_entree = self.image_du_volet()?;
        self.tout_fermer();
        // Ouvert sur l'alerte, puis un clic ailleurs : caché, rien de confirmé.
        self.demander(&["--action", "alerte"]);
        // Ouvert ici, sinon « caché par le clic » serait vrai sans clic.
        let montre = self.volet_avant(Duration::from_secs(4)).is_some();
        fait(montre, "le volet rouvert avant le clic ailleurs")?;
        pause(900);
        let n1 = self.compteurs.notes()?.len();
        let (l, h) = bord::ecran();
        bord::cliquer(l / 4, h / 4);
        let cache = self
            .volet
            .and_then(|v| self.disparue_avant(v, Duration::from_secs(3)))
            .is_some();
        pause(1300);
        let rien_ailleurs = self.compteurs.notes_depuis(n1, "action ")? == 0;
        // Clic gauche sur l'icône : le volet sans alerte.
        bord::clic_icone(self.cachee, true);
        let rouvert = self.volet_avant(Duration::from_secs(4)).is_some();
        pause(900);
        // Sans lui, rien à quoi comparer : « différent de l'alerte » serait vrai à vide.
        let simple = self.image_du_volet()?;
        fait(simple.is_some(), "le volet simple lu (il n'est pas montré)")?;
        self.tout_fermer();
        let ecart = |x: &Option<Vec<[u8; 3]>>, y: &Option<Vec<[u8; 3]>>| match (x, y) {
            (Some(x), Some(y)) => bord::ecart(x, y),
            _ => 1.0,
        };
        // L'alerte : l'image ouverte par le logiciel diffère du volet simple ; elle reste la même
        // à la 2e demande ; Entrée la retire et le volet redevient le volet simple.
        let (meme, differe) = (ecart(&a1, &a2), ecart(&a1, &simple));
        let (retiree, revenu) = (ecart(&a1, &apres_entree), ecart(&apres_entree, &simple));
        let sur_l_alerte = differe > 0.02 && retiree > 0.02 && (apres_entree.is_none() || revenu < 0.01);
        let ok = ouvert && a2.is_some() && meme < 0.01 && sur_l_alerte && confirmees == 0;
        let ok = ok && cache && rien_ailleurs && rouvert;
        Ok((
            ok,
            format!(
                "ouvert sans clic {}, focus {} ; points changés : 2e demande {:.1} % (reste ouvert {}), \
                 contre le volet simple {:.1} %, après Entrée {:.1} % puis {:.1} % du volet simple ; \
                 « action bureau » {confirmees} ; clic ailleurs le cache {}, sans rien faire {} ; clic \
                 gauche l'ouvre {}",
                oui(ouvert),
                oui(focus),
                meme * 100.0,
                oui(a2.is_some()),
                differe * 100.0,
                retiree * 100.0,
                revenu * 100.0,
                oui(cache),
                oui(rien_ailleurs),
                oui(rouvert)
            ),
        ))
    }

    // --- C-130 : aucune demande d'ouverture perdue ---

    /// `n` clics alternés (gauche d'abord) : la suite des surfaces, les clics sans effet, les
    /// clics qui n'ont pas montré leur surface.
    fn clics(&self, n: usize) -> Mesure<(String, usize, usize)> {
        let mut suite = String::new();
        let (mut sans_effet, mut pas_la_sienne) = (0, 0);
        let mut avant = self.surface()?;
        for i in 0..n {
            let gauche = i % 2 == 0;
            bord::clic_icone(self.cachee, gauche);
            pause(900);
            let apres = self.surface()?;
            suite.push(apres);
            if apres == avant {
                sans_effet += 1;
            }
            let sienne = if gauche { 'V' } else { 'M' };
            if apres != sienne {
                pas_la_sienne += 1;
            }
            avant = apres;
        }
        Ok((suite, sans_effet, pas_la_sienne))
    }

    pub(super) fn c130(&mut self) {
        let juge = self.juger_les_clics();
        self.verdict("C-130", &juge);
    }

    fn juger_les_clics(&self) -> Juge {
        let n0 = self.compteurs.notes()?.len();
        let (suite, sans_effet, _) = self.clics(20)?;
        self.tout_fermer();
        let parametres = self.ouvrir(&["--parametres"]);
        let ferme = parametres.as_ref().is_ok_and(|p| self.fermer_et_attendre(p.h));
        pause(600);
        let (suite4, sans_effet4, pas_la_sienne4) = self.clics(4)?;
        self.tout_fermer();
        let bloque = self.compteurs.notes_depuis(n0, "ne répond plus")?;
        let pas_lues = self.compteurs.notes_depuis(n0, "pas lue")?;
        let ok = sans_effet == 0 && ferme && sans_effet4 == 0 && pas_la_sienne4 == 0 && bloque == 0;
        Ok((
            ok,
            format!(
                "20 clics alternés à 0,9 s : {suite} ({sans_effet} sans effet) ; Paramètres ouverts et fermés {} ; \
                 4 clics : {suite4} ({sans_effet4} sans effet, {pas_la_sienne4} pas sur sa surface) ; \
                 « pas lue » {pas_lues}, « ne répond plus » {bloque}",
                oui(ferme)
            ),
        ))
    }
}
