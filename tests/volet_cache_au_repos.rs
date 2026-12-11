//! C-129 : **la préparation finie, la fenêtre du volet est déjà cachée pour Windows**
//! (`IsWindowVisible` faux), pas seulement voilée et transparente. eframe 0.37 la montre d'office
//! après sa première image (`window.set_visible(true)`). Avant la correction, la préparation la
//! laissait visible pour Windows ; seule l'image suivante, si elle venait, la cachait (la
//! branche « cachée » du dessin) : tant que cette image n'était pas finie, un autre programme la
//! trouvait (`Process.MainWindowHandle`).
//!
//! Pour le voir sans dépendre du moment de cette image, le logiciel d'essai retient son état
//! (`Logiciel::etat`, lu à chaque image complète) dès la préparation finie, comme un logiciel
//! lent ou pris dans un verrou : avant la correction, la fenêtre reste visible pour Windows
//! pendant toute la retenue ; après, elle est déjà cachée quand cette image commence (`SW_HIDE`
//! dans la dernière image de la préparation). Si aucune image ne suit, l'essai lit la fenêtre au
//! repos.
//!
//! L'essai vérifie ensuite que cet état caché neuf est un repos (marquée réduite, aucune image
//! complète en 3 s, jamais visible), puis que la **première** demande d'ouverture, sans fermeture
//! avant, montre le volet : mise en place, puis montré jusqu'au bout de son animation.
//!
//! Rien n'est vu : la fenêtre est voilée et ne prend jamais le focus (`volet::observer`, le mode
//! discret des essais), les autres fenêtres ne sont jamais montrées
//! (`autres_fenetres::garder_cachees`), et aucune icône n'est donnée à Windows. Un seul essai
//! dans ce fichier : winit n'accepte qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(
    clippy::expect_used,
    reason = "un verrou empoisonné doit arrêter l'essai, aussi hors des `#[test]`"
)]

use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex, mpsc};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::fenetres::{Demande, Liens, Ouvert, canal};
use interface_commune::theme::Surface;
use interface_commune::volet::{ImageVue, images_dessinees, observer, veiller};
use interface_commune::{
    Communs, Etat, GenreEtat, Identite, Logiciel, Reglages, Valeur, apparence, polices, systeme,
};

/// Le plus long qu'on attend un signe (fenêtre prête, image retenue ou repos, volet ouvert) :
/// au-delà, l'essai échoue et dit ce qui manque.
const PLAFOND: Duration = Duration::from_secs(10);
/// La durée du repos observé dans l'état caché neuf.
const REPOS: Duration = Duration::from_secs(3);

fn icone(t: u32, _: bool) -> Vec<u8> {
    vec![255; (t * t * 4) as usize]
}

/// La retenue de l'état du logiciel : armée au départ, prise par la première image complète
/// après la préparation, libérée par l'essai.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Retenue {
    Armee,
    Prise,
    Liberee,
}

