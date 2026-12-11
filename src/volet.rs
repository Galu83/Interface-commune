//! La fenêtre du volet (clic gauche) et du petit menu (clic droit), à la façon de Windows 11
//! (règles : interface Windows 11, points 6 et 10).
//!
//! Les deux vivent dans **une seule fenêtre**, préparée au repos et gardée cachée
//! ([`veiller`]) : au clic, elle est mise à jour et montrée, jamais reconstruite (ni fenêtre,
//! ni OpenGL, ni polices). C'est la fenêtre principale de la seule boucle de fenêtres du
//! programme : les Paramètres et les autres fenêtres du logiciel sont dessinés avec elle
//! ([`crate::autres_fenetres`]), même quand elle est cachée. Elle apparaît à sa place, prête
//! et déjà visible dès sa première image, en un fondu court (`theme`), et sans fondu si
//! « Effets d'animation » est coupé. Elle se ferme par Échap, un clic à côté ou la perte du
//! focus, en fondu court. Le clic à côté ne dépend pas du focus ([`Veilleur`]) : même si
//! Windows refuse le focus à la fenêtre, un clic en dehors d'elle la ferme toujours.
//!
//! **Garde** : pendant les 250 premières ms ([`GARDE`]), un clic ou une touche ne choisit rien.
//! Un clic sur une ligne cache la fenêtre ; ce qu'il demande n'est fait qu'une fois la
//! fenêtre cachée : rien de lent dans le fil des fenêtres pendant qu'elle se montre.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{self, FontDefinitions, Key, ViewportCommand};

use crate::Logiciel;
use crate::apparence::{Apparence, couleur};
use crate::fenetres::{
    Appuis, DEMANDE_OUBLIEE, DejaMontree, Demande, GARDE, GARDE_MAX, Garde, LENTE, Liens, Mesure, Ouvert,
    Reception, Suite, deja_montree, fermer_sur_appui, phrase_deja_montree, phrase_lue_en_retard,
    phrase_ouverture_annulee, phrase_pas_lues_a_la_sortie, suite,
};
use crate::menu::Choix;
use crate::place::{Rect, placer_au_point};
use crate::surface::{self, Choisi, LARGEUR, LARGEUR_MENU};
use crate::systeme::{self, hwnd_de};
use crate::theme::{self, Surface};

fn rang(s: Surface) -> usize {
    match s {
        Surface::Volet => 0,
        Surface::Menu => 1,
    }
}

/// Écart entre deux images d'un fondu (ouverture ou fermeture) : environ 60 par seconde.
/// Sans synchronisation verticale, rien d'autre ne cadence le dessin.
pub const IMAGE_DE_FONDU: Duration = Duration::from_millis(16);

