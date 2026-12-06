//! Au repos (rien d'ouvert), la fenêtre cachée du volet ne fait **aucune image complète**
//! (dessin egui, OpenGL, échange des tampons), même réveillée sans cesse : sous Windows, chaque
//! image d'une fenêtre cachée peut coûter de la mémoire au pilote OpenGL, qui ne la rend
//! jamais (une fuite sans fin au repos). Les réveils du logiciel (`Liens::redessiner`), de la
//! sonde et de l'apparence ne font que la logique de la fenêtre.
//!
//! L'essai vérifie aussi que la fenêtre se montre encore : le volet, le petit menu et les
//! Paramètres s'ouvrent, puis le repos revient sans image.
//!
//! Rien n'est vu : la fenêtre principale est voilée (`volet::observer`) et les autres fenêtres
//! sont créées et dessinées mais jamais montrées (`autres_fenetres::garder_cachees`). Un seul
//! essai dans ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::expect_used)]

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::fenetres::{Demande, Liens, canal};
use interface_commune::parametres::CLE_FENETRE;
use interface_commune::systeme;
use interface_commune::theme::Surface;
use interface_commune::volet::{
    ImageVue, ImagesAuRepos, images_au_repos, images_dessinees, memoire_egui, observer, veiller,
};
use interface_commune::{Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, polices};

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

/// Les images complètes faites pendant 3 s de repos, la fenêtre réveillée toutes les 50 ms
/// comme par un logiciel qui redessine sans cesse (avant la correction : une trentaine).
fn images_pendant_le_repos(liens: &Liens) -> u64 {
    // Le premier réveil après une fermeture peut encore être une image (la marque est posée
    // pendant celle-ci) : on laisse le repos s'installer.
    for _ in 0..4 {
        liens.redessiner();
        std::thread::sleep(Duration::from_millis(150));
    }
    let avant = images_dessinees();
    let debut = Instant::now();
    while debut.elapsed() < Duration::from_secs(3) {
        liens.redessiner();
        std::thread::sleep(Duration::from_millis(50));
    }
    images_dessinees() - avant
}

