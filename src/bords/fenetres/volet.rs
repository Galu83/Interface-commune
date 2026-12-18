//! La fenêtre du volet et du petit menu, préparée au repos, gardée cachée et montrée au clic ;
//! le détail : [`crate::volet`].

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{self, FontDefinitions};

use crate::Logiciel;
use crate::apparence::Apparence;
use crate::bords::verrou::verrou;
use crate::fenetres::{Demande, Garde, Liens, Reception};
use crate::menu::Choix;
use crate::place::{Rect, centre_de};
use crate::surface::{Choisi, LARGEUR, LARGEUR_MENU};
use crate::theme::Surface;
use ic_coeur::theme::mesures::{MENU_HAUTEUR_AVANT_MESURE, VOLET_HAUTEUR_AVANT_MESURE};

/// Une valeur pour le volet et une pour le petit menu.
struct ParSurface<T> {
    volet: T,
    menu: T,
}

impl<T> ParSurface<T> {
    fn de(&self, s: Surface) -> &T {
        match s {
            Surface::Volet => &self.volet,
            Surface::Menu => &self.menu,
        }
    }

    fn de_mut(&mut self, s: Surface) -> &mut T {
        match s {
            Surface::Volet => &mut self.volet,
            Surface::Menu => &mut self.menu,
        }
    }
}

// L'écart entre deux images d'un fondu : une règle de l'animation, dans le cœur.
pub(crate) use ic_coeur::theme::IMAGE_DE_FONDU;

/// Options communes des fenêtres : n'importe quel fil, fenêtre cachée jusqu'à sa mise en
/// place.
///
/// Sans synchronisation verticale (`glow_options.vsync: false`) : avec elle, SwapBuffers attend le
/// prochain rafraîchissement de l'écran. Quand un écran est retiré ou rendu (il passe à un
/// autre PC, il se met en veille), Windows refait l'affichage et cette attente a duré des
/// dizaines de secondes, voire des minutes : le fil des fenêtres restait bloqué dans
/// SwapBuffers, et le volet comme le petit menu ne répondaient plus. Ces fenêtres ne
/// dessinent qu'à la demande : elles n'ont pas besoin d'être cadencées par l'écran, et les
/// fondus se cadencent eux-mêmes (`IMAGE_DE_FONDU`).
pub fn options(viewport: egui::ViewportBuilder) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport,
        glow_options: eframe::egui_glow::GlowConfiguration {
            vsync: false,
            ..Default::default()
        },
        event_loop_builder: Some(Box::new(|b| {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            b.with_any_thread(true);
        })),
        centered: false,
        persist_window: false,
        ..Default::default()
    }
}

/// Fait ce qui a été choisi dans le volet ou le petit menu, une fois la fenêtre cachée ; rend
/// la fenêtre à ouvrir ensuite, s'il y en a une. N'attend jamais : le logiciel reçoit l'ordre
/// et rend la main.
pub(crate) fn faire(choisi: Option<Choisi>, logiciel: &Arc<dyn Logiciel>) -> Option<Demande> {
    match choisi? {
        Choisi::Rapide(cle) | Choisi::Menu(Choix::Action(cle)) => {
            logiciel.action(&cle);
            None
        }
        Choisi::Parametres | Choisi::Menu(Choix::Parametres) => Some(Demande::Parametres(None)),
        Choisi::Menu(Choix::Ouvrir) => {
            // La fenêtre principale est au logiciel : il l'ouvre sans attendre.
            logiciel.ouvrir_fenetre_principale();
            None
        }
        Choisi::Menu(Choix::RechercherMiseAJour) => {
            // La recherche part sur son propre fil ; sa réponse s'affiche dans les
            // Paramètres, page « Mise à jour ».
            logiciel.rechercher_mise_a_jour();
            Some(Demande::Parametres(Some(
                crate::parametres::modele::MISE_A_JOUR.into(),
            )))
        }
        Choisi::Menu(Choix::Quitter) => {
            logiciel.quitter();
            None
        }
    }
}

