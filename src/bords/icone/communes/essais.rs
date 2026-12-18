//! Les essais de l'aiguillage des gestes d'une icône vers le fil des fenêtres
//! ([`Aiguilleur`]) : le volet, le petit menu, les Paramètres, la fenêtre principale, le menu de
//! secours. Sans aucune fenêtre.

use super::super::decodage::BoutonSouris;
use super::*;
use crate::theme::Surface;

/// Les gestes des icônes d'une zone passent par les mécanismes communs, comme l'icône
/// unique : clic gauche, le volet contre l'icône ; un second clic le referme ; clic droit,
/// le petit menu au point du clic ; double-clic, les Paramètres (et le clic qui le suit ne
/// rouvre rien) ; la bulle revient au logiciel ; sans fenêtres modernes, le menu de
/// secours ; le fil des fenêtres parti, le secours pour de bon. Sans aucune fenêtre.
#[test]
fn gestes_par_les_mecanismes_communs() {
    use crate::fenetres::Ouvert;
    let (demandes, reception) = fenetres::canal();
    let liens = Arc::new(Liens::default());
    let mut a = Aiguilleur::new(liens.clone(), demandes);
    let t0 = Instant::now();
    let t = |ms: u64| t0 + Duration::from_millis(ms);
    let double = Duration::from_millis(500);
    assert_eq!(
        a.recevoir(&geste("souris", Message::Selection), t(0), double),
        SuiteDuGeste::Rien
    );
    assert!(matches!(
        reception.prendre(),
        Ok(Some(Demande::Volet {
            icone: [1490, 1040, 1514, 1072],
            ..
        }))
    ));
    // Le volet est montré : un second clic le referme, sans nouvelle demande.
    liens.mettre(Ouvert::Surface(Surface::Volet));
    assert_eq!(
        a.recevoir(&geste("souris", Message::Selection), t(1_000), double),
        SuiteDuGeste::Rien
    );
    assert!(liens.fermer.load(Ordering::Acquire));
    assert_eq!(reception.prendre(), Ok(None));
    liens.mettre(Ouvert::Rien);
    // Clic droit sur une autre icône : le petit menu au point du clic.
    a.recevoir(&geste("clavier", Message::MenuContextuel), t(2_000), double);
    assert!(matches!(
        reception.prendre(),
        Ok(Some(Demande::Menu {
            ancre: [1500, 1050],
            ..
        }))
    ));
    // Le survol et le clic du milieu ne comptent pas.
    assert_eq!(
        a.recevoir(
            &geste("souris", Message::Appui(BoutonSouris::Milieu)),
            t(2_100),
            double
        ),
        SuiteDuGeste::Rien
    );
    assert_eq!(reception.prendre(), Ok(None));
    // La bulle.
    assert_eq!(
        a.recevoir(&geste("souris", Message::Notification), t(2_200), double),
        SuiteDuGeste::Notification("souris".into())
    );
    // Double-clic : les Paramètres ; le NIN_SELECT qui suit ne rouvre pas le volet.
    a.recevoir(
        &geste("souris", Message::DoubleClic(BoutonSouris::Gauche)),
        t(3_000),
        double,
    );
    a.recevoir(
        &geste("souris", Message::Relache(BoutonSouris::Gauche)),
        t(3_050),
        double,
    );
    assert_eq!(reception.prendre(), Ok(Some(Demande::Parametres(None))));
    a.recevoir(&geste("souris", Message::Selection), t(3_060), double);
    assert_eq!(reception.prendre(), Ok(None));
}

/// Un geste d'essai sur une icône, toujours à la même place.
fn geste(icone: &str, message: Message) -> EvenementZone {
    EvenementZone {
        icone: icone.into(),
        message,
        ancre: [1500, 1050],
        rect: [1490, 1040, 1514, 1072],
    }
}