/// Options communes des fenêtres : n'importe quel fil, fenêtre cachée jusqu'à sa mise en
/// place.
///
/// Sans synchronisation verticale (`glow_options.vsync: false`) : avec elle, SwapBuffers attend le
/// prochain rafraîchissement de l'écran. Quand un écran est retiré ou rendu (il passe à un
/// autre PC, il se met en veille), Windows refait l'affichage et cette attente a duré des
/// dizaines de secondes, voire des minutes : le fil des fenêtres restait bloqué dans
/// SwapBuffers, et le volet comme le petit menu ne répondaient plus. Ces fenêtres ne
/// dessinent qu'à la demande : elles n'ont pas besoin d'être cadencées par l'écran, et les
/// fondus se cadencent eux-mêmes ([`IMAGE_DE_FONDU`]).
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
pub fn faire(choisi: Option<Choisi>, logiciel: &Arc<dyn Logiciel>) -> Option<Demande> {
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
/// pendant une ouverture.
fn noter(logiciel: &Arc<dyn Logiciel>, texte: String) {
    let l = logiciel.clone();
    let _ = std::thread::Builder::new()
        .name("journal du volet".into())
        .spawn(move || l.noter(texte));
}

/// Une image du volet ou du petit menu pendant son ouverture, pour les mesures
/// ([`observer`]).
#[derive(Debug, Clone, Copy)]
pub struct ImageVue {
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

// ÉTAT GLOBAL : posé par le fil de l'essai, appelé par le fil des fenêtres.
/// Le mode d'essai des mesures : chaque image d'une ouverture est rendue à l'observateur ;
/// la fenêtre reste voilée et ne prend jamais le premier plan (rien ne s'ouvre à l'écran,
/// le clavier reste à l'application en cours).
static OBSERVATEUR: std::sync::Mutex<Option<Observateur>> = std::sync::Mutex::new(None);
// ÉTAT GLOBAL : « un observateur est posé », lu par le fil des fenêtres à chaque image sans prendre
// le verrou d'`OBSERVATEUR`.
static DISCRET: AtomicBool = AtomicBool::new(false);

/// Pour les mesures (`examples/mesure_ouverture.rs`) seulement : `Some`, chaque image d'une
/// ouverture est rendue à `f`, la fenêtre reste voilée (invisible) et ne prend jamais le
/// focus ; `None` revient au fonctionnement normal.
pub fn observer(f: Option<Observateur>) {
    DISCRET.store(f.is_some(), Ordering::Release);
    if let Ok(mut o) = OBSERVATEUR.lock() {
        *o = f;
    }
}

fn discret() -> bool {
    DISCRET.load(Ordering::Acquire)
}

// ÉTAT GLOBAL : « depuis le lancement » doit survivre à la fenêtre, recréée quand sa boucle est
// relancée.
/// La première ouverture de chaque surface, et la première préparation, depuis le lancement.
static DEJA_OUVERTE: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
// ÉTAT GLOBAL : comme `DEJA_OUVERTE`.
static DEJA_PREPAREE: AtomicBool = AtomicBool::new(false);

// ÉTAT GLOBAL : compté par le fil des fenêtres, lu par le journal du logiciel et les essais, depuis
// un autre.
/// Les images complètes de la fenêtre du volet depuis le lancement.
static IMAGES_DESSINEES: AtomicU64 = AtomicU64::new(0);

/// Le nombre d'images complètes (dessin egui, OpenGL, échange des tampons) faites par la
/// fenêtre du volet depuis le lancement. Au repos (rien d'ouvert), il ne bouge plus, même
/// réveillée : chaque image d'une fenêtre cachée peut coûter de la mémoire au pilote OpenGL
/// (voir `systeme::marquer_reduite`). Pour les essais d'un logiciel et son journal.
pub fn images_dessinees() -> u64 {
    IMAGES_DESSINEES.load(Ordering::Acquire)
}

// ÉTAT GLOBAL : la logique du volet tourne sur le fil des fenêtres, et le compteur est lu par
// les essais et le journal d'un logiciel, depuis un autre fil.
/// Les passages dans la logique de la fenêtre du volet depuis le lancement.
static REVEILS_DE_LA_LOGIQUE: AtomicU64 = AtomicU64::new(0);

/// Le nombre de fois que la logique de la fenêtre du volet a tourné depuis le lancement (un par
/// réveil de sa boucle, avec ou sans image). Au repos, il ne bouge plus : ni la sonde ni le
/// thème ne la réveillent (seuls un geste, une demande du logiciel ou un vrai changement du
/// thème de Windows le font). Pour les essais et le diagnostic : pas une promesse pour les projets (elle peut changer ou disparaître).
pub fn reveils_de_la_logique() -> u64 {
    REVEILS_DE_LA_LOGIQUE.load(Ordering::Acquire)
}

/// La mémoire tenue par egui dans le contexte du volet, partagé par le volet, le petit menu,
/// les Paramètres, les autres fenêtres et les briques du logiciel. Diagnostic d'une fuite :
/// si la mémoire privée du logiciel monte et pas ces nombres, la mémoire se perd hors d'egui
/// (pilote OpenGL, Windows, le code du logiciel).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MemoireEgui {
    /// Le nombre d'images où la mesure a été prise (0 : jamais encore).
    pub image: u64,
    /// Les textures allouées (l'atlas des polices, les images, les captures…).
    pub textures: u64,
    /// Leurs octets (largeur × hauteur × octets par pixel).
    pub octets_textures: u64,
    /// Les octets gardés par les chargeurs d'images d'egui (`ctx.loaders()`), une adresse
    /// d'image qui change à chaque image y fait monter.
    pub octets_chargeurs: u64,
}

/// La mesure de [`MemoireEgui`] est reprise toutes les tant d'images.
const MESURE_EGUI_TOUTES_LES: u64 = 60;

/// Faut-il mesurer pendant cette image (la première porte le numéro 0) ? La première mesure
/// se fait à la deuxième image : pendant la première, l'atlas des polices est encore vide.
fn mesure_due(image: u64) -> bool {
    image % MESURE_EGUI_TOUTES_LES == 1
}

// ÉTAT GLOBAL : mesuré par le fil des fenêtres, lu par le logiciel depuis un autre (quatre nombres
// lus un par un : pour un diagnostic, l'écart d'une image ne compte pas).
static MEMOIRE_EGUI: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

/// Voir [`MemoireEgui`] : la dernière mesure, prise dans le dessin du volet à sa deuxième
/// image, puis toutes les 60. Sans image (fenêtre au repos), elle ne bouge plus.
pub fn memoire_egui() -> MemoireEgui {
    MemoireEgui {
        image: MEMOIRE_EGUI[0].load(Ordering::Acquire),
        textures: MEMOIRE_EGUI[1].load(Ordering::Acquire),
        octets_textures: MEMOIRE_EGUI[2].load(Ordering::Acquire),
        octets_chargeurs: MEMOIRE_EGUI[3].load(Ordering::Acquire),
    }
}

/// Prend la mesure de [`MemoireEgui`] sur ce contexte.
fn mesurer_egui(ctx: &egui::Context) {
    let (textures, octets_textures) = {
        let gestion = ctx.tex_manager();
        let gestion = gestion.read();
        let octets = gestion
            .allocated()
            .map(|(_, meta)| meta.bytes_used() as u64)
            .sum::<u64>();
        (gestion.num_allocated() as u64, octets)
    };
    let chargeurs = ctx.loaders();
    let mut octets_chargeurs = 0u64;
    octets_chargeurs += chargeurs
        .bytes
        .lock()
        .iter()
        .map(|c| c.byte_size() as u64)
        .sum::<u64>();
    octets_chargeurs += chargeurs
        .image
        .lock()
        .iter()
        .map(|c| c.byte_size() as u64)
        .sum::<u64>();
    octets_chargeurs += chargeurs
        .texture
        .lock()
        .iter()
        .map(|c| c.byte_size() as u64)
        .sum::<u64>();
    for (case, valeur) in MEMOIRE_EGUI.iter().zip([
        IMAGES_DESSINEES.load(Ordering::Acquire),
        textures,
        octets_textures,
        octets_chargeurs,
    ]) {
        case.store(valeur, Ordering::Release);
    }
}

/// Les images complètes faites par la fenêtre du volet alors que rien n'est ouvert (ni volet,
/// ni petit menu, ni autre fenêtre) depuis au moins [`CALME`], par cause. Diagnostic : au
/// repos, tout doit rester à 0 ; les images des ouvertures et des fermetures n'en sont pas.
/// Chaque cause est notée au journal la 1re, la 10e, la 100e… fois, avec l'état de la fenêtre.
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

// ÉTAT GLOBAL : compté par le fil des fenêtres, lu par le logiciel depuis un autre.
static AU_REPOS: [AtomicU64; 3] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

/// Voir [`ImagesAuRepos`].
pub fn images_au_repos() -> ImagesAuRepos {
    ImagesAuRepos {
        marque_perdue: AU_REPOS[0].load(Ordering::Acquire),
        malgre_la_marque: AU_REPOS[1].load(Ordering::Acquire),
        autre_etape: AU_REPOS[2].load(Ordering::Acquire),
    }
}

/// Le repos commence quand rien n'est ouvert ni n'a bougé (ouverture, fermeture, autre fenêtre)
/// depuis ce temps : les images des transitions (celle qui cache la fenêtre, celle d'après où
/// winit a retiré la marque en appliquant la fermeture, les réveils des autres fenêtres qui se
/// ferment) n'en sont pas.
const CALME: Duration = Duration::from_secs(1);

/// La cause d'une image complète faite alors que rien n'est ouvert : (rang dans [`AU_REPOS`],
/// nom pour le journal). `None` si ce n'est pas du repos : la fenêtre encore visible à l'étape
/// « cachée » (c'est cette image qui la cache), ou moins de [`CALME`] depuis la dernière
/// activité.
fn cause_au_repos(
    cachee: bool,
    marquee_au_reveil: Option<bool>,
    visible: bool,
    calme: Duration,
) -> Option<(usize, &'static str)> {
    match (cachee, marquee_au_reveil, visible) {
        (true, _, true) => None,
        _ if calme < CALME => None,
        (true, Some(true), false) => Some((1, "malgré la marque")),
        (true, _, false) => Some((0, "marque perdue")),
        (false, _, _) => Some((2, "autre étape")),
    }
}

/// Noter la n-ième image au repos d'une cause : la 1re, la 10e, la 100e…
fn a_noter(n: u64) -> bool {
    let mut p = 1u64;
    while p < n {
        p = p.saturating_mul(10);
    }
    p == n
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
                ancre: centre(icone),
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
            _ => None,
        }
    }
}