/// Écrit au journal sur un fil à part : le fil des fenêtres ne touche jamais au disque
/// pendant une ouverture. Sans ce fil (lancement refusé, noté à sa place), la ligne est perdue,
/// l'ouverture se fait.
fn noter(logiciel: &Arc<dyn Logiciel>, texte: String) {
    let l = logiciel.clone();
    crate::bords::lanceur::lancer("journal du volet", move || l.noter(texte));
}

/// Une image du volet ou du petit menu pendant son ouverture, pour les mesures
/// ([`observer`]).
#[derive(Debug, Clone, Copy)]
pub struct ImageVue {
    /// Le volet ou le petit menu.
    pub surface: Surface,
    /// Du clic sur l'icône à la fin du dessin de cette image (avant l'échange des tampons).
    pub depuis_clic: Duration,
    /// L'image est encore une image de mise en place (fenêtre voilée, rien à l'écran).
    pub mise_en_place: bool,
    /// L'opacité posée pour cette image (0 à 255).
    pub opacite: u8,
    /// L'animation d'ouverture est finie : la fenêtre est à sa place, opaque.
    pub finie: bool,
}

type Observateur = Box<dyn FnMut(ImageVue) + Send>;

/// Le mode d'essai des mesures : chaque image d'une ouverture est rendue à l'observateur ;
/// la fenêtre reste voilée et ne prend jamais le premier plan (rien ne s'ouvre à l'écran,
/// le clavier reste à l'application en cours).
// ÉTAT GLOBAL : posé par `observer()`, fonction publique sans poignée (la boucle et le volet
// sont créés par la bibliothèque, l'essai de mesure n'a rien à leur passer).
static OBSERVATEUR: std::sync::Mutex<Option<Observateur>> = std::sync::Mutex::new(None);
// ÉTAT GLOBAL : même raison que `OBSERVATEUR`, lu à chaque image sans prendre de verrou.
static DISCRET: AtomicBool = AtomicBool::new(false);

/// Pour les mesures (`examples/mesure_ouverture.rs`) seulement : `Some`, chaque image d'une
/// ouverture est rendue à `f`, la fenêtre reste voilée (invisible) et ne prend jamais le
/// focus ; `None` revient au fonctionnement normal.
pub fn observer(f: Option<Observateur>) {
    DISCRET.store(f.is_some(), Ordering::Release);
    *verrou(&OBSERVATEUR) = f;
}

fn discret() -> bool {
    DISCRET.load(Ordering::Acquire)
}

/// La première ouverture de chaque surface, et la première préparation, depuis le lancement.
// ÉTAT GLOBAL : « depuis le lancement » ; doit survivre à la recréation de la boucle après une
// panique (un objet de la boucle serait remis à zéro avec elle).
static DEJA_OUVERTE: ParSurface<AtomicBool> = ParSurface {
    volet: AtomicBool::new(false),
    menu: AtomicBool::new(false),
};
// ÉTAT GLOBAL : même raison que `DEJA_OUVERTE`.
static DEJA_PREPAREE: AtomicBool = AtomicBool::new(false);

/// Les images complètes de la fenêtre du volet depuis le lancement.
// ÉTAT GLOBAL : même raison que `DEJA_OUVERTE`, et lu par `images_dessinees()`, fonction
// publique sans poignée vers la boucle.
static IMAGES_DESSINEES: AtomicU64 = AtomicU64::new(0);

/// Le nombre d'images complètes (dessin egui, OpenGL, échange des tampons) faites par la
/// fenêtre du volet depuis le lancement. Au repos (rien d'ouvert), il ne bouge plus, même
/// réveillée : chaque image d'une fenêtre cachée peut coûter de la mémoire au pilote OpenGL
/// (voir `systeme::marquer_reduite`). Pour les essais d'un logiciel et son journal.
pub fn images_dessinees() -> u64 {
    IMAGES_DESSINEES.load(Ordering::Acquire)
}