/// Sans fenêtres modernes, ou le fil des fenêtres parti : le menu de secours.
#[test]
fn gestes_vers_le_secours() {
    let (demandes, reception) = fenetres::canal();
    let liens = Arc::new(Liens::default());
    let mut a = Aiguilleur::new(liens.clone(), demandes);
    let t0 = Instant::now();
    let t = |ms: u64| t0 + Duration::from_millis(ms);
    let double = Duration::from_millis(500);
    // Sans fenêtres modernes : le menu de secours, au point du clic droit ou à l'icône.
    liens.egui_impossible.store(true, Ordering::Release);
    assert_eq!(
        a.recevoir(&geste("clavier", Message::MenuContextuel), t(5_000), double),
        SuiteDuGeste::Secours {
            icone: "clavier".into(),
            point: [1500, 1050]
        }
    );
    assert_eq!(
        a.recevoir(&geste("souris", Message::Selection), t(6_000), double),
        SuiteDuGeste::Secours {
            icone: "souris".into(),
            point: [1490, 1040]
        }
    );
    // Le fil des fenêtres parti : le secours, pour de bon.
    liens.egui_impossible.store(false, Ordering::Release);
    drop(reception);
    assert!(matches!(
        a.recevoir(&geste("souris", Message::Selection), t(8_000), double),
        SuiteDuGeste::Secours { .. }
    ));
    assert!(liens.egui_impossible.load(Ordering::Acquire));
}

/// Un logiciel d'essai, avec ou sans fenêtre principale ; il compte ses ouvertures.
struct AvecFenetre {
    identite: crate::Identite,
    principale: Option<crate::FenetrePrincipale>,
    ouvertures: std::sync::atomic::AtomicUsize,
    /// Les lignes de son journal.
    notes: std::sync::Mutex<Vec<String>>,
}

impl crate::Reglages for AvecFenetre {
    fn identite(&self) -> &crate::Identite {
        &self.identite
    }
    fn action(&self, _: &str) {}
    fn rechercher_mise_a_jour(&self) {}
    fn communs(&self) -> crate::Communs {
        crate::Communs::default()
    }
    fn changer(&self, _: &str, _: crate::Valeur) {}
}

impl Logiciel for AvecFenetre {
    fn etat(&self) -> crate::Etat {
        crate::Etat {
            genre: crate::GenreEtat::Pret,
            titre: "Exemple".into(),
            ligne: "Prêt".into(),
            detail: None,
        }
    }
    fn quitter(&self) {}
    fn noter(&self, ligne: String) {
        crate::bords::verrou::verrou(&self.notes).push(ligne);
    }
    fn fenetre_principale(&self) -> Option<crate::FenetrePrincipale> {
        self.principale
    }
    fn ouvrir_fenetre_principale(&self) {
        self.ouvertures.fetch_add(1, Ordering::AcqRel);
    }
}

fn avec_fenetre(principale: Option<crate::FenetrePrincipale>) -> Arc<AvecFenetre> {
    Arc::new(AvecFenetre {
        identite: crate::Identite {
            nom: "Exemple".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Essai.".into(),
            icone: |t, _| vec![255; (t * t * 4) as usize],
            logo: None,
        },
        principale,
        ouvertures: Default::default(),
        notes: Default::default(),
    })
}