fn centre(r: Rect) -> [i32; 2] {
    [r[0] / 2 + r[2] / 2, r[1] / 2 + r[3] / 2]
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
        /// L'animation déjà jouée, avancée image par image ([`avancer`]) : un retard de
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

/// Ce que le fil de veille de la souris lit : la fenêtre à surveiller (0 : aucune) et une
/// génération, qui change à chaque nouvelle surveillance.
#[derive(Default)]
struct Veille {
    fenetre: AtomicIsize,
    generation: AtomicU64,
    fin: AtomicBool,
}

/// Le filet « clic en dehors » : tant que le volet ou le petit menu est montré, un fil lit
/// l'état des boutons de la souris toutes les [`PAS_DE_VEILLE`] et ferme la fenêtre à tout
/// appui (gauche, droit ou milieu) **en dehors** d'elle. Il ne dépend pas du focus : si
/// Windows refuse le focus (règles du premier plan), la fenêtre ne perd jamais un focus
/// qu'elle n'a jamais eu, et resterait affichée. Pas de crochet système : un crochet souris
/// bas niveau gèle la souris de tout le PC quand le fil qui le pose est bloqué (par exemple
/// dans SwapBuffers). Le fil dort tant que rien n'est montré. Respecte la garde des premiers
/// instants ([`fermer_sur_appui`]) ; un clic dedans ne ferme jamais.
///
/// Public pour un logiciel qui a **son propre volet ou menu** (sa fenêtre à lui) : il crée un
/// `Veilleur` avec ce qu'il faut faire pour fermer sa fenêtre, appelle [`Veilleur::activer`]
/// quand elle est montrée (et placée) et [`Veilleur::desactiver`] quand elle est cachée ou
/// fermée ; le `Veilleur` se retire seul quand il est détruit. `fermer` est appelée sur le fil
/// de veille : elle doit seulement demander la fermeture (lever un drapeau, réveiller la
/// fenêtre), jamais la faire elle-même.
///
/// ```no_run
/// use std::sync::Arc;
/// use std::sync::atomic::{AtomicBool, Ordering};
/// use interface_commune::volet::Veilleur;
///
/// let a_fermer = Arc::new(AtomicBool::new(false));
/// let drapeau = a_fermer.clone();
/// let veilleur = Veilleur::new(move || drapeau.store(true, Ordering::Release));
/// # let hwnd = 0isize;
/// // La fenêtre (son HWND) vient d'être montrée :
/// veilleur.activer(hwnd);
/// // À chaque image : `a_fermer.swap(false, Ordering::AcqRel)` dit de la fermer.
/// // Elle est cachée ou fermée :
/// veilleur.desactiver();
/// ```
pub struct Veilleur {
    veille: Arc<Veille>,
    fil: Option<std::thread::JoinHandle<()>>,
}

/// Le temps entre deux relevés de la souris (un clic dure bien plus longtemps).
pub const PAS_DE_VEILLE: Duration = Duration::from_millis(15);

impl Veilleur {
    /// Crée le veilleur (son fil dort tant que rien n'est surveillé). `fermer` : ce qu'il faut
    /// faire pour fermer la fenêtre quand un appui de souris tombe en dehors d'elle.
    pub fn new(fermer: impl Fn() + Send + 'static) -> Veilleur {
        let veille = Arc::new(Veille::default());
        let v2 = veille.clone();
        let fil = std::thread::Builder::new()
            .name("clic-en-dehors".into())
            .spawn(move || veiller_la_souris(&v2, &fermer))
            .ok();
        Veilleur { veille, fil }
    }

    /// La fenêtre `h` (son HWND) vient d'être montrée : surveiller les clics en dehors d'elle.
    /// Les appuis des [`GARDE`] premières millisecondes, et un bouton déjà tenu, ne comptent pas.
    pub fn activer(&self, h: isize) {
        self.veille.fenetre.store(h, Ordering::Release);
        self.veille.generation.fetch_add(1, Ordering::AcqRel);
        if let Some(f) = &self.fil {
            f.thread().unpark();
        }
    }

    /// La fenêtre est fermée ou cachée : plus rien à surveiller.
    pub fn desactiver(&self) {
        self.veille.fenetre.store(0, Ordering::Release);
    }
}

impl Drop for Veilleur {
    fn drop(&mut self) {
        self.veille.fin.store(true, Ordering::Release);
        self.veille.fenetre.store(0, Ordering::Release);
        if let Some(f) = &self.fil {
            f.thread().unpark();
        }
    }
}

fn veiller_la_souris(veille: &Veille, fermer: &dyn Fn()) {
    // La surveillance en cours : sa génération, les appuis déjà vus et son début.
    let mut suivi: Option<(u64, Appuis, Instant)> = None;
    while !veille.fin.load(Ordering::Acquire) {
        let generation = veille.generation.load(Ordering::Acquire);
        let h = veille.fenetre.load(Ordering::Acquire);
        if h == 0 {
            suivi = None;
            std::thread::park();
            continue;
        }
        if suivi.as_ref().is_none_or(|s| s.0 != generation) {
            suivi = Some((generation, Appuis::default(), Instant::now()));
        }
        if let Some((_, appuis, depuis)) = suivi.as_mut()
            && appuis.nouvel_appui(systeme::bouton_enfonce())
            && let (Some(p), Some(r)) = (systeme::position_souris(), systeme::rect_fenetre(h))
            && fermer_sur_appui(p, r, depuis.elapsed())
        {
            fermer();
        }
        std::thread::sleep(PAS_DE_VEILLE);
    }
}

struct Volet<'a> {
    logiciel: Arc<dyn Logiciel>,
    liens: Arc<Liens>,
    demandes: &'a Reception,
    apparence: Apparence,
    hwnd: Option<isize>,
    /// Windows accepte l'opacité de la fenêtre (fondu possible, préparation invisible).
    transparente: bool,
    /// La fenêtre est voilée (`systeme::voiler`) : toujours, sauf montrée pour de vrai.
    voilee: Option<bool>,
    etape: Etape,
    /// La taille du contenu de chaque surface (points), mesurée à chaque image.
    tailles: [egui::Vec2; 2],
    /// La hauteur que le volet ne dépasse pas (points), d'après `Logiciel::placement_volet`
    /// et la zone de travail de son écran ; `None` : aussi haut que son contenu.
    borne: Option<f32>,
    /// « Effets d'animation » de Windows, relu à chaque ouverture.
    effets: bool,
    a_eu_le_focus: bool,
    focus_redemande: bool,
    /// Le logiciel se ferme : on se ferme dès que la surface est cachée.
    sortie_voulue: Option<Demande>,
    /// La fenêtre se ferme pour de bon (la fermeture n'est pas annulée).
    fin_voulue: bool,

    sortie: Rc<RefCell<Sortie>>,
    creee_a: Instant,
    /// Un clic arrivé avant la préparation : montré dès qu'elle est finie.
    premiere: Option<Demande>,
    /// L'opacité posée à la dernière image (pour les mesures).
    vue: u8,
    /// Le filet « clic en dehors » (indépendant du focus).
    veilleur: Veilleur,
    /// Au début du dernier réveil, avant de reposer la marque : la fenêtre était-elle vue
    /// réduite (diagnostic des images au repos, [`ImagesAuRepos`]).
    marquee_au_reveil: Option<bool>,
    /// La dernière activité (ouverture, fermeture, autre fenêtre) : le repos commence
    /// [`CALME`] après (diagnostic des images au repos).
    activite_a: Instant,
    /// Les demandes laissées sans être lues à la fermeture de la fenêtre ont été notées.
    pas_lues_notees: bool,
}

