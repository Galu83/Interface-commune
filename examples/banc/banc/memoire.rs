//! C-131 : ouvrir et fermer sans cesse ne fait pas monter la mémoire.

use std::time::{Duration, Instant};

use super::compteurs::Ligne;
use super::{Banc, Juge};
use crate::bord::{self, Fenetre, Mesure, attendre, pause};

/// Ce qui a raté dans une suite d'ouvertures et de fermetures (C-131).
#[derive(Default)]
struct Ratees {
    ecarts: usize,
    ouvertures: usize,
    tardives: usize,
    fermetures: usize,
    lentes: usize,
    /// Pour chaque ouverture ratée : où, pourquoi, et quand la fenêtre est venue.
    causes: Vec<String>,
}

impl Ratees {
    fn ajouter(&mut self, o: &Ratees) {
        self.ecarts += o.ecarts;
        self.ouvertures += o.ouvertures;
        self.tardives += o.tardives;
        self.fermetures += o.fermetures;
        self.lentes += o.lentes;
        self.causes.extend(o.causes.iter().cloned());
    }
}

impl Banc {
    /// Ouvre puis ferme `n` fois ; compte les fenêtres changées et ce qui a raté. Une
    /// ouverture ratée est attendue encore 10 s (« tardive », puis fermée) et dit sa cause ;
    /// une fermeture qui ne se voit pas en 6 s est attendue encore 10 s (« lente »).
    fn ouvrir_fermer(&self, args: &[&str], n: usize, modele: &mut Option<Fenetre>) -> Mesure<Ratees> {
        let mut r = Ratees::default();
        for i in 1..=n {
            let avant = self.poignees()?;
            let depart = Instant::now();
            let f = match self.ouvrir(args) {
                Ok(f) => f,
                Err(cause) => {
                    r.ouvertures += 1;
                    let tardive = attendre(Duration::from_secs(10), || {
                        self.neuve(&avant, &std::cell::Cell::new(false))
                    });
                    let suite = match tardive {
                        Some((f, _)) => {
                            r.tardives += 1;
                            let venue = depart.elapsed().as_millis();
                            let _ = self.fermer_et_attendre(f.h);
                            format!("là {venue} ms après la demande")
                        }
                        None => "jamais venue".into(),
                    };
                    r.causes
                        .push(format!("{} n° {i} sur {n} : {cause}, {suite}", args.join(" ")));
                    continue;
                }
            };
            match modele {
                None => *modele = Some(f.clone()),
                Some(m) => {
                    let place = (0..4).all(|i| (f.rect[i] - m.rect[i]).abs() <= 2);
                    if !place || f.titre != m.titre || f.icone {
                        r.ecarts += 1;
                    }
                }
            }
            if !self.fermer_et_attendre(f.h) {
                r.fermetures += 1;
                if self.disparue_avant(f.h, Duration::from_secs(10)).is_some() {
                    r.lentes += 1;
                }
            }
        }
        Ok(r)
    }

    /// Un tour de C-131 : 50 « Bonjour » et 20 Paramètres, puis ce qui est resté ouvert,
    /// compté et fermé.
    fn tour(
        &self,
        bonjour: &mut Option<Fenetre>,
        parametres: &mut Option<Fenetre>,
    ) -> Mesure<(Ratees, usize)> {
        let mut r = self.ouvrir_fermer(&["--action", "fenetre"], 50, bonjour)?;
        r.ajouter(&self.ouvrir_fermer(&["--parametres"], 20, parametres)?);
        pause(1000);
        let restees = self.vues()?.len();
        self.tout_fermer();
        pause(1000);
        Ok((r, restees))
    }

    /// Ce que `demo` tient : ses compteurs, les classes de ses fenêtres, les noms de ses fils.
    fn releve(&self) -> Mesure<(Ligne, Vec<String>, Vec<String>)> {
        let l = self.compteurs.nouvelle_ligne()?;
        let fils = bord::fils(self.pid())?.into_iter().map(|f| f.nom).collect();
        Ok((l, bord::classes_des_fenetres(self.pid())?, fils))
    }

