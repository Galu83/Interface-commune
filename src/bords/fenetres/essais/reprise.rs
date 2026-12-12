//! A12-4 : la règle de reprise après une fenêtre perdue n'est écrite qu'une fois, dans le cœur
//! (`ic_coeur::gestes::secours::decider_la_reprise`), et les deux boucles la suivent : celle de
//! la bibliothèque (`boucle_des_fenetres`) et la supervision d'une boucle du logiciel
//! (`superviser_les_fenetres`). L'essai rejoue les mêmes pertes, à la même heure inventée, dans
//! le cœur seul puis dans chacune des deux boucles, et demande les mêmes décisions. Il ne
//! recopie pas la règle : il la demande au cœur. Changer la règle (par exemple quatre pertes au
//! lieu de la rafale) ne touche que le cœur, et cet essai vérifie que les deux boucles suivent.

use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use ic_coeur::gestes::secours::{EvenementPerte, Fin, Perte, Pertes, Reprise, decider_la_reprise};

use crate::bords::fenetres::boucle::{Ouvreur, boucle_des_fenetres};
use crate::bords::fenetres::canal::{Reception, canal};
use crate::bords::fenetres::faux_moteur::{Supervisee, Tour, volet};
use crate::bords::fenetres::liens::{Demande, Liens};

/// Une perte rejouée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cas {
    /// Une panique (attrapée par la boucle).
    Panique,
    /// Fermée par Windows.
    Fermee,
    /// Un échec passager à recréer.
    Echec,
}

/// Les pertes rejouées, à la seconde dite (depuis une origine inventée) : une rafale serrée de
/// paniques et de fermetures, un échec passager pendant la rafale, puis des pertes espacées.
/// Jamais un échec au premier tour : il arrête les deux boucles pour de bon, sans décision.
const PERTES: [(u64, Cas); 11] = [
    (0, Cas::Panique),
    (1, Cas::Fermee),
    (2, Cas::Panique),
    (3, Cas::Panique),
    (4, Cas::Echec),
    (5, Cas::Fermee),
    (6, Cas::Panique),
    (70, Cas::Panique),
    (71, Cas::Echec),
    (200, Cas::Fermee),
    (201, Cas::Panique),
];

fn cas(perte: &Perte) -> Cas {
    match perte {
        Perte::Panique(_) => Cas::Panique,
        Perte::Fermee => Cas::Fermee,
        Perte::Echec(_) => Cas::Echec,
    }
}

/// Ce qu'une boucle a décidé à chaque perte : la perte, le nombre compté, la reprise.
fn decisions(evenements: &[EvenementPerte]) -> Vec<(Cas, usize, Reprise)> {
    evenements
        .iter()
        .map(|e| (cas(&e.perte), e.nombre, e.reprise))
        .collect()
}

/// Ce que le cœur décide, seul, pour ces pertes.
fn selon_le_coeur() -> Vec<(Cas, usize, Reprise)> {
    let mut pertes = Pertes::<Duration>::default();
    PERTES
        .iter()
        .map(|&(seconde, c)| {
            let perte = match c {
                Cas::Panique => Perte::Panique("essai".into()),
                Cas::Fermee => Perte::Fermee,
                Cas::Echec => Perte::Echec("essai".into()),
            };
            let (n, reprise) = decider_la_reprise(&perte, &mut pertes, || Duration::from_secs(seconde));
            (c, n, reprise)
        })
        .collect()
}

/// La supervision d'une boucle du logiciel, sur le même script.
fn selon_la_supervision() -> Vec<(Cas, usize, Reprise)> {
    let mut script: Vec<(u64, Tour)> = PERTES
        .iter()
        .map(|&(seconde, c)| {
            let tour = match c {
                Cas::Panique => Tour::Panique,
                Cas::Fermee => Tour::Fermee,
                Cas::Echec => Tour::Erreur,
            };
            (seconde, tour)
        })
        .collect();
    script.push((1_000, Tour::Quitter));
    let mut s = Supervisee::new(&script);
    assert_eq!(s.superviser(), Fin::Quitter);
    decisions(&s.evenements)
}

/// La fenêtre du volet de la boucle de la bibliothèque, perdue selon le script : chaque
/// préparation prend la perte suivante, à son heure ; le script épuisé, le logiciel se ferme.
struct Rejouee {
    script: VecDeque<(u64, Cas)>,
    heure: Arc<AtomicU64>,
    evenements: Vec<EvenementPerte>,
    secours: usize,
}

impl Ouvreur for Rejouee {
    fn surface(
        &mut self,
        _: &Reception,
        premiere: Option<Demande>,
    ) -> Result<Option<Demande>, (String, Option<Demande>)> {
        let Some((seconde, c)) = self.script.pop_front() else {
            return Ok(Some(Demande::Quitter));
        };
        self.heure.store(seconde, Ordering::Release);
        match c {
            Cas::Panique => panic!("contexte OpenGL perdu (essai)"),
            Cas::Fermee => Ok(None),
            Cas::Echec => Err(("OpenGL indisponible (essai)".into(), premiere)),
        }
    }

    fn parametres(&mut self, _: Option<String>) -> Result<(), String> {
        Ok(())
    }

    fn secours(&mut self, _: &Demande) {
        self.secours += 1;
    }

    fn noter(&mut self, _: String) {}

    fn perdue(&mut self, e: &EvenementPerte) {
        self.evenements.push(e.clone());
    }
}

/// La boucle de la bibliothèque, sur le même script ; rend aussi le nombre de menus de secours.
fn selon_la_boucle() -> (Vec<(Cas, usize, Reprise)>, usize) {
    let liens = Liens::default();
    let (envoi, reception) = canal();
    // Un clic en attente pour chaque tour : la boucle en pause attend le suivant.
    for _ in 0..=PERTES.len() {
        assert!(envoi.send(volet()).is_ok(), "demande perdue");
    }
    let heure = Arc::new(AtomicU64::new(0));
    let mut rejouee = Rejouee {
        script: PERTES.iter().copied().collect(),
        heure: heure.clone(),
        evenements: Vec::new(),
        secours: 0,
    };
    let depart = Instant::now();
    boucle_des_fenetres(&liens, &mut rejouee, &reception, move || {
        depart + Duration::from_secs(heure.load(Ordering::Acquire))
    });
    (decisions(&rejouee.evenements), rejouee.secours)
}

/// Les deux boucles prennent, perte après perte, la décision du cœur ; la boucle de la
/// bibliothèque fait ce qu'elle dit (le menu de secours pour chaque clic en cours quand la
/// recréation attend le clic suivant).
#[test]
fn les_deux_boucles_suivent_la_decision_du_coeur() {
    let coeur = selon_le_coeur();
    assert_eq!(coeur.len(), PERTES.len());
    assert_eq!(selon_la_supervision(), coeur, "supervision");
    let (boucle, secours) = selon_la_boucle();
    assert_eq!(boucle, coeur, "boucle de la bibliothèque");
    // Chaque panique ou échec arrive avec un clic en cours : au clic suivant, il reçoit le
    // menu de secours ; tout de suite, il est refait sans secours.
    let attendus = coeur
        .iter()
        .filter(|(c, _, r)| *c != Cas::Fermee && *r == Reprise::AuClicSuivant)
        .count();
    assert_eq!(secours, attendus);
}