#[test]
fn au_repos_la_fenetre_cachee_ne_dessine_rien() {
    let vues: Arc<Mutex<Vec<ImageVue>>> = Arc::default();
    let v2 = vues.clone();
    // Mode d'essai : rien n'est montré, le clavier reste où il est.
    observer(Some(Box::new(move |i| {
        if let Ok(mut v) = v2.lock() {
            v.push(i);
        }
    })));
    garder_cachees(true);
    let journal = Arc::new(Mutex::new(Vec::<String>::new()));
    let liens = Arc::new(Liens::default());
    let (demandes, reception) = canal();
    let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
        identite: Identite {
            nom: "Essai".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Repos sans dessin.".into(),
            icone,
            logo: None,
        },
        journal: journal.clone(),
    });
    let polices = polices::polices().expect("polices");
    let (fini, fin) = mpsc::channel();
    let (l2, li2) = (logiciel.clone(), liens.clone());
    let fil = std::thread::spawn(move || {
        let r = veiller(l2, li2, polices, &reception, None);
        let _ = fini.send(());
        r.map(|_| ()).map_err(|e| e.0)
    });
    let debut = Instant::now();
    while liens.surface_prete.load(Ordering::Acquire) == 0 {
        assert!(
            debut.elapsed() < Duration::from_secs(10) && fin.try_recv().is_err(),
            "la fenêtre principale n'a pas été préparée : {:#?}",
            journal.lock().expect("journal")
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(300));
    let mut bilan = Vec::new();

    // 1. Au repos après la préparation.
    bilan.push(("après la préparation", images_pendant_le_repos(&liens)));

    // 2. Le volet puis le petit menu s'ouvrent encore (la marque est retirée avant de montrer),
    //    puis le repos revient.
    let e = systeme::ecran_autour(0, 0).expect("un écran").0;
    let icone_px = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
    let ancre = [e[2] - 68, e[3] - 28];
    let mut ouvertures = Vec::new();
    for s in [Surface::Volet, Surface::Menu] {
        if let Ok(mut v) = vues.lock() {
            v.clear();
        }
        let clic = Instant::now();
        let d = match s {
            Surface::Volet => Demande::Volet {
                icone: icone_px,
                clic,
            },
            Surface::Menu => Demande::Menu {
                icone: icone_px,
                ancre,
                clic,
            },
        };
        demandes.send(d).expect("demande envoyée");
        // Comme l'icône : la fenêtre prête est montrée tout de suite, encore invisible.
        systeme::reveiller(liens.surface_prete.load(Ordering::Acquire));
        std::thread::sleep(Duration::from_millis(900));
        let finie = vues
            .lock()
            .map(|v| v.iter().any(|i| i.surface == s && i.finie))
            .unwrap_or(false);
        ouvertures.push((s, finie));
        liens.fermer.store(true, Ordering::Release);
        liens.redessiner();
        std::thread::sleep(Duration::from_millis(600));
        bilan.push((
            match s {
                Surface::Volet => "après le volet",
                Surface::Menu => "après le petit menu",
            },
            images_pendant_le_repos(&liens),
        ));
    }

    // 3. Les Paramètres s'ouvrent depuis le repos, se ferment, puis le repos revient.
    demandes.send(Demande::Parametres(None)).expect("demande envoyée");
    std::thread::sleep(Duration::from_millis(1_800));
    let parametres = liens.autres.ouverte(CLE_FENETRE);
    liens.autres.tout_fermer();
    std::thread::sleep(Duration::from_millis(600));
    bilan.push(("après les Paramètres", images_pendant_le_repos(&liens)));

    let au_repos = images_au_repos();
    let egui = memoire_egui();

    // 4. Les vraies images au repos sont toujours comptées, même nombreuses et rapprochées : dix
    //    fois, toutes les 200 ms, la marque retirée de l'extérieur, le réveil suivant dessine la
    //    fenêtre cachée (eframe décide avant `logic`) et le diagnostic la compte « marque
    //    perdue » (le calme ne compte que depuis la dernière ouverture ou fermeture, pas depuis
    //    la dernière image). Puis la marque est reposée et le repos revient.
    let fenetre = liens.surface_prete.load(Ordering::Acquire);
    let (images_avant, perdues_avant) = (images_dessinees(), images_au_repos().marque_perdue);
    for _ in 0..10 {
        systeme::demarquer_reduite(fenetre);
        liens.redessiner();
        std::thread::sleep(Duration::from_millis(200));
    }
    std::thread::sleep(Duration::from_millis(400));
    let vraie = (
        images_dessinees() - images_avant,
        images_au_repos().marque_perdue - perdues_avant,
    );
    let apres_la_vraie = images_pendant_le_repos(&liens);

    let lignes = journal.lock().expect("journal").clone();
    let _ = demandes.send(Demande::Quitter);
    let _ = fin.recv_timeout(Duration::from_secs(5));
    garder_cachees(false);
    observer(None);
    drop(fil);

    for (s, finie) in &ouvertures {
        assert!(finie, "{s:?} ne s'est pas ouvert jusqu'au bout : {lignes:#?}");
    }
    assert!(parametres, "les Paramètres ne se sont pas ouverts : {lignes:#?}");
    // Le diagnostic : aucune image au repos, quelle qu'en soit la cause (l'image de chaque
    // fermeture, où la fenêtre est encore visible, n'est pas du repos et n'est pas comptée).
    assert_eq!(au_repos, ImagesAuRepos::default(), "{lignes:#?}");
    // La mémoire d'egui est mesurée (au moins l'atlas des polices).
    assert!(
        egui.image >= 1 && egui.textures >= 1 && egui.octets_textures > 0,
        "mémoire d'egui non mesurée : {egui:?}"
    );
    // Mais chaque vraie image au repos l'est, une par réveil sans marque.
    assert!(
        vraie.0 >= 8 && vraie.1 == vraie.0,
        "images au repos mal comptées : {} image(s), {} « marque perdue » : {lignes:#?}",
        vraie.0,
        vraie.1
    );
    assert_eq!(
        apres_la_vraie, 0,
        "le repos n'est pas revenu après la vraie image"
    );
    for (quand, n) in &bilan {
        assert!(
            *n == 0,
            "{quand} : {n} image(s) complète(s) en 3 s de repos (attendu : aucune) ; bilan {bilan:?}"
        );
    }
}