/// Les passages dans la logique de la fenêtre du volet depuis le lancement.
// ÉTAT GLOBAL : même raison que `IMAGES_DESSINEES` (lu par `reveils_de_la_logique()`).
static REVEILS_DE_LA_LOGIQUE: AtomicU64 = AtomicU64::new(0);

/// Le nombre de fois que la logique de la fenêtre du volet a tourné depuis le lancement (un par
/// réveil de sa boucle, avec ou sans image). Au repos, il ne bouge plus : ni la sonde ni le
/// thème ne la réveillent (seuls un geste, une demande du logiciel ou un vrai changement du
/// thème de Windows le font). Pour les essais d'un logiciel et son journal.
/// Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou
/// disparaître).
pub fn reveils_de_la_logique() -> u64 {
    REVEILS_DE_LA_LOGIQUE.load(Ordering::Acquire)
}

/// Les images complètes faites par la fenêtre du volet alors que rien n'est ouvert (ni volet,
/// ni petit menu, ni autre fenêtre) depuis au moins
/// `ic_coeur::gestes::sonde::CALME`, par cause
/// ([`cause_au_repos`](ic_coeur::gestes::sonde::cause_au_repos)). Diagnostic : au repos, tout
/// doit rester à 0 ; les images des ouvertures et des fermetures n'en sont pas. Chaque cause
/// est notée au journal la 1re, la 10e, la 100e… fois, avec l'état de la fenêtre.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImagesAuRepos {
    /// La marque « réduite » n'y était plus au réveil : quelque chose l'a retirée.
    pub marque_perdue: u64,
    /// La fenêtre était marquée et a quand même été dessinée (une image demandée exprès, une
    /// autre fenêtre vue par eframe).
    pub malgre_la_marque: u64,
    /// La fenêtre n'était pas à l'étape « cachée » (fermeture inachevée…).
    pub autre_etape: u64,
}

/// Les compteurs de [`ImagesAuRepos`], dans l'ordre de ses champs
/// ([`CauseAuRepos::rang`](ic_coeur::gestes::sonde::CauseAuRepos::rang)).
// ÉTAT GLOBAL : même raison que `IMAGES_DESSINEES` (lu par `images_au_repos()`).
static AU_REPOS: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

/// Les images faites au repos depuis le lancement, par cause : voir [`ImagesAuRepos`].
pub fn images_au_repos() -> ImagesAuRepos {
    ImagesAuRepos {
        marque_perdue: AU_REPOS[0].load(Ordering::Acquire),
        malgre_la_marque: AU_REPOS[1].load(Ordering::Acquire),
        autre_etape: AU_REPOS[2].load(Ordering::Acquire),
    }
}

/// Une demande d'ouverture, reçue par la fenêtre.
#[derive(Debug, Clone, Copy)]
struct Montrer {
    surface: Surface,
    icone: Rect,
    /// Le point du clic droit (le petit menu) ; le centre de l'icône pour le volet.
    ancre: [i32; 2],
    clic: Instant,
    recue: Instant,
}

impl Montrer {
    fn de(d: &Demande) -> Option<Montrer> {
        let recue = Instant::now();
        match *d {
            Demande::Volet { icone, clic } => Some(Montrer {
                surface: Surface::Volet,
                icone,
                ancre: centre_de(icone),
                clic,
                recue,
            }),
            Demande::Menu { icone, ancre, clic } => Some(Montrer {
                surface: Surface::Menu,
                icone,
                ancre,
                clic,
                recue,
            }),
            Demande::Parametres(_) | Demande::Quitter => None,
        }
    }
}

/// Le nom de l'étape, pour le journal.
fn nom_etape(e: &Etape) -> &'static str {
    match e {
        Etape::Preparation(_) => "préparation",
        Etape::Cachee => "cachée",
        Etape::MiseEnPlace { .. } => "mise en place",
        Etape::Montree { .. } => "montrée",
        Etape::Fermeture { .. } => "fermeture",
    }
}

