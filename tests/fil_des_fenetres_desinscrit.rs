//! C-130 (docs/REPORT.md, § 4) : le fil des fenêtres de la bibliothèque **se désinscrit de la
//! sonde à sa sortie**, normale ou par une panique : un fil parti n'est jamais dit bloqué.
//!
//! Sans aucune fenêtre : les fenêtres modernes sont dites impossibles (`egui_impossible`), le fil
//! ne fait que passer chaque demande au menu de secours ; celui de l'essai panique à la demande.

#![cfg(windows)]

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use interface_commune::fenetres::{Demande, Demandes, Liens, canal};
use interface_commune::horloge::{Secours, lancer_le_fil_des_fenetres};
use interface_commune::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, sonde};

/// Un logiciel inventé, qui n'a rien à dire.
struct Essai(Identite);

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.0
    }
    fn action(&self, _: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> Communs {
        Communs::default()
    }
    fn changer(&self, _: &str, _: Valeur) {}
}

impl Logiciel for Essai {
    fn etat(&self) -> Etat {
        Etat {
            genre: GenreEtat::Pret,
            titre: "Essai".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn quitter(&self) {}
    fn noter(&self, _: String) {}
}

/// Lance le fil des fenêtres sans fenêtres modernes, et attend qu'il soit inscrit à la sonde.
fn lancer(secours: Secours) -> (Demandes, JoinHandle<()>) {
    let logiciel = Essai(Identite {
        nom: "Essai".into(),
        version: "0.0.0".into(),
        licence: "MIT".into(),
        description: "Un fil sans fenêtre.".into(),
        icone: |t, _| vec![255; (t * t * 4) as usize],
        logo: None,
    });
    let liens = Arc::new(Liens::default());
    liens.egui_impossible.store(true, Ordering::Release);
    let (demandes, reception) = canal();
    let fil = lancer_le_fil_des_fenetres(Arc::new(logiciel), liens, reception, secours);
    assert!(fil.is_ok(), "le fil des fenêtres n'a pas démarré");
    let debut = Instant::now();
    while sonde::fil_au_repos("fenêtres").is_none() {
        assert!(
            debut.elapsed() < Duration::from_secs(5),
            "le fil n'est pas inscrit"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    (demandes, fil.unwrap_or_else(|_| std::thread::spawn(|| {})))
}

#[test]
fn le_fil_des_fenetres_se_desinscrit_a_sa_sortie() {
    // La sortie normale.
    let (demandes, fil) = lancer(Box::new(|_| {}));
    demandes.send(Demande::Quitter).expect("envoi");
    fil.join().expect("une sortie normale");
    assert_eq!(
        sonde::fil_au_repos("fenêtres"),
        None,
        "encore inscrit, le fil fini"
    );

    // Une panique que la boucle n'attrape pas (le code du logiciel, au menu de secours).
    let (demandes, fil) = lancer(Box::new(|_| panic!("panique d'essai")));
    let clic = Demande::Volet {
        icone: [10, 10, 34, 34],
        clic: Instant::now(),
    };
    demandes.send(clic).expect("envoi");
    assert!(fil.join().is_err(), "le fil n'a pas paniqué");
    assert_eq!(
        sonde::fil_au_repos("fenêtres"),
        None,
        "encore inscrit après une panique"
    );
}