    /// Deux tours de 70 ouvertures. Le premier a le droit à une mise en place, une seule fois ;
    /// le second ne doit presque rien ajouter : une fuite par ouverture y ferait +70. Critère
    /// écrit après l'écart des passages 7, 9 et 10 (`docs/A-LA-MAIN.md`, C-131).
    pub(super) fn c131(&mut self) {
        let juge = self.juger_les_ouvertures();
        self.verdict("C-131", &juge);
    }

    fn juger_les_ouvertures(&self) -> Juge {
        const MEMOIRE: i64 = 1400;
        const MISE_EN_PLACE: i64 = 10;
        const ENSUITE: i64 = 3;
        let (mut bonjour, mut parametres) = (None, None);
        let mut r = self.ouvrir_fermer(&["--action", "fenetre"], 5, &mut bonjour)?;
        r.ajouter(&self.ouvrir_fermer(&["--parametres"], 1, &mut parametres)?);
        pause(1000);
        let debut = self.compteurs.lignes()?.len();
        let (l1, fenetres1, fils1) = self.releve()?;
        let (r1, restees1) = self.tour(&mut bonjour, &mut parametres)?;
        let (l2, fenetres2, fils2) = self.releve()?;
        let (r2, restees2) = self.tour(&mut bonjour, &mut parametres)?;
        let (l3, fenetres3, fils3) = self.releve()?;
        r.ajouter(&r1);
        r.ajouter(&r2);
        let restees = restees1 + restees2;
        let mut gardees = l3.gardees;
        for l in self.compteurs.lignes()?.into_iter().skip(debut) {
            gardees = gardees.max(l?.gardees);
        }
        let gain = |a: u64, b: u64| b as i64 - a as i64;
        let tient = |a: &Ligne, b: &Ligne, marge: i64| {
            gain(a.memoire, b.memoire) < MEMOIRE
                && gain(a.user, b.user) <= marge
                && gain(a.gdi, b.gdi) <= marge
                && gain(a.poignees, b.poignees) <= marge
        };
        let ok = gardees <= 4
            && tient(&l1, &l2, MISE_EN_PLACE)
            && tient(&l2, &l3, ENSUITE)
            && !bord::en_plus(&fils2, &fils3)
            && r.ecarts == 0
            && r.ouvertures == 0
            && r.fermetures == 0
            && restees == 0;
        let dire = |a: &Ligne, b: &Ligne| {
            format!(
                "mémoire privée {:+} Ko, USER {}→{}, GDI {}→{}, poignées {}→{}",
                gain(a.memoire, b.memoire),
                a.user,
                b.user,
                a.gdi,
                b.gdi,
                a.poignees,
                b.poignees
            )
        };
        Ok((
            ok,
            format!(
                "deux tours de 70 ouvertures (50 « Bonjour », 20 Paramètres), gardées ≤ {gardees} ; \
                 1er tour (+{MISE_EN_PLACE} au plus) : {}, fenêtres : {}, fils : {} ; \
                 2e tour (+{ENSUITE} au plus, aucun fil de plus) : {}, fenêtres : {}, fils : {} ; \
                 place, taille ou titre changés {} ; ouvertures ratées {} (dont venues ensuite : {}){}, \
                 fermetures ratées {} (dont faites après 6 s : {}), restées ouvertes {restees} ; \
                 volet montré sous son voile pendant {} ouverture(s)",
                dire(&l1, &l2),
                bord::differences(&fenetres1, &fenetres2),
                bord::differences(&fils1, &fils2),
                dire(&l2, &l3),
                bord::differences(&fenetres2, &fenetres3),
                bord::differences(&fils2, &fils3),
                r.ecarts,
                r.ouvertures,
                r.tardives,
                r.causes.iter().map(|c| format!(" [{c}]")).collect::<String>(),
                r.fermetures,
                r.lentes,
                self.volets_voiles.get()
            ),
        ))
    }
}
