//! C-130 : après les Paramètres ouverts puis fermés, chaque clic sur l'icône ouvre encore le
//! volet ou le petit menu, et une demande pour la surface déjà montrée n'est plus ignorée en
//! silence.
//!
//! Le défaut vu sur un PC (après des heures de marche et un écran retiré puis remis pendant la
//! nuit) : le petit menu s'ouvre, un double-clic ouvre les Paramètres, ils sont fermés ; puis
//! plus aucun clic n'ouvre rien, sans un mot au journal. Ici, la même suite : le petit menu, un
//! premier clic (le volet) suivi des Paramètres (le double-clic), les Paramètres fermés, puis des
//! clics gauche et droit en alternance ; chacun doit ouvrir sa surface, et le journal ne doit dire
//! ni demande pas lue ni ouverture annulée. En fenêtre voilée, cette suite ne reproduit pas le
//! défaut (il demande une vraie fenêtre montrée) : l'essai garde le chemin, et vérifie la ligne
//! du journal d'une demande pour la surface déjà montrée (avant C-130 : aucune).
//!
//! Le fil des fenêtres est inscrit à la sonde comme le fait `Horloge`. Rien n'est vu : la
//! fenêtre est voilée (`volet::observer`), les Paramètres restent cachés
//! (`autres_fenetres::garder_cachees`) et aucune icône n'est donnée à Windows. Un seul essai dans
//! ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::expect_used)]

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::fenetres::{Demande, Liens, Ouvert, canal, inscrire_le_fil_des_fenetres};
use interface_commune::theme::Surface;
use interface_commune::volet::{ImageVue, observer, veiller};
use interface_commune::{
    Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, apparence, parametres, polices, sonde,
    systeme,
};

/// Le plus long qu'on attend un signe (fenêtre prête, surface ouverte, ligne au journal) :
/// au-delà, l'essai échoue et dit ce qui manque.
const PLAFOND: Duration = Duration::from_secs(10);

fn icone(t: u32, _: bool) -> Vec<u8> {
    vec![255; (t * t * 4) as usize]
}

struct Essai {
    identite: Identite,
    journal: Arc<Mutex<Vec<String>>>,
}