/// Où en est la fenêtre.
#[derive(Clone)]
enum Etape {
    /// Préparation au repos, fenêtre voilée et à opacité 0 : le volet, puis le petit menu, sont
    /// dessinés une fois (polices et images prêtes) ; puis elle est cachée
    /// ([`Volet::cacher_apres_preparation`]).
    Preparation(u8),
    /// Prête et cachée.
    Cachee,
    /// Montrée encore invisible (opacité 0) : écran, taille, place.
    MiseEnPlace { m: Montrer, images: u8 },
    /// Montrée : l'animation d'ouverture, puis l'attente d'un choix.
    Montree {
        m: Montrer,
        debut: Instant,
        /// L'animation déjà jouée, avancée image par image ([`avancer`](ic_coeur::theme::avancer)) : un retard de
        /// l'écran ne la fait jamais sauter à la fin.
        anime: Duration,
        /// La fin de l'image précédente.
        derniere: Instant,
        /// La première image montrée (celle qui lève le voile) a été présentée.
        presentee: bool,
        finie: bool,
        /// La taille a changé (contenu nouveau) : la replacer contre la barre.
        replacer: bool,
        /// Clics et touches ignorés pendant les premiers instants.
        garde: Garde,
    },
    /// Le fondu de fermeture, puis ce qui a été choisi.
    Fermeture {
        surface: Surface,
        debut: Instant,
        puis: Option<Choisi>,
    },
}

/// Ce que la fenêtre rend au fil des fenêtres en se fermant.
#[derive(Default)]
struct Sortie {
    /// La demande pour une autre fenêtre (les Paramètres…).
    suite: Option<Demande>,
    /// La demande de volet ou de menu en cours (pour le menu de secours, en cas d'erreur).
    en_cours: Option<Demande>,
}

/// Ouvre les Paramètres à cette page, dans la boucle, ou les amène à cette page et devant
/// s'ils sont déjà ouverts.
fn ouvrir_parametres(liens: &Arc<Liens>, logiciel: &Arc<dyn Logiciel>, page: Option<String>) {
    crate::parametres::fenetre::ouvrir_dans(liens, logiciel, page);
}

mod app;
mod demandes;
#[cfg(test)]
mod essais_de_la_garde;
mod fenetre;
mod memoire;
mod repos;
mod veille;

pub use memoire::{MemoireEgui, memoire_egui};
pub use veille::Veilleur;

use fenetre::Volet;

/// Les flèches haut et bas passent d'une ligne à l'autre, comme Tab et Maj+Tab (C-33) : écrit
/// dans le dessin (`src/dessin/volet/clavier.rs`, bloc G), repris à son chemin d'aujourd'hui.
use crate::dessin::volet::clavier::fleches_en_tab;

/// La fenêtre du volet est-elle voilée à cette étape ? Oui, sauf montrée pour de vrai
/// (animation d'ouverture, attente d'un choix, fermeture).
fn voilee(e: &Etape) -> bool {
    !matches!(e, Etape::Montree { .. } | Etape::Fermeture { .. })
}

/// Un geste dans le contenu compte-t-il à cette image ? Seulement montrée, sa garde des premiers
/// instants levée : ni pendant la préparation, ni pendant le fondu de fermeture.
fn gestes_permis(e: &Etape) -> bool {
    matches!(e, Etape::Montree { garde, .. } if garde.levee())
}