impl Volet<'_> {
    fn dessinee(&self) -> Surface {
        match &self.etape {
            Etape::Preparation(1) => Surface::Menu,
            Etape::Preparation(_) | Etape::Cachee => Surface::Volet,
            Etape::MiseEnPlace { m, .. } | Etape::Montree { m, .. } => m.surface,
            Etape::Fermeture { surface, .. } => *surface,
        }
    }

    fn montree(&self) -> Option<Surface> {
        match &self.etape {
            Etape::MiseEnPlace { m, .. } | Etape::Montree { m, .. } => Some(m.surface),
            _ => None,
        }
    }

    /// Lit les demandes arrivées, sans attendre. Une demande lue en retard, ou laissée sans
    /// être lue parce que la fenêtre se ferme, est notée au journal (C-130).
    fn lire(&mut self, ctx: &egui::Context) {
        if let Some(attente) = self.demandes.attente() {
            if self.sortie_voulue.is_some() {
                if !self.pas_lues_notees {
                    self.pas_lues_notees = true;
                    noter(&self.logiciel, phrase_pas_lues_a_la_sortie(attente));
                }
                return;
            }
            if attente >= DEMANDE_OUBLIEE {
                noter(&self.logiciel, phrase_lue_en_retard(attente));
            }
        }
        while self.sortie_voulue.is_none() {
            match self.demandes.prendre() {
                Ok(Some(d)) => self.recevoir(ctx, d),
                Ok(None) => break,
                Err(()) => {
                    self.cacher_tout_de_suite(ctx);
                    self.sortir(ctx);
                    break;
                }
            }
        }
    }

    fn recevoir(&mut self, ctx: &egui::Context, d: Demande) {
        let mut suite = suite(&d, self.montree());
        if suite == Suite::Ignorer {
            suite = self.deja_montree(ctx);
        }
        match suite {
            Suite::Ignorer => {}
            Suite::Montrer(s) => {
                let Some(m) = Montrer::de(&d) else { return };
                // Une autre surface montrée, ou en train de se fermer : cachée tout de suite.
                self.cacher_tout_de_suite(ctx);
                if self.sortie_voulue.is_some() {
                    // Ce que la fermeture avait choisi demande une autre fenêtre.
                    self.sortir(ctx);
                    return;
                }
                let liens = &self.liens;
                liens.fermer.store(false, Ordering::Release);
                liens.mettre(Ouvert::Surface(s));
                self.a_eu_le_focus = false;
                self.focus_redemande = false;
                // Refait par le fil des fenêtres si la fenêtre est perdue avant de se montrer.
                liens.poser_en_cours(Some(d.clone()));
                self.sortie.borrow_mut().en_cours = Some(d);
                self.etape = Etape::MiseEnPlace { m, images: 0 };
                // Visible, mais encore invisible (opacité 0) : elle reçoit de quoi se
                // dessiner tout de suite.
                if let (Some(h), true) = (self.hwnd, self.transparente) {
                    systeme::transparente(h, 0);
                }
                self.vue = 0;
                if let Some(h) = self.hwnd {
                    // Plus marquée réduite : montrée, elle le serait en icône.
                    systeme::demarquer_reduite(h);
                }
                match (discret(), self.hwnd) {
                    (true, Some(h)) => systeme::montrer_sans_activer(h),
                    _ => ctx.send_viewport_cmd(ViewportCommand::Visible(true)),
                }
                ctx.request_repaint();
            }
            Suite::Parametres => {
                // Le volet ou le petit menu montré se ferme ; les Paramètres s'ouvrent à côté,
                // dans la même boucle.
                if let Etape::Montree { .. } = self.etape {
                    self.commencer_fermeture(ctx, None);
                } else if let Etape::MiseEnPlace { .. } = self.etape {
                    self.cacher_tout_de_suite(ctx);
                }
                let page = match d {
                    Demande::Parametres(p) => p,
                    _ => None,
                };
                ouvrir_parametres(&self.liens, &self.logiciel, page);
            }
            Suite::Sortir => {
                self.sortie_voulue = Some(d);
                if let Etape::Montree { .. } = self.etape {
                    self.commencer_fermeture(ctx, None);
                } else if !matches!(self.etape, Etape::Fermeture { .. }) {
                    self.cacher_tout_de_suite(ctx);
                    self.sortir(ctx);
                }
            }
        }
    }

    /// Une demande pour la surface déjà montrée ([`Suite::Ignorer`]) : jamais ignorée en
    /// silence (C-130). Encore en mise en place, elle est relancée : la fenêtre est montrée de
    /// nouveau et une image demandée (une ouverture restée en route, faute d'image, repart au
    /// clic suivant au lieu de l'attendre pour toujours). Dite montrée mais cachée pour Windows,
    /// elle est rouverte (rend [`Suite::Montrer`]). Montrée et visible, la demande est en double.
    /// Chaque cas est noté au journal.
    fn deja_montree(&mut self, ctx: &egui::Context) -> Suite {
        let (surface, mise_en_place, depuis) = match &self.etape {
            Etape::MiseEnPlace { m, .. } => (m.surface, true, m.recue.elapsed()),
            Etape::Montree { m, .. } => (m.surface, false, m.recue.elapsed()),
            _ => return Suite::Ignorer,
        };
        let visible = self.hwnd.is_some_and(|h| systeme::visible_et_style(h).0);
        let que_faire = deja_montree(mise_en_place, visible);
        noter(&self.logiciel, phrase_deja_montree(surface, que_faire, depuis));
        match que_faire {
            DejaMontree::Rien => Suite::Ignorer,
            DejaMontree::Relancer => {
                if let Some(h) = self.hwnd {
                    systeme::demarquer_reduite(h);
                    if discret() {
                        systeme::montrer_sans_activer(h);
                    } else {
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    }
                }
                ctx.request_repaint();
                Suite::Ignorer
            }
            DejaMontree::Rouvrir => {
                // Cachée sans fondu ; la demande l'ouvre de nouveau, en entier.
                self.cacher_tout_de_suite(ctx);
                Suite::Montrer(surface)
            }
        }
    }

    /// Cache la fenêtre tout de suite, sans fondu ; une fermeture en cours est finie (ce
    /// qu'elle avait choisi est fait).
    fn cacher_tout_de_suite(&mut self, ctx: &egui::Context) {
        match std::mem::replace(&mut self.etape, Etape::Cachee) {
            Etape::Fermeture { surface, puis, .. } => {
                self.cacher(ctx, surface);
                self.faire(puis);
            }
            Etape::MiseEnPlace { m, .. } | Etape::Montree { m, .. } => self.cacher(ctx, m.surface),
            autre => self.etape = autre,
        }
    }

    /// Cache la fenêtre (invisible pour la prochaine fois) ; plus rien n'est montré.
    fn cacher(&mut self, ctx: &egui::Context, surface: Surface) {
        self.veilleur.desactiver();
        // L'alerte d'un choix à confirmer ne survit pas au volet : rien n'a été confirmé.
        crate::alerte::retirer(ctx);
        if let Some(h) = self.hwnd {
            if self.transparente {
                systeme::transparente(h, 0);
            }
            systeme::cacher(h);
        }
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        // La fermeture est une activité : ses images ne sont pas du repos ([`CALME`]).
        self.activite_a = Instant::now();
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        let liens = &self.liens;
        liens.mettre(Ouvert::Rien);
        if let Ok(mut f) = liens.ferme_a.lock() {
            *f = Some((Instant::now(), surface));
        }
        self.sortie.borrow_mut().en_cours = None;
        liens.poser_en_cours(None);
        self.etape = Etape::Cachee;
    }

    /// Au repos (cachée, aucune autre fenêtre ouverte ni à faire), la fenêtre est marquée
    /// réduite : eframe ne fait plus que sa logique à chaque réveil (demandes lues, aucun
    /// dessin ni échange des tampons ; voir `systeme::marquer_reduite`). Reposée à chaque
    /// réveil : winit retire la marque quand il change un réglage de la fenêtre. Retirée avant
    /// de la montrer ([`Volet::recevoir`]) ; une autre fenêtre à ouvrir garde ses images
    /// (`RequestPaintWhileHidden`). Rend `true` si la fenêtre est au repos.
    fn sans_dessin_au_repos(&self) -> bool {
        if let (Etape::Cachee, Some(h)) = (&self.etape, self.hwnd)
            && self.sortie_voulue.is_none()
            && self.liens.autres.cles().is_empty()
            && !self.liens.autres.a_faire()
        {
            systeme::marquer_reduite(h);
            return true;
        }
        false
    }

    /// Une image complète alors que rien n'est ouvert : comptée par cause ([`ImagesAuRepos`])
    /// et notée au journal la 1re, la 10e, la 100e… fois, avec l'état de la fenêtre.
    fn diagnostiquer_le_repos(&mut self) {
        if matches!(self.etape, Etape::Preparation(_))
            || self.liens.ouvert() != Ouvert::Rien
            || !self.liens.autres.cles().is_empty()
            || self.liens.autres.a_faire()
        {
            self.activite_a = Instant::now();
            return;
        }
        let visible = self.hwnd.is_some_and(|h| systeme::visible_et_style(h).0);
        let cachee = matches!(self.etape, Etape::Cachee);
        let calme = self.activite_a.elapsed();
        if cachee && visible {
            // L'image qui cache la fenêtre : la fermeture se finit.
            self.activite_a = Instant::now();
        }
        let Some((rang, cause)) = cause_au_repos(cachee, self.marquee_au_reveil, visible, calme) else {
            return;
        };
        let Some(compte) = AU_REPOS.get(rang) else { return };
        let n = compte.fetch_add(1, Ordering::AcqRel).saturating_add(1);
        if a_noter(n) {
            let (visible, style) = self.hwnd.map(systeme::visible_et_style).unwrap_or((false, 0));
            noter(
                &self.logiciel,
                format!(
                    "Volet au repos : image complète n° {n} ({cause}) ; étape {}, visible {visible}, \
                     style 0x{style:08x}, marquée au réveil {:?}, autres fenêtres à faire {}.",
                    nom_etape(&self.etape),
                    self.marquee_au_reveil,
                    self.liens.autres.a_faire()
                ),
            );
        }
    }

    /// Rend la main au fil des fenêtres (la fenêtre est déjà cachée) : fin du programme, les
    /// autres fenêtres se ferment avec elle.
    fn sortir(&mut self, ctx: &egui::Context) {
        self.fin_voulue = true;
        self.liens.surface_prete.store(0, Ordering::Release);
        self.liens.autres.racine(0);
        self.demandes.racine(0);
        self.sortie.borrow_mut().suite = self.sortie_voulue.take();
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Fait ce que l'utilisateur a choisi, une fois la fenêtre cachée. N'attend jamais (le
    /// service et le fil des recherches sont prévenus par leur file, sans attente).
    fn faire(&mut self, choisi: Option<Choisi>) {
        match faire(choisi, &self.logiciel) {
            Some(Demande::Parametres(page)) => ouvrir_parametres(&self.liens, &self.logiciel, page),
            Some(d) => {
                self.sortie_voulue.get_or_insert(d);
            }
            None => {}
        }
    }

    fn preparer(&mut self, ctx: &egui::Context, n: u8) {
        if n == 0
            && let Some(h) = self.hwnd
        {
            systeme::habiller(h, self.apparence.palette.sombre);
            self.transparente = systeme::transparente(h, 0);
        }
        if n < 2 {
            self.etape = Etape::Preparation(n + 1);
            ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
            return;
        }
        self.etape = Etape::Cachee;
        if self.transparente
            && let Some(h) = self.hwnd
        {
            if crate::signe::ecouter(h) {
                self.liens.surface_a_l_ecoute.store(h, Ordering::Release);
            }
            self.liens.surface_prete.store(h, Ordering::Release);
            self.liens.autres.racine(h);
            self.demandes.racine(h);
        }
        let duree = self.creee_a.elapsed();
        let premiere = !DEJA_PREPAREE.swap(true, Ordering::AcqRel);
        if premiere || duree > LENTE {
            let fondu = if self.transparente {
                ""
            } else {
                " ; Windows refuse l'opacité de la fenêtre : ni fondu ni réveil immédiat"
            };
            noter(
                &self.logiciel,
                format!(
                    "Volet et petit menu préparés au repos en {} ms{fondu}.",
                    duree.as_millis()
                ),
            );
        }
        // Les demandes arrivées avant et pendant la préparation.
        if let Some(d) = self.premiere.take() {
            self.recevoir(ctx, d);
        }
        self.lire(ctx);
        if let Etape::Cachee = self.etape {
            self.cacher_apres_preparation();
        }
    }

    /// La préparation finie sans rien à montrer : la fenêtre est cachée pour Windows dans cette
    /// image même. eframe la montre d'office après sa première image
    /// (`window.set_visible(true)`), et la préparation ne la gardait que voilée et à opacité 0 :
    /// elle restait visible pour Windows (`IsWindowVisible` ; `Process.MainWindowHandle` d'un
    /// autre programme la trouvait) jusqu'à ce qu'une image suivante, si elle venait, la cache
    /// (branche « cachée » du dessin) ; une image retenue (un logiciel lent à rendre son état)
    /// la laissait visible tout ce temps.
    ///
    /// Repris de [`Volet::cacher`] : le masquage tout de suite (`SW_HIDE`), puis la marque
    /// « réduite » ([`Volet::sans_dessin_au_repos`]) ; voile et opacité 0 restent. Laissé de
    /// côté : la demande `Visible(false)` à winit, essayée et mesurée
    /// (`examples/mesure_ouverture.rs`) : winit réécrit alors le style de la fenêtre cachée à sa
    /// place de création, et, en mode discret, chaque ouverture suivante y revenait (une image
    /// de mise en place de plus, environ 3 ms) ; sans elle, winit garde, jusqu'à la première
    /// fermeture, l'état d'avant la correction (il la croit visible), et la branche « cachée »
    /// du dessin la recache si un changement de style lui rendait `WS_VISIBLE`. Laissé aussi,
    /// sans objet avant toute ouverture : le veilleur (jamais activé), l'alerte (jamais
    /// montrée), le focus, `ferme_a` (il ferait prendre le premier clic pour un second clic qui
    /// referme) et la demande en cours (rien n'a été montré).
    fn cacher_apres_preparation(&mut self) {
        if let Some(h) = self.hwnd {
            systeme::cacher(h);
        }
        let _ = self.sans_dessin_au_repos();
    }

    /// L'opacité de la fenêtre pour cette image de l'animation (elle ne bouge pas : posée
    /// une fois à sa place).
    fn opacite(&mut self, h: isize, image: theme::Image) {
        self.vue = image.opacite;
        if self.transparente {
            systeme::transparente(h, image.opacite);
        }
    }

    /// La place de la fenêtre (pixels), d'après l'écran de l'icône ; `ppp` : l'échelle de cet
    /// écran (pixels par point), pour l'écart choisi par le logiciel.
    fn place(&self, m: &Montrer, taille: [i32; 2], ppp: f32) -> Option<[i32; 2]> {
        let (e, t) = systeme::ecran_autour(m.ancre[0], m.ancre[1])?;
        let r = match m.surface {
            Surface::Volet => self.logiciel.placement_volet().placer(m.icone, taille, e, t, ppp),
            Surface::Menu => placer_au_point(m.ancre, m.icone, taille, e, t, 8),
        };
        Some([r[0], r[1]])
    }

    /// La hauteur que le volet ne dépasse pas à cette image (points) : la hauteur maximale du
    /// logiciel, bornée par la zone de travail de l'écran de l'icône dès qu'il est connu.
    fn borner(&mut self, ctx: &egui::Context) {
        let placement = self.logiciel.placement_volet();
        self.borne = match &self.etape {
            Etape::MiseEnPlace { m, .. } | Etape::Montree { m, .. } => {
                match systeme::ecran_autour(m.ancre[0], m.ancre[1]) {
                    Some((_, t)) => placement.hauteur_max_points(t, ctx.pixels_per_point()),
                    None => placement.hauteur_max,
                }
            }
            // Pendant le fondu de fermeture : la même qu'à l'ouverture.
            Etape::Fermeture { .. } => self.borne,
            Etape::Preparation(_) | Etape::Cachee => placement.hauteur_max,
        }
        .filter(|h| h.is_finite());
    }

    /// La taille voulue (pixels) ; `None` si la fenêtre l'a déjà (à un pixel près).
    fn taille_a_changer(&self, ctx: &egui::Context, h: isize, surface: Surface) -> Option<egui::Vec2> {
        let ppp = ctx.pixels_per_point();
        let voulue = self.tailles[rang(surface)];
        let px = [(voulue.x * ppp).round() as i32, (voulue.y * ppp).round() as i32];
        match systeme::taille_fenetre(h) {
            Some(t) if (t[0] - px[0]).abs() <= 1 && (t[1] - px[1]).abs() <= 1 => None,
            _ => Some(voulue),
        }
    }

    /// Montrée encore invisible : d'abord sur le bon écran (elle prend son échelle), puis à
    /// la bonne taille, puis à sa place ; alors l'animation commence. Une étape par image,
    /// seulement si elle est nécessaire.
    fn mettre_en_place(&mut self, ctx: &egui::Context, m: Montrer, images: u8) {
        let images = images.saturating_add(1);
        if self.liens.fermer.swap(false, Ordering::AcqRel) {
            // Un nouveau clic sur l'icône avant même l'apparition : on n'ouvre pas. Noté au
            // journal (C-130) : sans cela, un clic « perdu » ne laissait aucune trace.
            noter(
                &self.logiciel,
                phrase_ouverture_annulee(m.surface, images - 1, m.recue.elapsed()),
            );
            self.cacher(ctx, m.surface);
            return;
        }
        let Some(h) = self.hwnd else {
            noter(
                &self.logiciel,
                "Ouverture impossible : la fenêtre du volet n'a pas de fenêtre Windows.".into(),
            );
            self.cacher(ctx, m.surface);
            return;
        };
        if images == 1 {
            self.effets = systeme::effets_d_animation();
            if self.apparence.relire(ctx) {
                systeme::habiller(h, self.apparence.palette.sombre);
            }
            let voulu = systeme::ecran_autour(m.ancre[0], m.ancre[1]);
            let ici = systeme::rect_fenetre(h)
                .map(centre)
                .and_then(|c| systeme::ecran_autour(c[0], c[1]));
            if let Some((e, t)) = voulu
                && ici.map(|i| i.0) != Some(e)
            {
                systeme::deplacer(h, t[0] + 8, t[1] + 8, true);
                self.etape = Etape::MiseEnPlace { m, images };
                ctx.request_repaint();
                return;
            }
        }
        if images < 8
            && let Some(taille) = self.taille_a_changer(ctx, h, m.surface)
        {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(taille));
            self.etape = Etape::MiseEnPlace { m, images };
            ctx.request_repaint();
            return;
        }
        let taille = systeme::taille_fenetre(h).unwrap_or([1, 1]);
        let place = self.place(&m, taille, ctx.pixels_per_point()).unwrap_or_else(|| {
            let r = systeme::rect_fenetre(h).unwrap_or_default();
            [r[0], r[1]]
        });
        // À sa place, déjà visible (jamais une première image transparente), avant que le
        // voile se lève à la fin de cette image.
        systeme::deplacer(h, place[0], place[1], true);
        self.opacite(h, theme::ouverture(0, self.effets));
        if !discret() {
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            systeme::premier_plan(h);
        }
        let maintenant = Instant::now();
        let mesure = Mesure {
            attente: m.recue.saturating_duration_since(m.clic),
            mise_en_place: maintenant.saturating_duration_since(m.recue),
            images,
        };
        self.liens.poser_en_cours(None);
        let premiere = !DEJA_OUVERTE[rang(m.surface)].swap(true, Ordering::AcqRel);
        if mesure.a_noter(premiere) {
            noter(&self.logiciel, mesure.phrase(m.surface, premiere));
        }
        // Le filet « clic en dehors », qui ne dépend pas du focus (jamais en essai discret :
        // la fenêtre n'y est pas montrée pour de vrai).
        if !discret() {
            self.veilleur.activer(h);
        }
        self.etape = Etape::Montree {
            m,
            debut: maintenant,
            anime: Duration::ZERO,
            derniere: maintenant,
            presentee: false,
            finie: false,
            replacer: false,
            garde: Garde::default(),
        };
        ctx.request_repaint();
    }

    fn commencer_fermeture(&mut self, ctx: &egui::Context, puis: Option<Choisi>) {
        let surface = match &self.etape {
            Etape::Montree { m, .. } | Etape::MiseEnPlace { m, .. } => m.surface,
            _ => return,
        };
        self.veilleur.desactiver();
        self.etape = Etape::Fermeture {
            surface,
            debut: Instant::now(),
            puis,
        };
        self.fermer_pas_a_pas(ctx);
    }

    fn fermer_pas_a_pas(&mut self, ctx: &egui::Context) {
        let Etape::Fermeture {
            surface,
            debut,
            ref puis,
        } = self.etape
        else {
            return;
        };
        let ms = u32::try_from(debut.elapsed().as_millis()).unwrap_or(u32::MAX);
        let image = theme::fermeture(ms, self.effets);
        if image.finie {
            let puis = puis.clone();
            self.cacher(ctx, surface);
            self.faire(puis);
            if self.sortie_voulue.is_some() {
                self.sortir(ctx);
            } else {
                // Les demandes arrivées pendant le fondu.
                self.lire(ctx);
            }
        } else {
            if let (Some(h), true) = (self.hwnd, self.transparente) {
                systeme::transparente(h, image.opacite);
            }
            ctx.request_repaint_after(IMAGE_DE_FONDU);
        }
    }

    /// Montrée : l'animation, le clavier, la fermeture.
    fn montree_image(&mut self, ui: &mut egui::Ui, action: Option<Choisi>) {
        let ctx = ui.ctx().clone();
        let Etape::Montree {
            m,
            debut,
            anime,
            derniere,
            presentee,
            finie,
            replacer,
            garde,
        } = self.etape
        else {
            return;
        };
        let Some(h) = self.hwnd else { return };
        // Cette image commence quand la précédente a été échangée (SwapBuffers) : l'écart dit
        // si l'écran a fait attendre.
        let maintenant = Instant::now();
        let ecart = maintenant.saturating_duration_since(derniere);
        if !presentee {
            // La première image montrée vient d'être présentée : le vrai délai du clic à
            // l'écran.
            let delai = maintenant.saturating_duration_since(m.clic);
            if delai > LENTE {
                noter(
                    &self.logiciel,
                    format!(
                        "{} présenté à l'écran {} ms après le clic (l'échange de sa première image a pris {} ms).",
                        quoi(m.surface),
                        delai.as_millis(),
                        ecart.as_millis()
                    ),
                );
            }
        } else if !finie && ecart > BLOQUEE {
            noter(
                &self.logiciel,
                format!(
                    "{} : une image de l'ouverture bloquée {} ms (échange des tampons).",
                    quoi(m.surface),
                    ecart.as_millis()
                ),
            );
        }
        let anime = if presentee { avancer(anime, ecart) } else { anime };
        if let Etape::Montree {
            anime: a,
            derniere: d,
            presentee: p,
            ..
        } = &mut self.etape
        {
            *a = anime;
            *d = maintenant;
            *p = true;
        }
        if !finie {
            let ms = u32::try_from(anime.as_millis()).unwrap_or(u32::MAX);
            let image = theme::ouverture(ms, self.effets);
            self.opacite(h, image);
            if let Etape::Montree { finie, .. } = &mut self.etape {
                *finie = image.finie;
            }
            if !image.finie {
                ctx.request_repaint_after(IMAGE_DE_FONDU);
            }
        } else if let Some(taille) = self.taille_a_changer(&ctx, h, m.surface) {
            // Le contenu a changé (un état, un message) : nouvelle taille, puis nouvelle place.
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(taille));
            if let Etape::Montree { replacer, .. } = &mut self.etape {
                *replacer = true;
            }
        } else if replacer {
            let taille = systeme::taille_fenetre(h).unwrap_or([1, 1]);
            if let Some(p) = self.place(&m, taille, ctx.pixels_per_point()) {
                systeme::deplacer(h, p[0], p[1], true);
                if let Etape::Montree { replacer, .. } = &mut self.etape {
                    *replacer = false;
                }
            }
        }

        // Clavier : Échap pour fermer ; les flèches passent d'une ligne à l'autre (elles sont
        // changées en Tab avant egui : `raw_input_hook`).
        let echap = ui.input(|i| i.key_pressed(Key::Escape));
        let focus = ui.input(|i| i.viewport().focused);
        if focus == Some(true) {
            self.a_eu_le_focus = true;
        } else if !self.a_eu_le_focus
            && !self.focus_redemande
            && !discret()
            && debut.elapsed() > Duration::from_millis(300)
        {
            // Windows n'a pas donné le focus : un seul nouvel essai (sans focus, un clic à
            // côté ne fermerait pas la fenêtre).
            self.focus_redemande = true;
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            systeme::premier_plan(h);
        }
        let perdu = self.a_eu_le_focus && focus == Some(false);
        let demande = self.liens.fermer.swap(false, Ordering::AcqRel);
        // Les premiers instants : un clic ou une touche ne choisit rien (Échap ferme quand
        // même).
        let mut garde = garde;
        let tenu = ui.input(|i| i.pointer.any_down() || !i.keys_down.is_empty());
        let action = garde.filtrer(action, debut.elapsed(), tenu);
        if let Etape::Montree { garde: g, .. } = &mut self.etape {
            *g = garde;
        }
        if !garde.levee() {
            // Une image de plus quand la garde peut se lever, même sans geste.
            let depuis = debut.elapsed();
            let prochaine = if depuis < GARDE { GARDE } else { GARDE_MAX };
            ctx.request_repaint_after(prochaine.saturating_sub(depuis));
        }
        if echap || perdu || demande {
            self.commencer_fermeture(&ctx, None);
        } else if action.is_some() {
            self.commencer_fermeture(&ctx, action);
        }
    }
}