impl Reglages for Essai {
    fn identite(&self) -> &Identite {
        &self.identite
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
    fn noter(&self, ligne: String) {
        if let Ok(mut j) = self.journal.lock() {
            j.push(ligne);
        }
    }
}

fn attendre(vu: impl Fn() -> bool) -> bool {
    let debut = Instant::now();
    while !vu() {
        if debut.elapsed() >= PLAFOND {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    true
}

#[test]
fn chaque_clic_ouvre_apres_les_parametres() {
    let _ecoute = apparence::ecouter_windows();
    let vues: Arc<Mutex<Vec<ImageVue>>> = Arc::default();
    let v2 = vues.clone();
    observer(Some(Box::new(move |i| {
        if let Ok(mut v) = v2.lock() {
            v.push(i);
        }
    })));
    garder_cachees(true);
    let journal = Arc::new(Mutex::new(Vec::<String>::new()));
    let j2 = journal.clone();
    sonde::brancher_le_journal(move |l| {
        if let Ok(mut j) = j2.lock() {
            j.push(l);
        }
    });
    let liens = Arc::new(Liens::default());
    let (demandes, reception) = canal();
    let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
        identite: Identite {
            nom: "Essai".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Les clics après les Paramètres.".into(),
            icone,
            logo: None,
        },
        journal: journal.clone(),
    });
    let polices = polices::polices().expect("polices");
    let (fini, fin) = mpsc::channel();
    let (l2, li2) = (logiciel.clone(), liens.clone());
    let fil = std::thread::spawn(move || {
        let _surveille = inscrire_le_fil_des_fenetres(&li2);
        let r = veiller(l2, li2, polices, &reception, None);
        let _ = fini.send(());
        r.map(|_| ()).map_err(|e| e.0)
    });
    assert!(
        attendre(|| liens.surface_prete.load(Ordering::Acquire) != 0),
        "la fenêtre du volet n'est pas prête"
    );
    let fenetre = liens.surface_prete.load(Ordering::Acquire);
    let e = systeme::ecran_autour(0, 0).expect("un écran").0;
    let icone_px = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
    let demande = |s: Surface| match s {
        Surface::Volet => Demande::Volet {
            icone: icone_px,
            clic: Instant::now(),
        },
        Surface::Menu => Demande::Menu {
            icone: icone_px,
            ancre: [icone_px[0], icone_px[1]],
            clic: Instant::now(),
        },
    };
    // Un clic comme celui de l'icône : la demande, puis la fenêtre prête réveillée.
    let cliquer = |s: Surface| {
        demandes.send(demande(s)).expect("envoi");
        systeme::reveiller(fenetre);
    };
    let nb = || vues.lock().map(|v| v.len()).unwrap_or(0);
    let finie = |s: Surface, apres: usize| {
        vues.lock()
            .map(|v| v.iter().skip(apres).any(|i| i.surface == s && i.finie))
            .unwrap_or(false)
    };
    let lignes = || journal.lock().map(|j| j.clone()).unwrap_or_default();
    let fermer = || {
        liens.fermer_la_fenetre();
        assert!(attendre(|| liens.ouvert() == Ouvert::Rien), "pas refermé");
        // Plus que l'anti-rebond : le clic suivant n'est pas pris pour celui qui a fermé.
        std::thread::sleep(Duration::from_millis(500));
    };

    // Le petit menu.
    let n = nb();
    cliquer(Surface::Menu);
    assert!(
        attendre(|| finie(Surface::Menu, n)),
        "le petit menu ne s'ouvre pas"
    );
    fermer();

    // Le double-clic : le volet (premier clic), puis les Paramètres, fermés ensuite.
    cliquer(Surface::Volet);
    std::thread::sleep(Duration::from_millis(300));
    liens.montrer_page(&demandes, None);
    assert!(
        attendre(|| !liens.autres.cles().is_empty()),
        "les Paramètres ne s'ouvrent pas"
    );
    std::thread::sleep(Duration::from_secs(1));
    liens.autres.fermer(parametres::CLE_FENETRE);
    assert!(
        attendre(|| liens.autres.cles().is_empty()),
        "les Paramètres ne se ferment pas"
    );
    assert!(
        attendre(|| liens.ouvert() == Ouvert::Rien && systeme::vue_reduite(fenetre)),
        "la fenêtre du volet ne retourne pas au repos"
    );
    std::thread::sleep(Duration::from_secs(1));

    // Les clics d'après, gauche et droit en alternance : chacun ouvre sa surface.
    for i in 0..4 {
        let s = if i % 2 == 0 { Surface::Volet } else { Surface::Menu };
        let n = nb();
        cliquer(s);
        assert!(
            attendre(|| finie(s, n)),
            "clic {i} ({s:?}) après les Paramètres : rien ne s'ouvre ; journal : {:?}",
            lignes()
        );
        fermer();
    }
    let l = lignes();
    assert!(
        !l.iter()
            .any(|l| l.contains("pas lue") || l.contains("annulée") || l.contains("en retard")),
        "{l:?}"
    );

    // Une demande pour la surface déjà montrée : une ligne au journal (avant : rien).
    let n = nb();
    cliquer(Surface::Volet);
    assert!(attendre(|| finie(Surface::Volet, n)), "le volet ne s'ouvre pas");
    cliquer(Surface::Volet);
    assert!(
        attendre(|| lignes().iter().any(|l| l.contains("le volet est déjà montré"))),
        "une demande pour le volet déjà montré n'est pas notée : {:?}",
        lignes()
    );
    assert_eq!(liens.ouvert(), Ouvert::Surface(Surface::Volet));
    fermer();

    let _ = demandes.send(Demande::Quitter);
    assert!(
        fin.recv_timeout(PLAFOND).is_ok(),
        "la boucle des fenêtres ne rend pas la main"
    );
    garder_cachees(false);
    observer(None);
    fil.join()
        .expect("fil des fenêtres")
        .expect("boucle des fenêtres");
}