/// Avec une fenêtre principale : le double-clic l'ouvre (le volet du premier clic se
/// ferme), pas les Paramètres ; le clic gauche ouvre le volet. Avec `clic_gauche` : le
/// clic gauche l'ouvre aussi. Sans : rien ne change (les Paramètres au double-clic).
#[test]
fn double_clic_la_fenetre_principale() {
    use crate::fenetres::Ouvert;
    let t0 = Instant::now();
    let t = |ms: u64| t0 + Duration::from_millis(ms);
    let double = Duration::from_millis(500);
    let geste = |message: Message| EvenementZone {
        icone: "principale".into(),
        message,
        ancre: [1500, 1050],
        rect: [1490, 1040, 1514, 1072],
    };
    let double_clic = |a: &mut Aiguilleur, debut: u64| {
        a.recevoir(
            &geste(Message::DoubleClic(BoutonSouris::Gauche)),
            t(debut),
            double,
        );
        a.recevoir(
            &geste(Message::Relache(BoutonSouris::Gauche)),
            t(debut + 50),
            double,
        );
        a.recevoir(&geste(Message::Selection), t(debut + 60), double);
    };

    // Fenêtre principale, clic gauche : le volet ; double-clic : la fenêtre principale.
    let l = avec_fenetre(Some(crate::FenetrePrincipale::default()));
    let (demandes, reception) = fenetres::canal();
    let liens = Arc::new(Liens::default());
    let mut a = Aiguilleur::new(liens.clone(), demandes).avec_logiciel(l.clone());
    a.recevoir(&geste(Message::Selection), t(0), double);
    assert!(matches!(reception.prendre(), Ok(Some(Demande::Volet { .. }))));
    liens.mettre(Ouvert::Surface(Surface::Volet));
    double_clic(&mut a, 150);
    assert_eq!(l.ouvertures.load(Ordering::Acquire), 1);
    assert!(liens.fermer.load(Ordering::Acquire));
    assert_eq!(reception.prendre(), Ok(None));

    // `clic_gauche` : le clic gauche ouvre la fenêtre principale, sans volet.
    let l = avec_fenetre(Some(crate::FenetrePrincipale { clic_gauche: true }));
    let (demandes, reception) = fenetres::canal();
    let mut a = Aiguilleur::new(Arc::new(Liens::default()), demandes).avec_logiciel(l.clone());
    a.recevoir(&geste(Message::Selection), t(0), double);
    assert_eq!(l.ouvertures.load(Ordering::Acquire), 1);
    assert_eq!(reception.prendre(), Ok(None));
    // Le clic droit garde le petit menu.
    a.recevoir(&geste(Message::MenuContextuel), t(2_000), double);
    assert!(matches!(reception.prendre(), Ok(Some(Demande::Menu { .. }))));

    // Sans fenêtre principale : le double-clic ouvre les Paramètres, comme avant.
    let l = avec_fenetre(None);
    let (demandes, reception) = fenetres::canal();
    let mut a = Aiguilleur::new(Arc::new(Liens::default()), demandes).avec_logiciel(l.clone());
    double_clic(&mut a, 0);
    assert_eq!(l.ouvertures.load(Ordering::Acquire), 0);
    assert_eq!(reception.prendre(), Ok(Some(Demande::Parametres(None))));
}

/// Régression (le volet ne s'ouvrait plus au clic gauche) : le volet noté ouvert, mais que
/// Windows ne montre pas, se rouvre au clic au lieu d'être « fermé » sans rien envoyer ; le
/// journal du logiciel le dit. Sans fenêtre connue, le clic ferme, et le journal le dit aussi.
#[test]
fn le_clic_sur_un_volet_que_windows_ne_montre_pas_le_rouvre_et_le_note() {
    use crate::fenetres::Ouvert;
    let t0 = Instant::now();
    let double = Duration::from_millis(500);
    let geste = EvenementZone {
        icone: "principale".into(),
        message: Message::Selection,
        ancre: [1500, 1050],
        rect: [1490, 1040, 1514, 1072],
    };
    let l = avec_fenetre(None);
    let (demandes, reception) = fenetres::canal();
    let liens = Arc::new(Liens::default());
    let mut a = Aiguilleur::new(liens.clone(), demandes).avec_logiciel(l.clone());
    let perdue: isize = 0x0BAD_F00C;
    assert!(
        !crate::systeme::fenetre_existe(perdue),
        "la poignée d'essai existe"
    );
    liens.surface_prete.store(perdue, Ordering::Release);
    liens.mettre(Ouvert::Surface(Surface::Volet));
    // Des clics espacés (pas de double-clic) : chacun envoie la demande.
    for n in 0..3_u64 {
        a.recevoir(&geste, t0 + Duration::from_secs(n), double);
        assert!(
            matches!(reception.prendre(), Ok(Some(Demande::Volet { .. }))),
            "clic {n}"
        );
        assert!(!liens.fermer.load(Ordering::Acquire), "fermeture à l'aveugle");
    }
    let notes = crate::bords::verrou::verrou(&l.notes).clone();
    assert_eq!(notes.len(), 3, "{notes:?}");
    assert!(
        notes.iter().all(|n| n.contains("Windows ne le montre pas")),
        "{notes:?}"
    );
    // Sans fenêtre connue : le clic ferme, noté.
    liens.surface_prete.store(0, Ordering::Release);
    a.recevoir(&geste, t0 + Duration::from_secs(10), double);
    assert!(liens.fermer.load(Ordering::Acquire));
    assert_eq!(reception.prendre(), Ok(None));
    let notes = crate::bords::verrou::verrou(&l.notes).clone();
    assert!(
        notes.last().is_some_and(|n| n.contains("fermeture demandée")),
        "{notes:?}"
    );
}