/// Le plus long pas de l'animation d'une image à la suivante : une image d'un écran à 50 Hz.
/// Une image en retard (écran qui fait attendre) avance l'animation d'un pas seulement :
/// l'ouverture se joue toujours en entier, jamais d'un coup à la fin.
const PAS_MAX: Duration = Duration::from_millis(20);
/// Une image de l'ouverture plus longue que ce temps est notée au journal.
const BLOQUEE: Duration = Duration::from_millis(100);

/// L'animation jouée après une image de plus, arrivée `ecart` après la précédente.
fn avancer(anime: Duration, ecart: Duration) -> Duration {
    anime + ecart.min(PAS_MAX)
}

fn quoi(s: Surface) -> &'static str {
    match s {
        Surface::Volet => "Volet",
        Surface::Menu => "Petit menu",
    }
}

/// Les flèches haut et bas passent d'une ligne à l'autre, comme Tab et Maj+Tab : elles sont
/// changées en Tab avant qu'egui lise les touches. (Demander le changement de focus après le
/// dessin d'une image ne fait rien : egui l'efface au début de l'image suivante, et il écrase
/// aussi la recherche « vers le bas » qu'il faisait lui-même : les flèches ne servaient à
/// rien. Un essai avec de vraies touches fabriquées l'a montré.)
pub fn fleches_en_tab(events: &mut [egui::Event]) {
    for e in events {
        if let egui::Event::Key { key, modifiers, .. } = e
            && !modifiers.any()
        {
            match *key {
                Key::ArrowDown => *key = Key::Tab,
                Key::ArrowUp => {
                    *key = Key::Tab;
                    modifiers.shift = true;
                }
                _ => {}
            }
        }
    }
}

