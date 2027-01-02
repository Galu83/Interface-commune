//! `Reglages::confirmation_finie`, là où l'interface publique ne peut pas atteindre avec une heure
//! inventée : un délai écoulé découvert par un nouveau changement à confirmer, et « Conserver »
//! arrivé trop tard. Hors de `dessin/`, qui ne lit jamais l'heure.

use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use super::Parametres;
use super::modele::{DUREE_CONSERVER, Instantane, Valeur};
use crate::{Communs, Identite, IssueConfirmation, Reglages};

/// Ce que le logiciel reçoit, dans l'ordre.
#[derive(Debug, PartialEq)]
enum Recu {
    Change(String, Valeur),
    Remis,
    Issue(IssueConfirmation),
}

const RENDUE: Recu = Recu::Issue(IssueConfirmation::Rendue);

struct Temoin {
    identite: Identite,
    recus: Mutex<Vec<Recu>>,
}

impl Temoin {
    fn new() -> Temoin {
        Temoin {
            identite: Identite {
                nom: "Démo".into(),
                version: "1.2.3".into(),
                licence: "MIT".into(),
                description: String::new(),
                icone: |t, _| vec![255; (t * t * 4) as usize],
                logo: None,
            },
            recus: Mutex::default(),
        }
    }

    fn noter(&self, r: Recu) {
        self.recus.lock().unwrap_or_else(PoisonError::into_inner).push(r);
    }

    /// Ce qui est arrivé depuis le dernier appel.
    fn recus(&self) -> Vec<Recu> {
        std::mem::take(&mut *self.recus.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl Reglages for Temoin {
    fn identite(&self) -> &Identite {
        &self.identite
    }
    fn action(&self, _: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> Communs {
        Communs::default()
    }
    fn changer(&self, cle: &str, valeur: Valeur) {
        self.noter(Recu::Change(cle.into(), valeur));
    }
    fn remettre(&self, _: &Instantane) {
        self.noter(Recu::Remis);
    }
    fn confirmation_finie(&self, issue: IssueConfirmation) {
        self.noter(Recu::Issue(issue));
    }
}

fn n(v: f64) -> Valeur {
    Valeur::Nombre(v)
}

fn change(cle: &str, v: f64) -> Recu {
    Recu::Change(cle.into(), n(v))
}

/// Des Paramètres avec une question ouverte à l'heure `t` (le réglage « mode », de 1 à 2).
fn ouverte(l: &Temoin, t: Instant) -> Parametres {
    let mut s = Parametres::new(l, None);
    s.changer_a_confirmer_a(l, "mode", "Mode", n(1.0), n(2.0), t);
    assert_eq!(l.recus(), [change("mode", 2.0)]);
    s
}

/// La question remplacée après son délai : le retour et `Rendue` d'abord, le nouveau
/// changement ensuite (pour un réglage, un groupe, un brouillon).
#[test]
fn question_remplacee_apres_le_delai() {
    let l = Temoin::new();
    let t = Instant::now();
    let tard = t + DUREE_CONSERVER;

    let mut s = ouverte(&l, t);
    s.changer_a_confirmer_a(&l, "souris", "Souris", n(5.0), n(6.0), tard);
    assert_eq!(l.recus(), [change("mode", 1.0), RENDUE, change("souris", 6.0)]);

    let mut s = ouverte(&l, t);
    let groupe = vec![("souris".into(), n(5.0), n(6.0))];
    s.changer_groupe_a_confirmer(&l, "Souris", groupe, tard);
    assert_eq!(l.recus(), [change("mode", 1.0), RENDUE, change("souris", 6.0)]);

    let mut s = ouverte(&l, t);
    s.brouillon_a_confirmer(&l, "Réglages", Instantane::new(1_u8), tard);
    assert_eq!(l.recus(), [change("mode", 1.0), RENDUE]);
    // La nouvelle question attend : sa propre issue viendra.
    s.revenir(&l);
    assert_eq!(l.recus(), [Recu::Remis, RENDUE]);
}

/// « Conserver » sans question, ou le délai déjà écoulé : jamais `Conservee`.
#[test]
fn conserver_trop_tard_n_annonce_rien() {
    let l = Temoin::new();
    let t = Instant::now();
    let mut s = Parametres::new(&l, None);
    s.conserver(&l, t);
    assert_eq!(l.recus(), []);
    let mut s = ouverte(&l, t);
    s.conserver(&l, t + DUREE_CONSERVER);
    assert_eq!(l.recus(), []);
    assert!(s.tic_a(&l, t + DUREE_CONSERVER));
    assert_eq!(l.recus(), [change("mode", 1.0), RENDUE]);
}

/// Un groupe dont les effets s'annulent : le logiciel a reçu des changements, aucune question
/// ne reste, il apprend `Rendue`. Un groupe qui ne change rien n'annonce rien.
#[test]
fn groupe_sans_effet_au_total() {
    let l = Temoin::new();
    let t = Instant::now();
    let mut s = Parametres::new(&l, None);
    s.changer_groupe_a_confirmer(&l, "Rien", vec![("x".into(), n(1.0), n(1.0))], t);
    assert_eq!(l.recus(), []);
    let aller_retour = vec![("x".into(), n(1.0), n(2.0)), ("x".into(), n(2.0), n(1.0))];
    s.changer_groupe_a_confirmer(&l, "Aller et retour", aller_retour, t);
    assert_eq!(l.recus(), [change("x", 2.0), change("x", 1.0), RENDUE]);
}
