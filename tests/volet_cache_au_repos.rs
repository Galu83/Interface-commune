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
//! Rien n'est vu : la fenêtre est voilée (`fenetre_voilee`) et les autres fenêtres ne sont jamais
//! montrées (`autres_fenetres::garder_cachees`). Un seul essai dans ce fichier : winit n'accepte
//! qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(clippy::print_stdout, reason = "l'essai écrit ce qu'il mesure")]

use std::sync::atomic::Ordering;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use interface_commune::autres_fenetres::garder_cachees;
use interface_commune::fenetres::{Liens, Ouvert};
use interface_commune::systeme;
use interface_commune::theme::Surface;
use interface_commune::volet::images_dessinees;

mod fenetre_voilee;

use fenetre_voilee::Montage;

/// La durée du repos observé dans l'état caché neuf.
const REPOS: Duration = Duration::from_secs(3);

/// Où en est la retenue de l'état du logiciel.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Etape {
    #[default]
    Armee,
    Prise,
    Liberee,
}

/// La retenue : armée au départ, prise par la première image complète d'après la préparation,
/// libérée par l'essai.
#[derive(Clone, Default)]
struct Retenue(Arc<(Mutex<Etape>, Condvar)>);

impl Retenue {
    /// La préparation est finie quand la fenêtre est donnée prête : toute image complète
    /// d'après est retenue ici, une fois, jusqu'à ce que l'essai la libère.
    fn passer(&self, liens: &Liens) {
        if liens.surface_prete.load(Ordering::Acquire) == 0 {
            return;
        }
        let (etape, signal) = &*self.0;
        let libre = etape.lock().map(|mut e| {
            if *e == Etape::Armee {
                *e = Etape::Prise;
            }
            signal.wait_while(e, |e| *e == Etape::Prise).is_ok()
        });
        assert!(matches!(libre, Ok(true)), "verrou empoisonné");
    }

    fn prise(&self) -> bool {
        self.0.0.lock().is_ok_and(|e| *e == Etape::Prise)
    }

    fn liberer(&self) {
        if let Ok(mut e) = self.0.0.lock() {
            *e = Etape::Liberee;
        }
        self.0.1.notify_all();
    }
}

/// La fenêtre du volet est cachée pour Windows, marquée réduite, et egui n'attend plus aucune
/// image.
fn au_repos(m: &Montage) -> bool {
    let contexte = m.liens.contexte.lock().ok().and_then(|c| c.clone());
    !systeme::visible_et_style(m.fenetre).0
        && systeme::vue_reduite(m.fenetre)
        && contexte.is_some_and(|c| !c.has_requested_repaint_for(&egui::ViewportId::ROOT))
}

/// Un repos de [`REPOS`] : les images complètes faites, et le nombre de fois que la fenêtre a été
/// vue visible pour Windows.
fn observer_le_repos(m: &Montage) -> (u64, u32) {
    let images = images_dessinees();
    let debut = Instant::now();
    let mut vue_visible = 0u32;
    while debut.elapsed() < REPOS {
        if systeme::visible_et_style(m.fenetre).0 {
            vue_visible += 1;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    (images_dessinees() - images, vue_visible)
}

#[test]
fn le_volet_prepare_est_cache_puis_le_premier_clic_l_ouvre() {
    garder_cachees(true);
    let retenue = Retenue::default();
    let r2 = retenue.clone();
    let m = Montage::lancer(move |liens| r2.passer(liens));

    // 1. La préparation finie : soit une image complète suit (elle est retenue), soit la
    //    fenêtre est au repos. Dans les deux cas, elle doit être cachée pour Windows.
    m.attendre("une image retenue, ou le repos", || {
        retenue.prise() || au_repos(&m)
    });
    let image_retenue = retenue.prise();
    let (visible, style) = systeme::visible_et_style(m.fenetre);
    println!(
        "Préparation finie : IsWindowVisible {visible} (style 0x{style:08x}), image complète \
         retenue {image_retenue}, {} image(s) complète(s) en tout.",
        images_dessinees()
    );
    retenue.liberer();
    assert!(
        !visible,
        "la préparation finie, la fenêtre est visible pour Windows (style 0x{style:08x}, image \
         complète retenue {image_retenue}) : {:#?}",
        m.tout_le_journal()
    );

    // 2. Le repos de l'état caché neuf : marquée réduite, aucune image, jamais visible.
    m.attendre("le repos", || au_repos(&m));
    let (images, vue_visible) = observer_le_repos(&m);
    println!(
        "Repos de {} s dans l'état caché neuf : {images} image(s) complète(s), vue visible \
         {vue_visible} fois.",
        REPOS.as_secs()
    );

    // 3. Le premier clic, sans fermeture avant, ouvre le volet jusqu'au bout.
    m.ouvrir(Surface::Volet);
    let montree_pour_windows = systeme::visible_et_style(m.fenetre).0;
    let surface = m.liens.ouvert();
    let v = m.vues.lock().map(|v| v.clone()).unwrap_or_default();
    let mise_en_place = v.iter().filter(|i| i.mise_en_place).count();
    let montrees = v.iter().filter(|i| !i.mise_en_place).count();
    println!(
        "Premier clic : {mise_en_place} image(s) de mise en place puis {montrees} image(s) \
         montrée(s), IsWindowVisible {montree_pour_windows}, ouvert {surface:?}."
    );
    let perdues = m.lignes("demande d'ouverture");
    m.fermer();
    let toutes = m.finir();
    garder_cachees(false);

    assert_eq!(vue_visible, 0, "redevenue visible sans demande : {toutes:#?}");
    assert_eq!(images, 0, "{images} image(s) complète(s) au repos : {toutes:#?}");
    assert!(mise_en_place >= 1, "aucune image de mise en place : {v:?}");
    assert!(montrees >= 1, "aucune image montrée : {v:?}");
    assert!(
        montree_pour_windows,
        "le volet ouvert n'est pas visible pour Windows"
    );
    assert_eq!(surface, Ouvert::Surface(Surface::Volet));
    assert_eq!(perdues, 0, "le premier clic noté comme perdu : {toutes:#?}");
}