impl eframe::App for Volet<'_> {
    fn raw_input_hook(&mut self, _ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        fleches_en_tab(&mut raw_input.events);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        couleur(self.apparence.palette.fond_menu).to_normalized_gamma_f32()
    }

    /// Appelé avant chaque image, et seul quand la fenêtre est vue réduite (cachée au repos,
    /// [`Volet::sans_dessin_au_repos`]) : lit les demandes.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        REVEILS_DE_LA_LOGIQUE.fetch_add(1, Ordering::AcqRel);
        crate::sonde::battement();
        crate::sonde::etape("volet : début de l'image");
        self.marquee_au_reveil = self.hwnd.map(systeme::vue_reduite);
        if self.liens.quitter.load(Ordering::Acquire) {
            self.cacher_tout_de_suite(ctx);
            self.sortie_voulue = None;
            self.sortir(ctx);
            return;
        }
        if let Etape::Preparation(_) = self.etape {
            // Une fenêtre cachée n'est dessinée que sur demande ; les demandes attendent la
            // fin de la préparation. Pendant un réveil de Windows, la préparation attend.
            match crate::reprise::attente_avant_dessin() {
                Some(d) => ctx.request_repaint_after(d),
                None => {
                    ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
                    ctx.request_repaint();
                }
            }
            return;
        }
        self.lire(ctx);
        if let Some(dans) = self.liens.autres.prochaine_image() {
            // Une autre fenêtre à ouvrir, à amener devant ou à fermer : il faut une image
            // complète, même la fenêtre principale cachée (sans fenêtre visible, egui n'en
            // ferait aucune). Une création ratée attend son nouvel essai. Pendant un réveil
            // de Windows (`crate::reprise`), aucune image complète : OpenGL et SwapBuffers
            // ont bloqué ce fil plus d'une minute au sortir d'une veille.
            let dans = match crate::reprise::attente_avant_dessin() {
                Some(r) => dans.max(r),
                None => dans,
            };
            if dans.is_zero() {
                ctx.send_viewport_cmd(ViewportCommand::RequestPaintWhileHidden);
                ctx.request_repaint();
                // Cette image est attendue (elle bat elle-même) : perdue, la sonde la redemande.
                crate::sonde::attendre_le_fil(crate::fenetres::FIL_DES_FENETRES);
            } else {
                // Une création différée est reprise par un réveil par message, jamais par
                // une repeinture hors du contexte de winit (la fenêtre ne pourrait pas être
                // créée) : voir `AutresFenetres::reveiller_dans`.
                self.liens.autres.reveiller_dans(dans);
            }
        }
        if self.sans_dessin_au_repos() {
            // Plus rien à faire jusqu'au prochain réveil (eframe ne fait aucune image d'une
            // fenêtre marquée réduite ; s'il en fait une quand même, `ui` rebat) : la sonde ne
            // dit pas ce fil bloqué et ne le réveille plus.
            crate::sonde::au_repos();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let image = IMAGES_DESSINEES.fetch_add(1, Ordering::AcqRel);
        if mesure_due(image) {
            mesurer_egui(ui.ctx());
        }
        // Une image complète suit la logique (qui a pu dire le fil au repos) : le dessin,
        // OpenGL et l'échange des tampons restent surveillés.
        crate::sonde::battement();
        crate::sonde::etape("volet : dessin de l'image");
        let ctx = ui.ctx().clone();
        if self.hwnd.is_none() {
            self.hwnd = hwnd_de(frame);
        }
        if ui.input(|i| i.viewport().close_requested()) && !self.fin_voulue {
            // Alt+F4 sur le volet ou le petit menu : il se ferme, la boucle (et les autres
            // fenêtres) restent.
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if let Etape::Montree { .. } = self.etape {
                self.commencer_fermeture(&ctx, None);
            }
        }
        if self.apparence.suivre(&ctx)
            && let Some(h) = self.hwnd
        {
            systeme::habiller(h, self.apparence.palette.sombre);
        }
        self.diagnostiquer_le_repos();
        let surface = self.dessinee();
        let observee = match &self.etape {
            Etape::MiseEnPlace { m, .. } => Some((m.clic, true)),
            Etape::Montree { m, finie: false, .. } => Some((m.clic, false)),
            _ => None,
        };
        let p = self.apparence.palette.clone();
        let logiciel = self.logiciel.clone();
        if surface == Surface::Volet
            && matches!(self.etape, Etape::MiseEnPlace { .. } | Etape::Montree { .. })
            && let Some(cle) = self.liens.prendre_alerte()
        {
            // Le logiciel a ouvert le volet sur l'alerte d'un choix (`Poste::ouvrir_volet`).
            crate::alerte::montrer(&ctx, &cle);
        }
        self.borner(&ctx);
        let (action, taille) = surface::dessiner_borne(ui, &p, surface, &*logiciel, self.borne);
        self.tailles[rang(surface)] = taille;
        match self.etape.clone() {
            Etape::Preparation(n) => self.preparer(&ctx, n),
            Etape::Cachee => {
                // Montrée sans demande (le fil principal l'a réveillée pour rien) : cachée.
                if let Some(h) = self.hwnd {
                    systeme::cacher(h);
                }
                let _ = self.sans_dessin_au_repos();
            }
            Etape::MiseEnPlace { m, images } => self.mettre_en_place(&ctx, m, images),
            Etape::Montree { .. } => self.montree_image(ui, action),
            Etape::Fermeture { .. } => self.fermer_pas_a_pas(&ctx),
        }
        // Voilée tant qu'elle n'est pas ouverte pour de bon : eframe montre d'office une
        // fenêtre à sa première image, même préparée cachée. Fait avant la fin de l'image,
        // donc avant que la demande de la montrer soit appliquée.
        crate::sonde::etape("volet : voile et fenêtre (appels à Windows)");
        if let Some((clic, mise_en_place)) = observee
            && discret()
            && let Ok(mut o) = OBSERVATEUR.lock()
            && let Some(f) = o.as_mut()
        {
            let finie = matches!(self.etape, Etape::Montree { finie: true, .. });
            f(ImageVue {
                surface,
                depuis_clic: clic.elapsed(),
                mise_en_place: mise_en_place && !matches!(self.etape, Etape::Montree { .. }),
                opacite: self.vue,
                finie,
            });
        }
        let voile = voilee(&self.etape) || discret();
        if let Some(h) = self.hwnd
            && self.voilee != Some(voile)
            && systeme::voiler(h, voile)
        {
            self.voilee = Some(voile);
        }
        // Les Paramètres et les autres fenêtres, à chaque image de la fenêtre principale
        // (une fenêtre qui n'y est pas dessinée est détruite par egui).
        crate::sonde::etape("autres fenêtres : création, dessin, destruction");
        self.liens.autres.montrer(&ctx, &p);
        // La suite est à eframe : dessin OpenGL et échange des tampons (SwapBuffers).
        crate::sonde::etape("volet : après le dessin, OpenGL et SwapBuffers");
    }
}