/// Prépare au repos la fenêtre du volet et du petit menu (cachée, invisible), puis la garde :
/// chaque demande de volet ou de petit menu la montre sans la reconstruire ; les Paramètres
/// et les autres fenêtres s'ouvrent dans sa boucle. Rend la main quand le logiciel se ferme
/// (`Demande::Quitter` ou `None`).
pub fn veiller(
    logiciel: Arc<dyn Logiciel>,
    liens: Arc<Liens>,
    polices: FontDefinitions,
    demandes: &Reception,
    premiere: Option<Demande>,
) -> Result<Option<Demande>, (String, Option<Demande>)> {
    let sortie = Rc::new(RefCell::new(Sortie {
        suite: None,
        en_cours: premiere.clone(),
    }));
    let s2 = sortie.clone();
    let creee_a = Instant::now();
    let viewport = egui::ViewportBuilder::default()
        .with_title(format!("Volet de {}", logiciel.identite().nom))
        .with_inner_size([LARGEUR, VOLET_HAUTEUR_AVANT_MESURE])
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top()
        .with_taskbar(false)
        .with_visible(false);
    let (l2, liens2) = (logiciel.clone(), liens.clone());
    let nom = logiciel.identite().nom.clone();
    crate::sonde::etape("volet : création de la fenêtre et du contexte OpenGL");
    let mut options = options(viewport);
    crate::presse_papiers::laisser_les_raccourcis(&mut options);
    let r = eframe::run_native(
        &nom,
        options,
        Box::new(move |cc| {
            cc.egui_ctx.set_fonts(polices);
            let apparence = Apparence::new(None);
            apparence.appliquer(&cc.egui_ctx);
            crate::presse_papiers::brancher(&cc.egui_ctx);
            *verrou(&liens2.contexte) = Some(cc.egui_ctx.clone());
            liens2.autres.lier(Some(cc.egui_ctx.clone()));
            // Une demande envoyée réveille cette fenêtre, même cachée.
            demandes.lecteur(Some(cc.egui_ctx.clone()));
            let pour_fermer = liens2.clone();
            let veilleur = Veilleur::new(move || pour_fermer.fermer_la_fenetre());
            Ok(Box::new(Volet {
                logiciel: l2,
                liens: liens2,
                demandes,
                apparence,
                hwnd: None,
                transparente: false,
                voilee: None,
                etape: Etape::Preparation(0),
                tailles: ParSurface {
                    volet: egui::vec2(LARGEUR, VOLET_HAUTEUR_AVANT_MESURE),
                    menu: egui::vec2(LARGEUR_MENU, MENU_HAUTEUR_AVANT_MESURE),
                },
                borne: None,
                effets: true,
                a_eu_le_focus: false,
                focus_redemande: false,
                sortie_voulue: None,
                fin_voulue: false,
                sortie: s2,
                creee_a,
                premiere,
                vue: 0,
                veilleur,
                marquee_au_reveil: None,
                activite_a: Instant::now(),
                pas_lues_notees: false,
                mise_en_place_debloquee: false,
            }))
        }),
    );
    demandes.lecteur(None);
    liens.autres.lier(None);
    liens.surface_prete.store(0, Ordering::Release);
    liens.autres.racine(0);
    demandes.racine(0);
    let mut s = sortie.borrow_mut();
    match r {
        Ok(()) => Ok(s.suite.take()),
        Err(e) => Err((e.to_string(), s.en_cours.take())),
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use ic_coeur::gestes::ouverture::PAS_DE_VEILLE;
    use ic_coeur::theme;

    /// Le veilleur public, sans fenêtre : sans appui de souris dehors, `fermer` n'est jamais
    /// appelée ; une fenêtre qui n'existe pas n'est pas surveillée ; il se retire à sa
    /// destruction (le fil se termine, sans attente).
    #[test]
    fn veilleur_public_sans_fenetre() {
        let appels = Arc::new(std::sync::atomic::AtomicU32::new(0));
        let a2 = appels.clone();
        let v = Veilleur::new(move || {
            a2.fetch_add(1, Ordering::AcqRel);
        });
        // Une poignée qui n'est pas une fenêtre : rien n'est lu, rien n'est fermé.
        v.activer(0x7fff_fff0);
        std::thread::sleep(PAS_DE_VEILLE * 4);
        v.desactiver();
        std::thread::sleep(PAS_DE_VEILLE * 2);
        drop(v);
        assert_eq!(appels.load(Ordering::Acquire), 0);
    }

    /// Volet, petit menu et Paramètres sans synchronisation verticale : avec elle, le fil des
    /// fenêtres restait bloqué dans SwapBuffers pendant des minutes après le retrait d'un
    /// écran (il passait à un autre PC), et rien ne s'ouvrait plus.
    #[test]
    fn fenetres_sans_synchronisation_verticale() {
        let o = options(egui::ViewportBuilder::default());
        assert!(!o.glow_options.vsync, "SwapBuffers ne doit pas attendre l'écran");
        // Les fondus se cadencent eux-mêmes (`theme::IMAGE_DE_FONDU`, essayé au cœur).
    }

    /// Préparée, cachée ou en train de se mettre en place : voilée (eframe la montre d'office
    /// à sa première image, et winit lui retire son opacité 0). Le voile ne se lève qu'à
    /// l'ouverture pour de vrai, et revient à la fermeture.
    #[test]
    fn voilee_sauf_montree_pour_de_vrai() {
        let maintenant = Instant::now();
        let m = demandee(maintenant);
        assert!(voilee(&Etape::Preparation(0)));
        assert!(voilee(&Etape::Preparation(2)));
        assert!(voilee(&Etape::Cachee));
        assert!(voilee(&Etape::MiseEnPlace { m, images: 1 }));
        assert!(!voilee(&montree(maintenant, Garde::default())));
        assert!(!voilee(&Etape::Fermeture {
            surface: Surface::Menu,
            debut: maintenant,
            puis: None,
        }));
    }

    /// Les gestes ne comptent que fenêtre montrée et garde levée : un réglage changé pendant les
    /// premiers instants ou le fondu de fermeture ne part pas.
    #[test]
    fn gestes_permis_une_fois_la_garde_levee() {
        let maintenant = Instant::now();
        let m = demandee(maintenant);
        let mut garde = Garde::default();
        for e in [
            Etape::Preparation(0),
            Etape::Cachee,
            Etape::MiseEnPlace { m, images: 1 },
            montree(maintenant, garde),
            Etape::Fermeture {
                surface: Surface::Volet,
                debut: maintenant,
                puis: None,
            },
        ] {
            assert!(!gestes_permis(&e));
        }
        garde.filtrer(None::<()>, crate::fenetres::GARDE, false);
        assert!(gestes_permis(&montree(maintenant, garde)));
    }

    fn demandee(maintenant: Instant) -> Montrer {
        Montrer {
            surface: Surface::Volet,
            icone: [0, 0, 16, 16],
            ancre: [8, 8],
            clic: maintenant,
            recue: maintenant,
        }
    }

    fn montree(maintenant: Instant, garde: Garde) -> Etape {
        Etape::Montree {
            m: demandee(maintenant),
            debut: maintenant,
            anime: Duration::ZERO,
            derniere: maintenant,
            presentee: false,
            finie: false,
            replacer: false,
            garde,
        }
    }

    /// Prête avant d'être montrée : le voile se lève à la fin de la dernière image de mise en
    /// place, quand la fenêtre est déjà à sa taille, à sa place et à l'opacité de la première
    /// image de l'ouverture. Cette image-là est déjà bien visible (l'ancienne ouverture
    /// montrait d'abord une fenêtre transparente, puis la faisait monter et apparaître en
    /// 250 ms : une attente ressentie à chaque clic).
    #[test]
    fn premiere_image_montree_deja_visible() {
        let premiere = theme::ouverture(0, true);
        assert!(premiere.opacite >= 128, "{}", premiere.opacite);
        // « Effets d'animation » coupés : opaque tout de suite.
        assert_eq!(theme::ouverture(0, false).opacite, 255);
        assert!(theme::ouverture(0, false).finie);
    }
}