struct Essai {
    identite: Identite,
    journal: Arc<Mutex<Vec<String>>>,
    liens: Arc<Liens>,
    retenue: Arc<(Mutex<Retenue>, Condvar)>,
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
        // La préparation est finie quand la fenêtre est donnée prête : toute image complète
        // d'après est retenue ici, une fois, jusqu'à ce que l'essai la libère.
        if self.liens.surface_prete.load(Ordering::Acquire) != 0 {
            let (verrou, signal) = &*self.retenue;
            let mut r = verrou.lock().expect("verrou");
            if *r == Retenue::Armee {
                *r = Retenue::Prise;
                signal.notify_all();
                while *r != Retenue::Liberee {
                    r = signal.wait(r).expect("verrou");
                }
            }
        }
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

/// Attend que `vu` soit vrai, au plus [`PLAFOND`] ; rend faux si le signe n'est pas venu.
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
fn le_volet_prepare_est_cache_puis_le_premier_clic_l_ouvre() {
    // Comme la fenêtre cachée de l'icône : le thème est relu sur les messages de Windows (sans
    // écoute, il le serait toutes les 2 s, et réveillerait la fenêtre au repos).
    let _ecoute = apparence::ecouter_windows();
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
    let retenue = Arc::new((Mutex::new(Retenue::Armee), Condvar::new()));
    let (demandes, reception) = canal();
    let logiciel: Arc<dyn Logiciel> = Arc::new(Essai {
        identite: Identite {
            nom: "Essai".into(),
            version: "0.0.0".into(),
            licence: "MIT".into(),
            description: "Volet caché au repos.".into(),
            icone,
            logo: None,
        },
        journal: journal.clone(),
        liens: liens.clone(),
        retenue: retenue.clone(),
    });
    let polices = polices::polices().expect("polices");
    let (fini, fin) = mpsc::channel();
    let (l2, li2) = (logiciel.clone(), liens.clone());
    let fil = std::thread::spawn(move || {
        let r = veiller(l2, li2, polices, &reception, None);
        let _ = fini.send(());
        r.map(|_| ()).map_err(|e| e.0)
    });
    let prete = attendre(|| liens.surface_prete.load(Ordering::Acquire) != 0);
    let fenetre = liens.surface_prete.load(Ordering::Acquire);
    let contexte = liens.contexte.lock().expect("contexte").clone();
    let au_repos = || {
        !systeme::visible_et_style(fenetre).0
            && systeme::vue_reduite(fenetre)
            && contexte
                .as_ref()
                .is_some_and(|c| !c.has_requested_repaint_for(&egui::ViewportId::ROOT))
    };
    let retenue_prise = || retenue.0.lock().is_ok_and(|r| *r == Retenue::Prise);

    // 1. La préparation finie : soit une image complète suit (elle est retenue), soit la
    //    fenêtre est au repos. Dans les deux cas, elle doit être cachée pour Windows.
    let signe = prete && attendre(|| retenue_prise() || au_repos());
    let image_retenue = retenue_prise();
    let (visible, style) = systeme::visible_et_style(fenetre);
    println!(
        "Préparation finie : IsWindowVisible {visible} (style 0x{style:08x}), image complète \
         retenue {image_retenue}, {} image(s) complète(s) en tout.",
        images_dessinees()
    );
    if let Ok(mut r) = retenue.0.lock() {
        *r = Retenue::Liberee;
    }
    retenue.1.notify_all();

    // 2. Le repos de l'état caché neuf : marquée réduite, aucune image, jamais visible.
    let repos = prete && attendre(au_repos);
    let reduite = systeme::vue_reduite(fenetre);
    let images = images_dessinees();
    let debut = Instant::now();
    let mut vue_visible = 0u32;
    while debut.elapsed() < REPOS {
        if systeme::visible_et_style(fenetre).0 {
            vue_visible += 1;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let images = images_dessinees() - images;
    println!(
        "Repos de {} s dans l'état caché neuf (atteint {repos}, marquée réduite {reduite}) : \
         {images} image(s) complète(s), vue visible {vue_visible} fois.",
        REPOS.as_secs()
    );

    // 3. Le premier clic, sans fermeture avant : comme l'icône, la demande puis le réveil.
    let e = systeme::ecran_autour(0, 0).expect("un écran").0;
    let icone_px = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
    demandes
        .send(Demande::Volet {
            icone: icone_px,
            clic: Instant::now(),
        })
        .expect("demande envoyée");
    systeme::reveiller(fenetre);
    let ouvert = attendre(|| {
        vues.lock()
            .map(|v| v.iter().any(|i| i.surface == Surface::Volet && i.finie))
            .unwrap_or(false)
    });
    let montree_pour_windows = systeme::visible_et_style(fenetre).0;
    let surface = liens.ouvert();
    let v = vues.lock().map(|v| v.clone()).unwrap_or_default();
    let mise_en_place = v.iter().filter(|i| i.mise_en_place).count();
    let montrees = v.iter().filter(|i| !i.mise_en_place).count();
    println!(
        "Premier clic : ouvert jusqu'au bout {ouvert}, {mise_en_place} image(s) de mise en place \
         puis {montrees} image(s) montrée(s), IsWindowVisible {montree_pour_windows}, ouvert {surface:?}."
    );

    liens.fermer.store(true, Ordering::Release);
    liens.redessiner();
    let ferme = attendre(|| liens.ouvert() == Ouvert::Rien);
    let toutes = journal.lock().map(|j| j.clone()).unwrap_or_default();
    let _ = demandes.send(Demande::Quitter);
    let _ = fin.recv_timeout(Duration::from_secs(5));
    garder_cachees(false);
    observer(None);
    drop(fil);

    assert!(
        prete,
        "fenêtre pas préparée en {} s : {toutes:#?}",
        PLAFOND.as_secs()
    );
    assert!(
        signe,
        "ni image retenue ni repos en {} s : {toutes:#?}",
        PLAFOND.as_secs()
    );
    assert!(
        !visible,
        "la préparation finie, la fenêtre est visible pour Windows (style 0x{style:08x}, image \
         complète retenue {image_retenue}) : {toutes:#?}"
    );
    assert!(
        repos,
        "repos pas atteint (marquée réduite {reduite}) : {toutes:#?}"
    );
    assert_eq!(vue_visible, 0, "redevenue visible sans demande : {toutes:#?}");
    assert_eq!(images, 0, "{images} image(s) complète(s) au repos : {toutes:#?}");
    assert!(
        ouvert,
        "le premier clic n'a pas ouvert le volet : {v:?} ; {toutes:#?}"
    );
    assert!(mise_en_place >= 1, "aucune image de mise en place : {v:?}");
    assert!(montrees >= 1, "aucune image montrée : {v:?}");
    assert!(
        montree_pour_windows,
        "le volet ouvert n'est pas visible pour Windows"
    );
    assert_eq!(surface, Ouvert::Surface(Surface::Volet));
    assert!(ferme, "le volet ne s'est pas refermé : {toutes:#?}");
}