/// La fenêtre du volet est-elle voilée à cette étape ? Oui, sauf montrée pour de vrai
/// (animation d'ouverture, attente d'un choix, fermeture).
fn voilee(e: &Etape) -> bool {
    !matches!(e, Etape::Montree { .. } | Etape::Fermeture { .. })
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
        .with_inner_size([LARGEUR, 300.0])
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
            if let Ok(mut c) = liens2.contexte.lock() {
                *c = Some(cc.egui_ctx.clone());
            }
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
                tailles: [egui::vec2(LARGEUR, 300.0), egui::vec2(LARGEUR_MENU, 200.0)],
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

    /// La toute première mesure compte déjà l'atlas des polices : un logiciel lent, ou qui
    /// dessine peu, n'en aura pas d'autre avant longtemps.
    #[test]
    fn la_premiere_mesure_compte_les_polices() {
        let ctx = egui::Context::default();
        for image in 0..2 {
            let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| {
                if mesure_due(image) {
                    mesurer_egui(ui.ctx());
                }
            });
            sortie.textures_delta.clear();
        }
        let mesure = memoire_egui();
        assert!(mesure.octets_textures > 0, "{mesure:?}");
    }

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

    /// Flèche bas = Tab, flèche haut = Maj+Tab ; les autres touches et les touches avec un
    /// modificateur ne changent pas.
    #[test]
    fn les_fleches_deviennent_tab() {
        let touche = |key, shift| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers {
                shift,
                ..Default::default()
            },
        };
        let mut e = vec![
            touche(Key::ArrowDown, false),
            touche(Key::ArrowUp, false),
            touche(Key::ArrowDown, true),
            touche(Key::Escape, false),
        ];
        fleches_en_tab(&mut e);
        let lire = |e: &egui::Event| match e {
            egui::Event::Key { key, modifiers, .. } => (*key, modifiers.shift),
            _ => unreachable!(),
        };
        assert_eq!(lire(&e[0]), (Key::Tab, false));
        assert_eq!(lire(&e[1]), (Key::Tab, true));
        assert_eq!(lire(&e[2]), (Key::ArrowDown, true));
        assert_eq!(lire(&e[3]), (Key::Escape, false));
    }

    /// Volet, petit menu et Paramètres sans synchronisation verticale : avec elle, le fil des
    /// fenêtres restait bloqué dans SwapBuffers pendant des minutes après le retrait d'un
    /// écran (il passait à un autre PC), et rien ne s'ouvrait plus.
    #[test]
    fn fenetres_sans_synchronisation_verticale() {
        let o = options(egui::ViewportBuilder::default());
        assert!(!o.glow_options.vsync, "SwapBuffers ne doit pas attendre l'écran");
        // Les fondus se cadencent eux-mêmes, sans tourner à vide.
        assert!(IMAGE_DE_FONDU >= Duration::from_millis(10));
        assert!(IMAGE_DE_FONDU <= Duration::from_millis(20));
    }

    /// Préparée, cachée ou en train de se mettre en place : voilée (eframe la montre d'office
    /// à sa première image, et winit lui retire son opacité 0). Le voile ne se lève qu'à
    /// l'ouverture pour de vrai, et revient à la fermeture.
    #[test]
    fn voilee_sauf_montree_pour_de_vrai() {
        let maintenant = Instant::now();
        let m = Montrer {
            surface: Surface::Volet,
            icone: [0, 0, 16, 16],
            ancre: [8, 8],
            clic: maintenant,
            recue: maintenant,
        };
        assert!(voilee(&Etape::Preparation(0)));
        assert!(voilee(&Etape::Preparation(2)));
        assert!(voilee(&Etape::Cachee));
        assert!(voilee(&Etape::MiseEnPlace { m, images: 1 }));
        assert!(!voilee(&Etape::Montree {
            m,
            debut: maintenant,
            anime: Duration::ZERO,
            derniere: maintenant,
            presentee: false,
            finie: false,
            replacer: false,
            garde: Garde::default(),
        }));
        assert!(!voilee(&Etape::Fermeture {
            surface: Surface::Menu,
            debut: maintenant,
            puis: None,
        }));
    }

    /// Après un retard de l'écran (une image échangée 300 ms trop tard), l'animation ne saute
    /// pas à la fin : elle n'avance que d'un pas, et se joue ensuite en entier.
    #[test]
    fn un_retard_ne_fait_pas_sauter_l_animation() {
        let retard = avancer(Duration::ZERO, Duration::from_millis(300));
        assert_eq!(retard, PAS_MAX);
        let ms = u32::try_from(retard.as_millis()).unwrap_or(u32::MAX);
        assert!(!theme::ouverture(ms, true).finie);
        // Des images régulières à 60 Hz : finie en 5 ou 6 images, comme prévu.
        let mut anime = Duration::ZERO;
        let mut images = 0;
        while !theme::ouverture(u32::try_from(anime.as_millis()).unwrap_or(u32::MAX), true).finie {
            anime = avancer(anime, Duration::from_micros(16_667));
            images += 1;
        }
        assert!((5..=6).contains(&images), "{images}");
    }

    /// Les images de la fermeture (cachée encore visible, puis tout ce qui suit de près une
    /// activité) ne sont pas du repos ; passé le calme, toute image d'une fenêtre cachée et
    /// invisible l'est, marquée ou non, comme toute image hors de l'étape « cachée ».
    #[test]
    fn images_de_fermeture_hors_du_repos() {
        let tot = CALME - Duration::from_millis(1);
        for calme in [Duration::ZERO, tot, CALME, Duration::from_secs(60)] {
            for marquee in [None, Some(false), Some(true)] {
                assert_eq!(cause_au_repos(true, marquee, true, calme), None, "{marquee:?}");
            }
        }
        for calme in [Duration::ZERO, tot] {
            for marquee in [None, Some(false), Some(true)] {
                for (cachee, visible) in [(true, false), (false, false), (false, true)] {
                    let cause = cause_au_repos(cachee, marquee, visible, calme);
                    assert_eq!(cause, None, "{cachee} {marquee:?} {visible} {calme:?}");
                }
            }
        }
        for calme in [CALME, Duration::from_secs(60)] {
            let rang =
                |cachee, marquee, visible| cause_au_repos(cachee, marquee, visible, calme).map(|c| c.0);
            assert_eq!(rang(true, Some(true), false), Some(1));
            assert_eq!(rang(true, Some(false), false), Some(0));
            assert_eq!(rang(true, None, false), Some(0));
            for marquee in [None, Some(false), Some(true)] {
                assert_eq!(rang(false, marquee, false), Some(2));
                assert_eq!(rang(false, marquee, true), Some(2));
            }
        }
    }

    #[test]
    fn images_au_repos_notees_aux_puissances_de_dix() {
        for n in [1, 10, 100, 1_000, 1_000_000] {
            assert!(a_noter(n), "{n}");
        }
        for n in [0, 2, 9, 11, 99, 101, 999] {
            assert!(!a_noter(n), "{n}");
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
        const { assert!(theme::OUVERTURE_FONDU_MS <= 100) };
        // « Effets d'animation » coupés : opaque tout de suite.
        assert_eq!(theme::ouverture(0, false).opacite, 255);
        assert!(theme::ouverture(0, false).finie);
    }
}
