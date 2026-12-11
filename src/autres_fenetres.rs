//! Les autres fenêtres du logiciel, ouvertes et fermées **dans la boucle de fenêtres de la
//! bibliothèque**.
//!
//! winit 0.30 n'accepte qu'une boucle de fenêtres par programme : une deuxième, créée dans un
//! autre fil, échoue (« EventLoop can't be recreated »). La bibliothèque garde donc une seule
//! boucle, toute la vie du logiciel, dont la fenêtre principale est celle du volet (cachée au
//! repos) ; chaque autre fenêtre (les Paramètres, une fenêtre simple, une fenêtre de lecture…)
//! y est une fenêtre de plus d'egui (un « viewport » immédiat), dessinée pendant l'image de la
//! fenêtre principale.
//!
//! Pour un logiciel, depuis n'importe quel fil :
//!
//! ```no_run
//! # fn exemple(fenetres: interface_commune::autres_fenetres::AutresFenetres) {
//! use interface_commune::autres_fenetres::{Cadre, Contenu, Ouverture};
//! struct Bonjour;
//! impl Contenu for Bonjour {
//!     fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
//!         egui::CentralPanel::default().show(ui, |ui| {
//!             if ui.button("Fermer").clicked() {
//!                 cadre.fermer();
//!             }
//!         });
//!     }
//! }
//! fenetres.ouvrir("bonjour", Ouverture::new("Bonjour", [320.0, 160.0]), Bonjour);
//! // … plus tard, depuis n'importe où :
//! fenetres.fermer("bonjour");
//! # }
//! ```
//!
//! Chaque fenêtre s'ouvre **cachée**, se dessine deux fois, puis se montre : jamais une
//! fenêtre vide ni un éclair blanc. Elle suit le thème de Windows (barre de titre sombre,
//! coins arrondis). Elle se ferme par sa croix, Alt+F4, [`Cadre::fermer`] ou
//! [`AutresFenetres::fermer`] ; [`Contenu::fermee`] reçoit alors sa place, à retenir.
//!
//! **Fenêtre gardée** (C-131) : fermée, la fenêtre de Windows n'est pas détruite mais cachée et
//! gardée ([`GARAGE_MAX`] au plus) ; la prochaine ouverture de la même clé, de la même forme
//! ([`Ouverture::meme_forme`]), la reprend. Créer puis détruire une fenêtre OpenGL d'eframe
//! laissait à chaque fois environ 85 à 190 Ko au pilote OpenGL, jamais rendus (mémoire privée
//! hors des tas de Windows et de Rust) ; une fenêtre gardée ne coûte rien de plus à chaque
//! ouverture. Le contenu, lui, est toujours neuf : seul le cadre de Windows est repris.
//!
//! **D'où les appeler** (C-133) : de n'importe quel fil, et d'un contenu pendant son dessin, sur
//! sa propre fenêtre aussi. Seule exception, celle d'egui : jamais **dans** une fermeture qui
//! tient son verrou (`ui.input(|i| …)`, `ctx.memory(|m| …)`) : lire d'abord, appeler après.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, Weak};

use egui::{ViewportBuilder, ViewportClass, ViewportCommand, ViewportId};

use crate::place::Place;
use crate::theme::Palette;

/// Comment ouvrir une fenêtre : son titre, sa taille (points), sa place…
#[derive(Clone, Debug)]
pub struct Ouverture {
    /// Le titre de la barre de titre (aussi celui de la barre des tâches).
    pub titre: String,
    /// La taille intérieure au premier affichage (points).
    pub taille: [f32; 2],
    /// La taille minimale (points), si elle se redimensionne.
    pub taille_min: Option<[f32; 2]>,
    pub redimensionnable: bool,
    /// L'icône de la barre de titre et de la barre des tâches.
    pub icone: Option<Arc<egui::IconData>>,
    /// La place (gauche, haut, largeur, hauteur, en pixels) ; sans elle, la fenêtre est
    /// centrée sur l'écran de la souris.
    pub place: Option<Place>,
    pub toujours_devant: bool,
    pub barre_des_taches: bool,
    /// La barre de titre et le cadre de Windows.
    pub cadre: bool,
    /// Prendre le focus en se montrant.
    pub focus: bool,
    /// Sans `place`, la bibliothèque centre la fenêtre sur l'écran de la souris à chaque
    /// image cachée ; `false` : le contenu la pose lui-même (près d'une zone, par exemple).
    pub centree: bool,
    /// Centrée, mais jamais sur ce point (pixels de l'écran) : décalée au-dessus ou en
    /// dessous s'il tombe dedans ([`crate::place::loin_de`]), sur l'écran de ce point.
    pub loin_de: Option<[i32; 2]>,
}

impl Ouverture {
    /// Une fenêtre ordinaire : barre de titre, redimensionnable, centrée, dans la barre des
    /// tâches, qui prend le focus.
    pub fn new(titre: &str, taille: [f32; 2]) -> Ouverture {
        Ouverture {
            titre: titre.into(),
            taille,
            taille_min: None,
            redimensionnable: true,
            icone: None,
            place: None,
            toujours_devant: false,
            barre_des_taches: true,
            cadre: true,
            focus: true,
            centree: true,
            loin_de: None,
        }
    }

    pub fn taille_min(mut self, t: [f32; 2]) -> Ouverture {
        self.taille_min = Some(t);
        self
    }

    pub fn fixe(mut self) -> Ouverture {
        self.redimensionnable = false;
        self
    }

    pub fn icone(mut self, icone: egui::IconData) -> Ouverture {
        self.icone = Some(Arc::new(icone));
        self
    }

    /// La place retenue (pixels) ; `None` : centrée.
    pub fn place(mut self, place: Option<Place>) -> Ouverture {
        self.place = place;
        self
    }

    pub fn toujours_devant(mut self) -> Ouverture {
        self.toujours_devant = true;
        self
    }

    pub fn hors_barre_des_taches(mut self) -> Ouverture {
        self.barre_des_taches = false;
        self
    }

    /// Sans barre de titre ni cadre (une bulle, un bandeau).
    pub fn sans_cadre(mut self) -> Ouverture {
        self.cadre = false;
        self
    }

    /// Se montre sans prendre le focus (une fenêtre de lecture qui ne doit pas voler la
    /// frappe en cours).
    pub fn sans_focus(mut self) -> Ouverture {
        self.focus = false;
        self
    }

    /// Centrée sur l'écran comme d'habitude, mais jamais sur `point` (la souris au moment du
    /// clic qui l'ouvre, par exemple `systeme::position_souris()`) : décalée au-dessus ou en
    /// dessous si le point tombe dedans. La taille de la fenêtre peut changer (une fenêtre
    /// simple suit son contenu) : la place est recalculée à chaque image cachée. `None` :
    /// centrée comme avant.
    pub fn loin_de(mut self, point: Option<[i32; 2]>) -> Ouverture {
        self.loin_de = point;
        self
    }

    /// Le contenu pose lui-même la fenêtre (`systeme::poser` sur le `hwnd` du `Cadre`) : la
    /// bibliothèque ne la centre pas avant de la montrer.
    pub fn pose_par_le_contenu(mut self) -> Ouverture {
        self.centree = false;
        self
    }

    /// Ce qu'egui reçoit : la fenêtre est toujours créée cachée.
    pub fn constructeur(&self) -> ViewportBuilder {
        let mut b = ViewportBuilder::default()
            .with_title(&self.titre)
            .with_inner_size(self.taille)
            .with_resizable(self.redimensionnable)
            .with_decorations(self.cadre)
            .with_taskbar(self.barre_des_taches)
            .with_active(self.focus)
            .with_visible(false);
        if let Some(t) = self.taille_min {
            b = b.with_min_inner_size(t);
        }
        if let Some(i) = &self.icone {
            b = b.with_icon(i.clone());
        }
        if self.toujours_devant {
            b = b.with_always_on_top();
        }
        b
    }

    /// La fenêtre de Windows faite pour `autre` peut-elle servir telle quelle à celle-ci ? Oui
    /// si tout ce qui la façonne une fois pour toutes est pareil : le cadre, le focus, la barre
    /// des tâches, « toujours devant », le redimensionnement, la taille minimale et l'icône
    /// (egui recréerait la fenêtre pour certains, et la bibliothèque en pose d'autres à la
    /// main : `systeme::sans_cadre`, `systeme::sans_focus`). Le titre, la taille et la place
    /// peuvent changer : ils sont reposés à chaque ouverture.
    pub fn meme_forme(&self, autre: &Ouverture) -> bool {
        self.cadre == autre.cadre
            && self.focus == autre.focus
            && self.barre_des_taches == autre.barre_des_taches
            && self.toujours_devant == autre.toujours_devant
            && self.redimensionnable == autre.redimensionnable
            && self.taille_min == autre.taille_min
            && self.icone == autre.icone
    }
}

/// Le coin d'une fenêtre de `taille` (pixels) centrée sur l'écran de la souris, ou, loin
/// de `point`, sur l'écran de ce point sans le couvrir.
#[cfg(windows)]
fn centree_loin_de(taille: [i32; 2], point: Option<[i32; 2]>) -> Option<[i32; 2]> {
    match point {
        None => crate::systeme::centree(taille),
        Some([x, y]) => {
            let (_, travail) = crate::systeme::ecran_autour(x, y)?;
            Some(crate::place::loin_de(taille, travail, [x, y]))
        }
    }
}

/// Ce qu'une fenêtre montre. Ses méthodes sont appelées sur le fil des fenêtres : elles
/// dessinent ce que le logiciel a déjà en mémoire, sans disque, réseau ni attente.
pub trait Contenu: Send + 'static {
    /// Dessine la fenêtre, à chaque image. `ui` n'a ni marge ni fond : un
    /// `egui::CentralPanel` (ou [`crate::dessin::fond`]) les donne.
    fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>);

    /// La fenêtre va se fermer : le contenu enregistre ce qui attend, et peut **refuser**
    /// (`false`) si l'enregistrement a échoué : la fenêtre reste ouverte, et le contenu montre
    /// pourquoi. Toujours appelé, quelle que soit la façon de fermer, même fenêtre réduite.
    ///
    /// `imposee` : la fermeture ne se discute pas ([`AutresFenetres::fermer`] ou
    /// [`AutresFenetres::tout_fermer`] : le logiciel se ferme, la session se termine) ; la
    /// réponse est alors ignorée, mais le contenu a pu enregistrer. Pour la croix, Alt+F4 ou
    /// la barre des tâches, `imposee` est `false` et le refus garde la fenêtre.
    fn peut_fermer(&mut self, _imposee: bool) -> bool {
        true
    }

    /// Le contenu est prêt à être vu (sa taille est connue, ce qu'il attend est arrivé) ?
    /// Tant que non, la fenêtre reste cachée, même après ses deux images ; on la redessine
    /// jusqu'à ce que oui. Par défaut : toujours prêt.
    fn prete(&self) -> bool {
        true
    }

    /// La fenêtre se ferme ; `place` : sa dernière place (pixels), à retenir.
    fn fermee(&mut self, _place: Option<Place>) {}
}

/// Ce qu'une fenêtre reçoit à chaque image, et ce qu'elle peut demander.
pub struct Cadre<'a> {
    pub palette: &'a Palette,
    /// La fenêtre de Windows (HWND), dès qu'elle est trouvée.
    pub hwnd: Option<isize>,
    /// Le nombre d'images dessinées depuis l'ouverture (1 à la première). Recommence à 1 si la
    /// fenêtre de Windows a été perdue et refaite (C-135) : ce que le contenu tenait d'egui ou de
    /// Windows (une texture, une taille posée) est alors à refaire.
    pub image: u32,
    /// La fenêtre est montrée (les premières images sont dessinées cachées).
    pub montree: bool,
    fermer: bool,
    titre: Option<String>,
}

impl<'a> Cadre<'a> {
    /// Un cadre pour dessiner un contenu ailleurs que dans la boucle (fenêtre principale
    /// d'un logiciel, essais).
    pub fn new(palette: &'a Palette, hwnd: Option<isize>, image: u32, montree: bool) -> Cadre<'a> {
        Cadre {
            palette,
            hwnd,
            image,
            montree,
            fermer: false,
            titre: None,
        }
    }

    /// Le contenu a demandé la fermeture.
    pub fn fermeture_demandee(&self) -> bool {
        self.fermer
    }

    /// Le titre demandé par le contenu, s'il en a demandé un.
    pub fn titre_demande(&self) -> Option<&str> {
        self.titre.as_deref()
    }

    /// Ferme la fenêtre à la fin de cette image.
    pub fn fermer(&mut self) {
        self.fermer = true;
    }

    /// Change le titre de la fenêtre.
    pub fn titre(&mut self, titre: &str) {
        self.titre = Some(titre.into());
    }
}

/// Une fenêtre ouverte.
struct Fenetre {
    ouverture: Ouverture,
    contenu: Box<dyn Contenu>,
    /// Le titre en cours (la fenêtre de Windows est retrouvée par lui).
    titre: String,
    images: u32,
    montree: bool,
    hwnd: Option<isize>,
    /// Le thème avec lequel la barre de titre a été habillée.
    sombre: Option<bool>,
    /// Voilée (`systeme::voiler`) tant qu'elle n'est pas montrée.
    voilee: Option<bool>,
    /// Le contenu a déjà été consulté sur cette fermeture (`Contenu::peut_fermer`).
    consulte: bool,
    /// Les créations ratées de suite (eframe n'a pas pu créer la fenêtre de Windows ou son
    /// contexte OpenGL) : voir [`CREATIONS_MAX`].
    ratees: u32,
    /// La fenêtre de Windows est une fenêtre gardée, reprise (C-131) : elle existe déjà, rien
    /// n'est créé, et elle doit être dessinée à chaque image (egui la détruirait sinon).
    reprise: bool,
}

/// Ce que tout fil demande à une fenêtre ouverte ou lit d'elle, **hors du verrou de son
/// contenu** (C-133). Ce verrou-là est tenu pendant tout le dessin : le prendre ailleurs, en
/// tenant le registre, figeait deux fils (l'un dessine et ouvre une fenêtre, l'autre demande si
/// elle est ouverte), ou un seul (un contenu qui agit sur sa propre fenêtre pendant son dessin).
#[derive(Default)]
struct Marques {
    /// Elle doit se fermer, quoi qu'en dise son contenu. Changée sous le registre seulement.
    fermer: AtomicBool,
    /// Elle doit passer devant.
    devant: AtomicBool,
    /// Elle est montrée.
    montree: AtomicBool,
    /// Déjà dessinée, ou fenêtre gardée reprise : sa création n'attend plus rien.
    creee: AtomicBool,
    /// Fenêtre gardée reprise (C-131), pas encore dessinée.
    a_reprendre: AtomicBool,
    /// Pas de nouvel essai de création avant cet instant (après une création ratée). Verrou tenu
    /// le temps de lire ou d'écrire l'heure, jamais plus.
    pas_avant: Mutex<Option<std::time::Instant>>,
    /// Depuis quand elle est à l'écran (C-141).
    a_l_ecran: ALEcran,
}

/// Depuis quand une fenêtre est à l'écran ; `None` : elle n'y est pas (encore).
// VERROU : le fil des fenêtres l'écrit, les poignées la lisent ; tenu le temps d'un échange.
type ALEcran = Arc<Mutex<Option<std::time::Instant>>>;

impl Marques {
    /// Une image commence. `montree` : ses images précédentes l'avaient déjà montrée, et rien ne
    /// vient de la cacher ni de la faire passer devant. Vraie deux images de suite au moins, donc :
    /// l'ordre de montrer, donné à la fin d'une image, est alors exécuté par Windows.
    fn presence(&self, montree: bool) {
        let mut depuis = verrou(&self.a_l_ecran);
        if !montree {
            *depuis = None;
        } else if depuis.is_none() {
            *depuis = Some(std::time::Instant::now());
        }
    }

    /// Combien de temps la création attend encore avant son nouvel essai (`None` : elle peut
    /// être tentée). Seule une fenêtre jamais dessinée attend : une fenêtre déjà créée est
    /// dessinée à chaque image, egui détruirait celle qui ne l'est pas.
    fn attente(
        &self,
        maintenant: std::time::Instant,
        destruction: Option<std::time::Duration>,
    ) -> Option<std::time::Duration> {
        if self.creee.load(Ordering::Acquire) {
            return None;
        }
        let essai = verrou(&self.pas_avant).and_then(|t| t.checked_duration_since(maintenant));
        attente_avant_creation(depuis_le_changement(), essai, destruction)
    }

    /// Sa fenêtre de Windows est une fenêtre gardée, reprise.
    fn reprise(&self) {
        self.creee.store(true, Ordering::Release);
        self.a_reprendre.store(true, Ordering::Release);
    }

    /// Sa fenêtre de Windows est morte avec sa boucle (C-135) : à créer et à montrer de nouveau.
    fn oubliee(&self) {
        self.montree.store(false, Ordering::Release);
        self.creee.store(false, Ordering::Release);
        self.a_reprendre.store(false, Ordering::Release);
        *verrou(&self.pas_avant) = None;
        self.presence(false);
    }

    /// Elle est dessinée.
    fn dessinee(&self) {
        self.creee.store(true, Ordering::Release);
        self.a_reprendre.store(false, Ordering::Release);
    }
}

/// Une fenêtre ouverte, dans le registre.
struct Ouverte {
    marques: Marques,
    /// Pris par le fil des fenêtres seulement, **jamais en tenant un autre verrou** de
    /// [`AutresFenetres`] : il est tenu pendant que le contenu dessine, et le contenu peut
    /// appeler toutes les fonctions publiques d'[`AutresFenetres`], sur lui-même aussi.
    fenetre: Mutex<Fenetre>,
    /// La même clé rouverte alors que cette fenêtre est encore là (C-134). Écrite et lue le temps
    /// d'un échange, sous le registre ou seule ; ce qui en sort est lâché hors de tout verrou.
    suite: Mutex<Option<Suite>>,
}

impl Ouverte {
    /// Une fenêtre à ouvrir ; `gardee` : la fenêtre de Windows reprise (C-131) et son titre.
    fn neuve(ouverture: Ouverture, contenu: Box<dyn Contenu>, gardee: Option<(isize, String)>) -> Partagee {
        let marques = Marques::default();
        let reprise = gardee.is_some();
        let (titre, hwnd, voilee) = match gardee {
            Some((h, titre)) => (titre, Some(h), Some(true)),
            None => (ouverture.titre.clone(), None, None),
        };
        if reprise {
            marques.reprise();
        }
        Arc::new(Ouverte {
            marques,
            fenetre: Mutex::new(Fenetre {
                ouverture,
                contenu,
                titre,
                images: 0,
                montree: false,
                hwnd,
                sombre: None,
                voilee,
                consulte: false,
                ratees: 0,
                reprise,
            }),
            suite: Mutex::new(None),
        })
    }
}

/// La fenêtre demandée pendant qu'une autre, de la même clé, est encore là : elle prend sa place
/// si l'autre se ferme à son image suivante, et elle est oubliée sinon (l'autre reste ouverte : la
/// demande est servie). Sans elle, une ouverture arrivée pendant que l'autre se ferme (sa croix,
/// son contenu) était perdue (C-134).
struct Suite {
    fenetre: Partagee,
    /// Une image de l'autre fenêtre a commencé depuis la demande : c'est elle qui décide.
    vue: bool,
}

/// Désigne une fenêtre ouverte, et pas une autre ouverte plus tard sous la même clé.
#[derive(Clone)]
pub(crate) struct Jeton(Weak<Ouverte>, ALEcran);

impl Jeton {
    /// Depuis quand cette fenêtre est à l'écran ([`crate::toutes_faites::Poignee::montree_depuis`]).
    pub(crate) fn montree_depuis(&self) -> Option<std::time::Instant> {
        *verrou(&self.1)
    }
}

/// Les créations ratées de suite après lesquelles une fenêtre est abandonnée (fermée).
pub const CREATIONS_MAX: u32 = 3;

/// Les fenêtres fermées gardées cachées au plus (C-131) ; au-delà, la plus ancienne est
/// détruite. Chaque fenêtre gardée est redessinée, vide et cachée, à chaque image de la fenêtre
/// principale (egui détruit une fenêtre qu'on ne lui montre pas) ; au repos, il n'y a aucune
/// image, donc aucun coût.
pub const GARAGE_MAX: usize = 4;

/// Une fenêtre fermée, gardée cachée pour la prochaine ouverture de la même clé (C-131).
struct Garee {
    cle: String,
    hwnd: isize,
    /// L'ouverture qui l'a façonnée (sa forme, et ce qu'egui reçoit pour la garder).
    ouverture: Ouverture,
    /// Le titre qu'elle porte (le dernier demandé par son contenu).
    titre: String,
}

/// L'attente avant un nouvel essai de création.
const NOUVEL_ESSAI: std::time::Duration = std::time::Duration::from_millis(500);

/// Après un changement d'affichage de Windows (`WM_DISPLAYCHANGE` : écran retiré, rendu, autre
/// résolution), une fenêtre qui n'existe pas encore n'est créée qu'au bout de ce temps : le
/// pilote graphique refait alors son travail, et créer une fenêtre OpenGL au même moment a
/// fait échouer la création, ou bloqué le fil dans SwapBuffers pendant des dizaines de
/// secondes. Une fenêtre déjà créée n'attend jamais (egui détruit celle qu'on ne dessine pas).
pub const REPRISE: std::time::Duration = std::time::Duration::from_secs(1);

/// Un premier dessin après un changement d'affichage est mesuré au journal pendant ce temps.
const SUIVI_DE_LA_REPRISE: std::time::Duration = std::time::Duration::from_secs(10);

/// Une fenêtre retirée n'est détruite par egui qu'à la fin de l'image qui ne la dessine plus.
/// Créer une autre fenêtre aussitôt après a fait bloquer sans fin `show_viewport_immediate`
/// (un processeur très chargé, plusieurs fenêtres fermées puis ouvertes de suite). Aucune
/// fenêtre n'est donc créée tant qu'une fenêtre retirée existe encore, ni pendant
/// [`APRES_DESTRUCTION`] après la dernière destruction. Au plus [`DESTRUCTION_MAX`] d'attente
/// pour une fenêtre qui ne disparaît pas.
pub const DESTRUCTION_MAX: std::time::Duration = std::time::Duration::from_secs(2);

/// Le temps laissé à Windows et au pilote graphique après la destruction d'une fenêtre,
/// avant d'en créer une autre.
pub const APRES_DESTRUCTION: std::time::Duration = std::time::Duration::from_millis(100);

/// Le temps entre deux vérifications qu'une fenêtre retirée a disparu.
const VERIFICATION: std::time::Duration = std::time::Duration::from_millis(10);

/// Les fenêtres retirées (leur HWND et l'heure du retrait) qui existent encore, et l'heure
/// de la dernière destruction constatée.
#[derive(Default)]
struct Destructions {
    en_attente: Vec<(isize, std::time::Instant)>,
    derniere: Option<std::time::Instant>,
}

impl Destructions {
    /// Une fenêtre vient d'être retirée : egui va la détruire.
    fn retiree(&mut self, h: isize, maintenant: std::time::Instant) {
        self.en_attente.push((h, maintenant));
        self.derniere = Some(maintenant);
    }

    /// Constate les destructions (`existe` : la fenêtre existe-t-elle encore ?) et rend
    /// l'attente avant de pouvoir créer une fenêtre (`None` : maintenant).
    fn attente(
        &mut self,
        maintenant: std::time::Instant,
        existe: impl Fn(isize) -> bool,
    ) -> Option<std::time::Duration> {
        let mut derniere = self.derniere;
        self.en_attente.retain(|&(h, retiree)| {
            let depuis = maintenant.saturating_duration_since(retiree);
            if depuis >= DESTRUCTION_MAX {
                // Elle ne disparaît pas : on ne bloque pas pour toujours.
                return false;
            }
            if existe(h) {
                return true;
            }
            // Détruite. Constatée longtemps après son retrait (personne ne regardait) : la
            // destruction date du retrait, pas d'aujourd'hui.
            let quand = if depuis > APRES_DESTRUCTION {
                retiree
            } else {
                maintenant
            };
            derniere = Some(derniere.map_or(quand, |d| d.max(quand)));
            false
        });
        self.derniere = derniere;
        attente_apres_destruction(
            !self.en_attente.is_empty(),
            derniere.map(|d| maintenant.saturating_duration_since(d)),
        )
    }
}

/// L'attente avant de créer une fenêtre après des destructions : tant qu'une fenêtre retirée
/// existe (`en_attente`), le temps de la prochaine vérification ; sinon, ce qui reste de
/// [`APRES_DESTRUCTION`] depuis la dernière destruction (`depuis`) ; `None` : créer.
pub fn attente_apres_destruction(
    en_attente: bool,
    depuis: Option<std::time::Duration>,
) -> Option<std::time::Duration> {
    if en_attente {
        return Some(VERIFICATION);
    }
    depuis
        .and_then(|d| APRES_DESTRUCTION.checked_sub(d))
        .filter(|d| !d.is_zero())
}

// ÉTAT GLOBAL : noté par le fil de l'icône (ou de la zone), lu par le fil des fenêtres.
/// L'heure du dernier changement d'affichage de Windows.
static AFFICHAGE_CHANGE: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// Windows vient de changer l'affichage (`WM_DISPLAYCHANGE`) : les fenêtres pas encore créées
/// attendent [`REPRISE`]. À appeler depuis le fil de l'icône.
pub fn affichage_change() {
    *verrou(&AFFICHAGE_CHANGE) = Some(std::time::Instant::now());
}

/// Le temps écoulé depuis le dernier changement d'affichage signalé par
/// [`affichage_change`] (`None` : aucun depuis le lancement).
pub fn depuis_le_changement() -> Option<std::time::Duration> {
    (*verrou(&AFFICHAGE_CHANGE)).map(|t| t.elapsed())
}

/// Combien de temps une fenêtre pas encore créée attend avant d'être dessinée (`None` :
/// maintenant). `depuis` : le temps écoulé depuis le dernier changement d'affichage ;
/// `essai` : ce qui reste avant le nouvel essai d'une création ratée ; `destruction` :
/// l'attente due aux fenêtres qui viennent d'être détruites ([`attente_apres_destruction`]).
/// Elle attend le plus long des trois.
pub fn attente_avant_creation(
    depuis: Option<std::time::Duration>,
    essai: Option<std::time::Duration>,
    destruction: Option<std::time::Duration>,
) -> Option<std::time::Duration> {
    let reprise = depuis.and_then(|d| REPRISE.checked_sub(d));
    [reprise, essai, destruction]
        .into_iter()
        .flatten()
        .filter(|d| !d.is_zero())
        .max()
}

/// Ce que la fenêtre devient après une image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Apres {
    Garder,
    Fermer,
}

// ÉTAT GLOBAL : posé par le fil de l'essai, lu par le fil des fenêtres à chaque image.
/// Mode d'essai : les fenêtres sont créées et dessinées comme d'habitude, mais jamais montrées
/// ni mises au premier plan ([`garder_cachees`]).
static GARDER_CACHEES: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Pour les essais seulement : `true`, les autres fenêtres (les Paramètres…) sont créées et
/// dessinées en entier (egui, OpenGL), mais **jamais montrées** : rien n'apparaît à l'écran et
/// le clavier reste à l'application en cours. `false` revient au fonctionnement normal.
pub fn garder_cachees(oui: bool) {
    GARDER_CACHEES.store(oui, std::sync::atomic::Ordering::Release);
}

/// Les images dessinées cachées avant de montrer la fenêtre : la première pour la mettre en
/// page, la deuxième pour la dessiner à sa place et à sa taille.
pub const IMAGES_CACHEES: u32 = 2;

impl Fenetre {
    fn image(
        &mut self,
        ui: &mut egui::Ui,
        classe: ViewportClass,
        palette: &Palette,
        marques: &Marques,
    ) -> Apres {
        let ctx = ui.ctx().clone();
        if ui.input(|i| i.viewport().close_requested()) {
            // La croix, Alt+F4, la barre des tâches : le contenu enregistre, ou refuse.
            if self.contenu.peut_fermer(false) {
                self.consulte = true;
                return Apres::Fermer;
            }
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
        }
        self.images = self.images.saturating_add(1);
        marques.dessinee();
        if self.reprise && self.images == 1 {
            // Gardée, elle était marquée réduite (`montrer_vide`) : la marque est retirée avant
            // tout (montrée marquée, elle le serait en icône).
            #[cfg(windows)]
            if let Some(h) = self.hwnd {
                crate::systeme::demarquer_reduite(h);
            }
            // Une fenêtre gardée porte encore le titre et la taille de sa dernière ouverture
            // (agrandie à la main, retitrée par son contenu) : elle reprend ceux demandés (une
            // place donnée la repose, taille comprise).
            if self.titre != self.ouverture.titre {
                self.titre = self.ouverture.titre.clone();
                ctx.send_viewport_cmd(ViewportCommand::Title(self.titre.clone()));
            }
            if self.ouverture.place.is_none() {
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(self.ouverture.taille.into()));
            }
        }
        let reelle = !matches!(classe, ViewportClass::EmbeddedWindow);
        #[cfg(windows)]
        if reelle {
            self.windows(palette);
        }
        let deja_montree = self.montree;
        if !self.montree {
            if reelle
                && (self.images < IMAGES_CACHEES
                    || !self.contenu.prete()
                    || GARDER_CACHEES.load(std::sync::atomic::Ordering::Acquire))
            {
                ctx.request_repaint();
            } else {
                self.montree = true;
                marques.montree.store(true, Ordering::Release);
                #[cfg(windows)]
                self.voiler(false);
                #[cfg(windows)]
                let sans_focus = !self.ouverture.focus && self.hwnd.is_some();
                #[cfg(not(windows))]
                let sans_focus = false;
                if sans_focus {
                    // Jamais le premier plan : `Visible(true)` activerait la fenêtre.
                    #[cfg(windows)]
                    if let Some(h) = self.hwnd {
                        crate::systeme::montrer_sans_activer(h);
                    }
                } else {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    if self.ouverture.focus {
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                }
            }
        }
        let devant = marques.devant.swap(false, Ordering::AcqRel);
        let reduite = ui.input(|i| i.viewport().minimized) == Some(true);
        marques.presence(deja_montree && !devant && !reduite);
        if self.montree && (!deja_montree || devant) {
            // L'image d'après constate qu'elle est à l'écran.
            ctx.request_repaint();
        }
        if devant {
            ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
            #[cfg(windows)]
            if let Some(h) = self.hwnd {
                crate::systeme::premier_plan(h);
            }
        }
        let mut cadre = Cadre {
            palette,
            hwnd: self.hwnd,
            image: self.images,
            montree: self.montree,
            fermer: false,
            titre: None,
        };
        self.contenu.dessiner(ui, &mut cadre);
        if let Some(t) = cadre.titre
            && t != self.titre
        {
            ctx.send_viewport_cmd(ViewportCommand::Title(t.clone()));
            self.titre = t;
        }
        if cadre.fermer {
            Apres::Fermer
        } else {
            Apres::Garder
        }
    }

    /// Sa fenêtre de Windows est morte avec sa boucle (C-135) : oubliée (et rendue), elle sera
    /// créée et montrée de nouveau, sous le titre en cours.
    fn oublier_windows(&mut self) -> Option<isize> {
        if self.images > 0 {
            self.ouverture.titre = self.titre.clone();
        } else {
            self.titre = self.ouverture.titre.clone();
        }
        self.images = 0;
        self.montree = false;
        self.sombre = None;
        self.voilee = None;
        self.ratees = 0;
        self.reprise = false;
        self.hwnd.take()
    }

    /// Sous Windows : la fenêtre retrouvée par son titre, habillée (coins, barre de titre
    /// sombre), posée à sa place ou centrée, avant d'être montrée.
    #[cfg(windows)]
    fn windows(&mut self, palette: &Palette) {
        use crate::systeme;
        if self.hwnd.is_none() {
            let mut prises = verrou(&PRISES);
            self.hwnd = systeme::fenetre_du_fil(&self.titre, &prises);
            if let Some(h) = self.hwnd {
                prises.push(h);
                // Glissée vers un écran d'une autre échelle : elle suit la souris
                // (`crate::echelle`).
                crate::echelle::suivre_windows(h);
            }
        }
        let Some(h) = self.hwnd else { return };
        // winit réécrit les styles de la fenêtre à chaque changement de ses réglages (visibilité,
        // boutons…) : ceux qu'il ne connaît pas sont donc reposés à chaque image (sans effet si
        // déjà faits), avant de la montrer.
        if !self.ouverture.focus {
            systeme::sans_focus(h, !self.ouverture.barre_des_taches);
        }
        if !self.ouverture.cadre {
            systeme::sans_cadre(h);
        }
        if !self.montree {
            // Préparée cachée : voilée dès qu'elle existe (eframe la montrerait d'office).
            self.voiler(true);
        }
        if self.sombre != Some(palette.sombre) {
            self.sombre = Some(palette.sombre);
            systeme::habiller(h, palette.sombre);
        }
        if !self.montree {
            // Posée à chaque image cachée : si Windows change son échelle en l'amenant sur un
            // autre écran, la fois suivante lui rend sa taille.
            match self.ouverture.place {
                Some(p) => systeme::poser(h, p),
                None if self.ouverture.centree => {
                    if let Some(t) = systeme::taille_fenetre(h)
                        && let Some(p) = centree_loin_de(t, self.ouverture.loin_de)
                    {
                        systeme::deplacer(h, p[0], p[1], false);
                    }
                }
                None => {}
            }
        }
    }

    /// Voile la fenêtre ou lève le voile (une seule fois par changement).
    #[cfg(windows)]
    fn voiler(&mut self, voile: bool) {
        if let Some(h) = self.hwnd
            && self.voilee != Some(voile)
            && crate::systeme::voiler(h, voile)
        {
            self.voilee = Some(voile);
        }
    }

    /// La place de la fenêtre (pixels), pour la retenir.
    fn place(&self) -> Option<Place> {
        #[cfg(windows)]
        {
            let r = crate::systeme::rect_fenetre(self.hwnd?)?;
            crate::place::place_valable([r[0], r[1], r[2] - r[0], r[3] - r[1]])
        }
        #[cfg(not(windows))]
        {
            None
        }
    }
}

type Partagee = Arc<Ouverte>;

// ÉTAT GLOBAL : les fenêtres de Windows sont au programme entier : deux `AutresFenetres` ne doivent
// pas prendre la même.
/// Les fenêtres de Windows déjà attribuées à une fenêtre du logiciel (deux fenêtres du même titre
/// ne se confondent pas).
static PRISES: Mutex<Vec<isize>> = Mutex::new(Vec::new());

#[derive(Default)]
struct Registre {
    fenetres: BTreeMap<String, Partagee>,
    /// Les fenêtres fermées par leur poignée ([`AutresFenetres::retirer`]), plus ouvertes pour
    /// personne, qui attendent que le fil des fenêtres les range.
    partantes: Vec<(String, Partagee)>,
}

impl Registre {
    /// Ôte cette fenêtre ; celle demandée pendant qu'elle se fermait prend sa place (C-134), sous
    /// le même verrou : aucune demande ne tombe entre les deux.
    fn oter(&mut self, cle: &str, f: &Partagee) {
        // Fermée aussi par sa poignée au même moment : rangée une seule fois.
        self.partantes.retain(|(_, p)| !Arc::ptr_eq(p, f));
        if self.fenetres.get(cle).is_some_and(|g| Arc::ptr_eq(g, f)) {
            self.fenetres.remove(cle);
            if let Some(s) = verrou(&f.suite).take() {
                self.fenetres.insert(cle.into(), s.fenetre);
            }
        }
    }
}

/// Les autres fenêtres du logiciel. Se clone et s'utilise depuis n'importe quel fil ; la
/// fenêtre principale de la boucle (le volet) les dessine par [`AutresFenetres::montrer`].
#[derive(Clone, Default)]
pub struct AutresFenetres {
    registre: Arc<Mutex<Registre>>,
    contexte: Arc<Mutex<Option<egui::Context>>>,
    /// La fenêtre principale de la boucle (le volet, cachée au repos), 0 tant qu'elle n'est pas
    /// prête : une demande venue d'un autre fil la réveille.
    racine: Arc<std::sync::atomic::AtomicIsize>,
    /// Les fenêtres retirées qui n'ont pas encore disparu (les créations attendent).
    destructions: Arc<Mutex<Destructions>>,
    /// Les fenêtres fermées gardées cachées (C-131), la plus ancienne en tête.
    garage: Arc<Mutex<Vec<Garee>>>,
    /// Le contexte egui de la boucle qui a dessiné la dernière fois ([`AutresFenetres::suivre_la_boucle`]).
    boucle: Arc<Mutex<Option<egui::Context>>>,
    /// L'heure du réveil déjà programmé de la fenêtre principale ([`AutresFenetres::reveiller_dans`]).
    reveil_a: Arc<Mutex<Option<std::time::Instant>>>,
    /// Les réveils programmés qui ont sonné (essais).
    #[cfg(test)]
    reveils: Arc<std::sync::atomic::AtomicU32>,
}

fn verrou<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    // Un verrou empoisonné (un dessin a paniqué) ne bloque pas les autres fenêtres.
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Montre à egui la fenêtre de cette clé, vide (une fenêtre gardée, C-131) ; `false` si eframe
/// n'a pas pu la dessiner (la panique d'egui est rattrapée).
///
/// `hwnd` : sa fenêtre de Windows, cachée, est marquée réduite (`systeme::marquer_reduite`), comme
/// le volet au repos. Sans la marque, egui ne sait pas qu'elle est cachée (winit ne le dit pas) :
/// eframe la croirait visible et dessinerait la fenêtre principale à chaque réveil, même au repos
/// (C-125). winit retire la marque quand il change un réglage de la fenêtre : elle est reposée à
/// chaque image, et tant qu'eframe ne l'a pas encore vue, une image de plus de la fenêtre
/// principale est demandée (juste après la fermeture, pas plus tard au repos).
fn montrer_vide(ctx: &egui::Context, cle: &str, builder: ViewportBuilder, hwnd: Option<isize>) -> bool {
    let dessinee = std::cell::Cell::new(false);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ctx.show_viewport_immediate(id_de(cle), builder, |ui, _| {
            dessinee.set(true);
            #[cfg(windows)]
            if let Some(h) = hwnd
                && crate::systeme::marquer_reduite(h)
                && ui.input(|i| i.viewport().minimized) != Some(true)
            {
                ui.ctx().request_repaint_of(ViewportId::ROOT);
            }
            #[cfg(not(windows))]
            let _ = (ui, hwnd);
        });
    }));
    if r.is_err() {
        // Son lieu ne doit pas être pris, plus tard, pour celui d'une autre panique.
        let _ = crate::sonde::lieu_de_la_derniere_panique();
    }
    r.is_ok() && dessinee.get()
}

/// L'identifiant egui de la fenêtre de cette clé.
pub fn id_de(cle: &str) -> ViewportId {
    ViewportId::from_hash_of(("interface-commune", cle))
}

impl AutresFenetres {
    /// Le contexte egui de la boucle (fixé par la bibliothèque) : une ouverture ou une
    /// fermeture la réveille.
    pub fn lier(&self, ctx: Option<egui::Context>) {
        *verrou(&self.contexte) = ctx;
        // Les fenêtres demandées avant que la boucle soit prête s'ouvrent maintenant.
        self.reveiller();
    }

    /// La fenêtre principale de la boucle (0 : aucune), fixée par le volet.
    pub(crate) fn racine(&self, h: isize) {
        self.racine.store(h, std::sync::atomic::Ordering::Release);
    }

    /// Réveille la fenêtre principale, pour qu'elle ouvre, ferme ou redessine. Cachée au repos,
    /// elle ne répond pas à une simple demande de dessin venue d'un autre fil : elle est
    /// montrée voilée (rien n'apparaît), dessine, puis se recache.
    ///
    /// Pendant un réveil de Windows ([`crate::reprise`]), elle n'est pas montrée : le réveil
    /// est remis à plus tard.
    pub fn reveiller(&self) {
        // Du travail attend le fil des fenêtres : si ce réveil se perd, la sonde le refait par une
        // image (C-132 : une fenêtre ouverte, elle ne demande sinon qu'un signe de vie).
        crate::sonde::attendre_le_fil(crate::fenetres::FIL_DES_FENETRES);
        // Le verrou rendu avant d'appeler egui.
        let contexte = verrou(&self.contexte).clone();
        if let Some(c) = contexte {
            c.request_repaint_of(ViewportId::ROOT);
        }
        if let Some(d) = crate::reprise::attente_avant_dessin() {
            self.reveiller_dans(d);
            return;
        }
        #[cfg(windows)]
        crate::systeme::reveiller(self.racine.load(std::sync::atomic::Ordering::Acquire));
    }

    /// Ouvre la fenêtre de cette clé (une seule à la fois par clé). Déjà ouverte : elle passe
    /// devant, son contenu ne change pas, et la réponse est `false`. Si elle est justement en train
    /// de se fermer (sa croix, son contenu), celle-ci s'ouvre à sa place (C-134), et la réponse est
    /// `false` quand même. Le contenu d'une ouverture refusée est lâché à l'image suivante, sur
    /// le fil des fenêtres (tout de suite, par l'appelant, si la même clé est rouverte ou
    /// fermée avant).
    pub fn ouvrir(&self, cle: &str, ouverture: Ouverture, contenu: impl Contenu) -> bool {
        self.ouvrir_boite(cle, ouverture, Box::new(contenu))
    }

    /// Comme [`AutresFenetres::ouvrir`], pour un contenu déjà en boîte.
    pub fn ouvrir_boite(&self, cle: &str, ouverture: Ouverture, contenu: Box<dyn Contenu>) -> bool {
        self.ajouter(cle, ouverture, contenu, true).is_some()
    }

    /// Ouvre une fenêtre et rend son jeton. `None` : déjà ouverte, et **celle-ci ne s'ouvrira
    /// pas**, même si l'autre se ferme au même moment : personne n'aurait de quoi la changer ni la
    /// fermer (C-134). Son contenu est lâché tout de suite.
    pub(crate) fn inscrire(
        &self,
        cle: &str,
        ouverture: Ouverture,
        contenu: Box<dyn Contenu>,
    ) -> Option<Jeton> {
        self.ajouter(cle, ouverture, contenu, false)
    }

    /// `suivre` : si la fenêtre déjà ouverte se ferme en ce moment, celle-ci prend sa place.
    fn ajouter(
        &self,
        cle: &str,
        ouverture: Ouverture,
        contenu: Box<dyn Contenu>,
        suivre: bool,
    ) -> Option<Jeton> {
        // Le contenu d'une demande plus ancienne est lâché à la fin, hors du registre.
        let (jeton, _remplacee) = {
            let mut r = verrou(&self.registre);
            if let Some(f) = r.fenetres.get(cle) {
                // Fermée mais pas encore partie : elle reste ouverte.
                f.marques.fermer.store(false, Ordering::Release);
                f.marques.devant.store(true, Ordering::Release);
                // Son contenu ou sa croix la ferme peut-être en ce moment : celle-ci la remplace
                // alors. Sinon, son contenu est lâché à la sortie, une fois le registre rendu.
                let remplacee = if suivre {
                    let suite = Suite {
                        fenetre: Ouverte::neuve(ouverture, contenu, None),
                        vue: false,
                    };
                    verrou(&f.suite).replace(suite)
                } else {
                    None
                };
                (None, remplacee)
            } else {
                // Une fenêtre gardée de la même clé et de la même forme est reprise ; d'une
                // autre forme, elle est détruite (la nouvelle attend sa disparition).
                let gardee = self.reprendre(cle, &ouverture);
                let f = Ouverte::neuve(ouverture, contenu, gardee);
                let jeton = Jeton(Arc::downgrade(&f), Arc::clone(&f.marques.a_l_ecran));
                r.fenetres.insert(cle.into(), f);
                (Some(jeton), None)
            }
        };
        self.reveiller();
        jeton
    }

    /// Ferme la fenêtre de cette clé (rien si elle n'est pas ouverte).
    pub fn fermer(&self, cle: &str) {
        let _suite = verrou(&self.registre).fenetres.get(cle).and_then(|f| {
            f.marques.fermer.store(true, Ordering::Release);
            verrou(&f.suite).take()
        });
        self.reveiller();
    }

    /// Ferme toutes les fenêtres.
    pub fn tout_fermer(&self) {
        let _suites: Vec<Suite> = verrou(&self.registre)
            .fenetres
            .values()
            .filter_map(|f| {
                f.marques.fermer.store(true, Ordering::Release);
                verrou(&f.suite).take()
            })
            .collect();
        self.reveiller();
    }

    /// Ferme cette fenêtre-là, et elle seule (sa poignée le demande) : elle n'est tout de suite
    /// plus ouverte pour personne, une ouverture de la même clé en fait une neuve (C-134) ; le fil
    /// des fenêtres la range à l'image suivante.
    pub(crate) fn retirer(&self, cle: &str, jeton: &Jeton) {
        let _suite = {
            let mut r = verrou(&self.registre);
            let la_sienne = r
                .fenetres
                .get(cle)
                .is_some_and(|f| Arc::as_ptr(f) == jeton.0.as_ptr());
            la_sienne.then(|| r.fenetres.remove(cle)).flatten().and_then(|f| {
                let suite = verrou(&f.suite).take();
                f.marques.presence(false);
                r.partantes.push((cle.into(), f));
                suite
            })
        };
        self.reveiller();
    }

    pub fn ouverte(&self, cle: &str) -> bool {
        verrou(&self.registre)
            .fenetres
            .get(cle)
            .is_some_and(|f| !f.marques.fermer.load(Ordering::Acquire))
    }

    /// Les clés des fenêtres ouvertes.
    pub fn cles(&self) -> Vec<String> {
        verrou(&self.registre).fenetres.keys().cloned().collect()
    }

    /// Fait passer la fenêtre devant (et la sort de la barre des tâches si elle y est
    /// réduite).
    pub fn devant(&self, cle: &str) {
        if let Some(f) = verrou(&self.registre).fenetres.get(cle) {
            f.marques.devant.store(true, Ordering::Release);
        }
        self.reveiller();
    }

    /// Redessine les fenêtres (l'état du logiciel a changé).
    pub fn redessiner(&self) {
        self.reveiller();
    }

    /// Faut-il une image complète de la fenêtre principale même cachée ? Oui tant qu'une
    /// fenêtre doit s'ouvrir (encore cachée), passer devant ou se fermer : une fenêtre cachée
    /// sans fenêtre visible n'aurait sinon aucune image.
    pub fn a_faire(&self) -> bool {
        self.prochaine_image().is_some()
    }

    /// Dans combien de temps la fenêtre principale doit faire une image complète, même
    /// cachée (`None` : rien à faire). `Some(0)` : tout de suite ; plus : une fenêtre dont la
    /// création a raté attend son nouvel essai ([`NOUVEL_ESSAI`]) au lieu de le refaire à
    /// chaque image.
    pub fn prochaine_image(&self) -> Option<std::time::Duration> {
        let maintenant = std::time::Instant::now();
        let destruction = self.attente_destruction();
        let r = verrou(&self.registre);
        if !r.partantes.is_empty() {
            return Some(std::time::Duration::ZERO);
        }
        r.fenetres
            .values()
            .filter_map(|f| {
                let m = &f.marques;
                if m.fermer.load(Ordering::Acquire) {
                    return Some(std::time::Duration::ZERO);
                }
                if let Some(d) = m.attente(maintenant, destruction) {
                    return Some(d);
                }
                (!m.montree.load(Ordering::Acquire) || m.devant.load(Ordering::Acquire))
                    .then_some(std::time::Duration::ZERO)
            })
            .min()
    }

    /// L'attente due aux destructions en cours, maintenant.
    fn attente_destruction(&self) -> Option<std::time::Duration> {
        #[cfg(windows)]
        let existe = crate::systeme::fenetre_existe;
        #[cfg(not(windows))]
        let existe = |_: isize| false;
        verrou(&self.destructions).attente(std::time::Instant::now(), existe)
    }

    /// Réveille la fenêtre principale dans `d`, **par [`AutresFenetres::reveiller`]** et pas
    /// par une minuterie de repeinture d'egui.
    ///
    /// Une fenêtre ne peut être créée que dans une image que winit fait dans son
    /// contexte (un message de la fenêtre) ; eframe peint les fenêtres cachées hors de ce
    /// contexte (minuterie, toutes les 100 ms) : une création tentée là ne trouve pas la
    /// boucle de winit, eframe rend la main sans dessiner et egui panique (« the user callback
    /// was never called »). Le réveil de `reveiller` passe par un message de la fenêtre : il
    /// est dans le bon contexte. Un seul réveil programmé à la fois (le plus proche) : s'il
    /// reste quelque chose à attendre, l'image qu'il provoque en reprogramme un.
    pub fn reveiller_dans(&self, d: std::time::Duration) {
        let heure = std::time::Instant::now() + d;
        {
            let mut a = verrou(&self.reveil_a);
            if a.is_some_and(|t| t <= heure) {
                return;
            }
            *a = Some(heure);
        }
        let moi = self.clone();
        let _ = std::thread::Builder::new()
            .name("reveil-des-fenetres".into())
            .spawn(move || {
                std::thread::sleep(d);
                {
                    let mut a = verrou(&moi.reveil_a);
                    if *a == Some(heure) {
                        *a = None;
                    }
                }
                #[cfg(test)]
                moi.reveils.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
                moi.reveiller();
            });
    }

    /// Essais : les fenêtres n'attendent plus leur nouvel essai de création.
    #[cfg(test)]
    fn sans_attente(&self) {
        for f in verrou(&self.registre).fenetres.values() {
            *verrou(&f.marques.pas_avant) = None;
        }
    }

    /// Une autre boucle que la dernière fois (son contexte egui est neuf) : la première a été perdue
    /// (une panique, une fenêtre fermée par Windows) puis relancée. Les fenêtres du logiciel sont
    /// restées, celles de Windows sont mortes avec leur boucle : elles sont oubliées, les
    /// fenêtres ouvertes sont recréées et montrées, les fenêtres gardées lâchées (C-135).
    fn suivre_la_boucle(&self, ctx: &egui::Context) {
        // L'ancien contexte est lâché à la fin, hors du verrou.
        let ancienne = {
            let mut b = verrou(&self.boucle);
            if b.as_ref() == Some(ctx) {
                return;
            }
            b.replace(ctx.clone())
        };
        if ancienne.is_none() {
            return;
        }
        let (fenetres, garees) = {
            let r = verrou(&self.registre);
            let partantes = r.partantes.iter().map(|(_, f)| f.clone());
            let fenetres: Vec<Partagee> = r.fenetres.values().cloned().chain(partantes).collect();
            (fenetres, std::mem::take(&mut *verrou(&self.garage)))
        };
        for f in &fenetres {
            let hwnd = verrou(&f.fenetre).oublier_windows();
            f.marques.oubliee();
            if let Some(h) = hwnd {
                self.detruite(h);
            }
        }
        for g in garees {
            self.detruite(g.hwnd);
        }
        #[cfg(windows)]
        verrou(&PRISES).retain(|h| crate::systeme::fenetre_existe(*h));
    }

    /// Dessine les fenêtres ouvertes, à chaque image de la fenêtre principale, et ferme celles
    /// qui le demandent. Aucun verrou n'est tenu pendant le dessin d'un contenu : il peut
    /// ouvrir ou fermer d'autres fenêtres.
    pub fn montrer(&self, ctx: &egui::Context, palette: &Palette) {
        self.suivre_la_boucle(ctx);
        // Une fenêtre retirée qui n'a pas encore disparu : constatée dès qu'elle disparaît, sans
        // attendre un clic.
        let destruction = self.attente_destruction();
        if let Some(d) = destruction {
            self.reveiller_dans(d);
        }
        // Les fenêtres ouvertes et les fenêtres gardées, relevées ensemble : une ouverture venue
        // d'un autre fil est dans l'une ou dans l'autre (C-131).
        let (liste, mut garees, partantes) = {
            let mut r = verrou(&self.registre);
            let liste: Vec<(String, Partagee)> =
                r.fenetres.iter().map(|(c, f)| (c.clone(), f.clone())).collect();
            let garees: Vec<(String, ViewportBuilder, isize)> = verrou(&self.garage)
                .iter()
                .map(|g| (g.cle.clone(), g.ouverture.constructeur(), g.hwnd))
                .collect();
            (liste, garees, std::mem::take(&mut r.partantes))
        };
        // Les fenêtres fermées par leur poignée sont rangées d'abord.
        for (cle, f) in &partantes {
            self.retiree(ctx, cle, f, false);
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        // Les fenêtres montrées à egui dans cette image : jamais deux fois.
        let mut vues = Vec::new();
        for (cle, f) in liste {
            if partantes.iter().any(|(c, _)| *c == cle) && !f.marques.a_reprendre.load(Ordering::Acquire) {
                // Elle remplace une fenêtre rangée à l'instant, du même nom pour egui : dessinée à
                // l'image suivante (déjà demandée). Sauf si elle reprend une fenêtre gardée :
                // celle-ci doit être montrée à chaque image, et ne l'a pas été par la rangée (une
                // fenêtre gardée sous cette clé, c'est que la rangée n'en a jamais eu).
                continue;
            }
            if self.oter_si_voulu(&cle, &f) {
                self.retiree(ctx, &cle, &f, false);
                ctx.request_repaint_of(ViewportId::ROOT);
                continue;
            }
            self.raccorder(&cle, &f);
            // Relue pour chaque fenêtre : une destruction a pu être décidée dans cette image.
            let destruction = self.attente_destruction();
            let builder = verrou(&f.fenetre).ouverture.constructeur();
            let apres = if let Some(d) = f.marques.attente(std::time::Instant::now(), destruction) {
                // Création différée (nouvel essai, destruction en cours, changement
                // d'affichage) : `show_viewport_immediate` n'est PAS appelée pour cette
                // fenêtre dans cette image (une fenêtre jamais dessinée n'existe pas encore
                // pour egui : rien n'est détruit), et un réveil par message la reprend.
                self.reveiller_dans(d);
                continue;
            } else {
                let premiere = {
                    let g = verrou(&f.fenetre);
                    g.images == 0 && !g.montree
                };
                let debut = std::time::Instant::now();
                // La création de la fenêtre se passe dans cet appel : le chien de garde écrit
                // au journal celle qui ne finit pas.
                let _creation = premiere.then(|| {
                    let titre = verrou(&f.fenetre).titre.clone();
                    crate::sonde::creation(&titre)
                });
                vues.push(cle.clone());
                if let Some(s) = verrou(&f.suite).as_mut() {
                    s.vue = true;
                }
                let apres = self.image_ou_essai(ctx, &cle, &f, builder, palette);
                // Le premier dessin après un changement d'affichage, mesuré (la reprise s'est
                // bien passée, ou non).
                if premiere
                    && let Some(depuis) = depuis_le_changement()
                    && depuis < SUIVI_DE_LA_REPRISE
                {
                    let g = verrou(&f.fenetre);
                    if g.images > 0 {
                        crate::sonde::noter(format!(
                            "Fenêtre « {} » : premier dessin après le changement d'affichage de Windows : {} ms (le changement date de {} ms).",
                            g.titre,
                            debut.elapsed().as_millis(),
                            depuis.as_millis()
                        ));
                    }
                }
                apres
            };
            if apres == Apres::Fermer {
                // Fermée par son contenu (ou jamais créée) : ôtée tout de suite, une ouverture de
                // la même clé en fait une neuve, celle demandée entre-temps comprise (C-134).
                self.oter(&cle, &f);
                self.retiree(ctx, &cle, &f, true);
                // La fenêtre principale refait une image : la fenêtre fermée y est gardée
                // cachée (C-131), ou n'y est plus et egui la détruit.
                ctx.request_repaint_of(ViewportId::ROOT);
            } else {
                // Elle reste : une ouverture demandée avant cette image est servie. Lâchée une fois
                // le verrou rendu.
                let _servie = verrou(&f.suite).take_if(|s| s.vue);
            }
        }
        garees.retain(|g| !vues.contains(&g.0));
        self.garder(ctx, garees);
    }

    /// Une image de la fenêtre ; si eframe n'a pas pu la créer, un nouvel essai plus tard.
    ///
    /// Quand eframe ne peut pas créer la fenêtre de Windows ou son contexte OpenGL (Windows
    /// refait l'affichage : un écran retiré ou rendu, une carte graphique qui se relance), il
    /// rend la main sans dessiner, et egui panique (« the user callback was never called »).
    /// Sans ce garde-fou, la panique emportait toute la boucle des fenêtres (le volet et le
    /// petit menu étaient recréés, à froid, au milieu du changement d'affichage). Ici, la
    /// fenêtre attend [`NOUVEL_ESSAI`] et réessaie ; après [`CREATIONS_MAX`] échecs de suite,
    /// elle est fermée. Une panique du contenu lui-même (son dessin a commencé) suit son cours.
    fn image_ou_essai(
        &self,
        ctx: &egui::Context,
        cle: &str,
        f: &Partagee,
        builder: ViewportBuilder,
        palette: &Palette,
    ) -> Apres {
        let dessinee = std::cell::Cell::new(false);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ctx.show_viewport_immediate(id_de(cle), builder, |ui, classe| {
                dessinee.set(true);
                verrou(&f.fenetre).image(ui, classe, palette, &f.marques)
            })
        }));
        match r {
            Ok(apres) => {
                verrou(&f.fenetre).ratees = 0;
                *verrou(&f.marques.pas_avant) = None;
                apres
            }
            Err(p) if dessinee.get() => std::panic::resume_unwind(p),
            Err(_) => {
                // Panique rattrapée : son lieu ne doit pas être pris, plus tard, pour celui
                // d'une autre panique (la sonde le garde pour le journal).
                let _ = crate::sonde::lieu_de_la_derniere_panique();
                let (n, titre) = {
                    *verrou(&f.marques.pas_avant) = Some(std::time::Instant::now() + NOUVEL_ESSAI);
                    let mut g = verrou(&f.fenetre);
                    g.ratees = g.ratees.saturating_add(1);
                    (g.ratees, g.titre.clone())
                };
                if n >= CREATIONS_MAX {
                    crate::sonde::noter(format!(
                        "Fenêtre « {titre} » : Windows n'a pas pu la créer ({n} essais de suite) ; fermée."
                    ));
                    Apres::Fermer
                } else {
                    crate::sonde::noter(format!(
                        "Fenêtre « {titre} » : Windows n'a pas pu la créer (essai {n} sur {CREATIONS_MAX}) ; nouvel essai dans {} ms.",
                        NOUVEL_ESSAI.as_millis()
                    ));
                    self.reveiller_dans(NOUVEL_ESSAI);
                    Apres::Garder
                }
            }
        }
    }

    /// Montre à egui, vide et cachée, chaque fenêtre gardée relevée au début de l'image
    /// (`garees`), pour qu'il ne la détruise pas. Une fenêtre sortie du garage entre-temps est
    /// encore montrée si elle est reprise par une fenêtre pas encore dessinée (une ouverture
    /// venue d'un autre fil pendant l'image) ; détruite ou remplacée, elle ne l'est plus. Une
    /// fenêtre qu'eframe n'a pas pu dessiner est lâchée.
    fn garder(&self, ctx: &egui::Context, garees: Vec<(String, ViewportBuilder, isize)>) {
        for (cle, builder, h) in garees {
            let au_garage = verrou(&self.garage).iter().any(|g| g.cle == cle);
            let reprise = || {
                verrou(&self.registre)
                    .fenetres
                    .get(&cle)
                    .is_some_and(|f| f.marques.a_reprendre.load(Ordering::Acquire))
            };
            if !au_garage && !reprise() {
                continue;
            }
            // Reprise : la fenêtre qui la reprend retire la marque à sa première image.
            let marque = au_garage.then_some(h);
            if !montrer_vide(ctx, &cle, builder, marque) && au_garage {
                let h = {
                    let mut garage = verrou(&self.garage);
                    let i = garage.iter().position(|g| g.cle == cle);
                    i.map(|i| garage.remove(i).hwnd)
                };
                if let Some(h) = h {
                    self.detruite(h);
                }
            }
        }
    }

    /// Ôte la fenêtre de la liste des ouvertes.
    fn oter(&self, cle: &str, f: &Partagee) {
        verrou(&self.registre).oter(cle, f);
    }

    /// Ôte la fenêtre de la liste des ouvertes si elle doit se fermer ; vrai si c'est fait.
    /// Décidé et fait sous le même verrou : une ouverture de la même clé vient avant (elle la
    /// garde ouverte) ou après (elle en fait une neuve), jamais entre les deux, où elle était
    /// perdue (C-133).
    fn oter_si_voulu(&self, cle: &str, f: &Partagee) -> bool {
        let mut r = verrou(&self.registre);
        if !f.marques.fermer.load(Ordering::Acquire) {
            return false;
        }
        r.oter(cle, f);
        true
    }

    /// Une fenêtre jamais dessinée, ouverte pendant que celle d'avant, de la même clé, se
    /// fermait : la fenêtre de Windows d'avant a pu être gardée (C-131) après cette ouverture. Les
    /// deux ont le même nom pour egui : reprise maintenant, ou détruite si elle est d'une autre
    /// forme.
    fn raccorder(&self, cle: &str, f: &Partagee) {
        let ouverture = {
            let g = verrou(&f.fenetre);
            if g.images > 0 || g.hwnd.is_some() {
                return;
            }
            g.ouverture.clone()
        };
        if let Some((h, titre)) = self.reprendre(cle, &ouverture) {
            let mut g = verrou(&f.fenetre);
            g.hwnd = Some(h);
            g.titre = titre;
            g.voilee = Some(true);
            g.reprise = true;
            f.marques.reprise();
        }
    }

    /// Une fenêtre ôtée de la liste des ouvertes : son contenu l'apprend ; sa fenêtre de Windows
    /// est gardée cachée (C-131) ou laissée à egui, qui la détruit. `vue` : elle a été montrée à
    /// egui dans cette image.
    fn retiree(&self, ctx: &egui::Context, cle: &str, f: &Partagee, vue: bool) {
        f.marques.presence(false);
        let mut f = verrou(&f.fenetre);
        if !f.consulte {
            // Fermée par le logiciel ou par son contenu : le refus ne compte pas.
            let _ = f.contenu.peut_fermer(true);
        }
        let place = f.place();
        if let Some(h) = f.hwnd {
            let garee = Garee {
                cle: cle.into(),
                hwnd: h,
                ouverture: f.ouverture.clone(),
                titre: f.titre.clone(),
            };
            if !self.garer(ctx, garee, vue) {
                self.detruite(h);
            }
        }
        f.contenu.fermee(place);
    }

    /// La fenêtre de Windows `h` n'est plus montrée à egui : il la détruit à la fin de l'image,
    /// et les créations suivantes attendent sa disparition.
    fn detruite(&self, h: isize) {
        verrou(&PRISES).retain(|x| *x != h);
        verrou(&self.destructions).retiree(h, std::time::Instant::now());
    }

    /// Garde cachée la fenêtre de Windows d'une fenêtre qui se ferme (C-131). Rend `false` si
    /// elle ne peut pas l'être (réduite ou agrandie : la montrer de nouveau à sa taille d'avant
    /// la ferait apparaître trop tôt ; déjà détruite) : egui la détruit alors.
    fn garer(&self, ctx: &egui::Context, g: Garee, vue: bool) -> bool {
        #[cfg(windows)]
        {
            use windows::Win32::UI::WindowsAndMessaging::{WS_MAXIMIZE, WS_MINIMIZE};
            let (_, style) = crate::systeme::visible_et_style(g.hwnd);
            let style = style as u32;
            if !crate::systeme::fenetre_existe(g.hwnd) || style & (WS_MINIMIZE.0 | WS_MAXIMIZE.0) != 0 {
                return false;
            }
            // Voilée puis cachée tout de suite pour Windows ; winit l'apprend par l'ordre
            // (sinon il la remontrerait au prochain changement de ses réglages).
            crate::systeme::voiler(g.hwnd, true);
            crate::systeme::cacher(g.hwnd);
            crate::systeme::marquer_reduite(g.hwnd);
            ctx.send_viewport_cmd_to(id_de(&g.cle), ViewportCommand::Visible(false));
            if !vue && !montrer_vide(ctx, &g.cle, g.ouverture.constructeur(), Some(g.hwnd)) {
                // Pas montrée à egui dans cette image (fermée sans être dessinée) : montrée
                // maintenant, sinon il la détruirait à la fin de l'image.
                return false;
            }
            let trop = {
                let mut garage = verrou(&self.garage);
                garage.retain(|x| x.cle != g.cle);
                garage.push(g);
                let n = garage.len().saturating_sub(GARAGE_MAX);
                garage.drain(..n).map(|x| x.hwnd).collect::<Vec<_>>()
            };
            for h in trop {
                self.detruite(h);
            }
            true
        }
        #[cfg(not(windows))]
        {
            let _ = (ctx, g, vue);
            false
        }
    }

    /// La fenêtre gardée de cette clé, si elle a la même forme : sortie du garage, avec son titre
    /// (C-131). D'une autre forme, elle est détruite.
    fn reprendre(&self, cle: &str, ouverture: &Ouverture) -> Option<(isize, String)> {
        let g = {
            let mut garage = verrou(&self.garage);
            let i = garage.iter().position(|g| g.cle == cle)?;
            garage.remove(i)
        };
        if g.ouverture.meme_forme(ouverture) {
            Some((g.hwnd, g.titre))
        } else {
            self.detruite(g.hwnd);
            None
        }
    }

    /// Le nombre de fenêtres fermées gardées cachées (C-131). Pour les essais et le diagnostic.
    pub fn gardees(&self) -> usize {
        verrou(&self.garage).len()
    }
}

/// Le faux moteur de fenêtres des essais (partagé : egui n'en garde qu'un pour tout le
/// programme).
#[cfg(test)]
pub(crate) mod essais {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        /// Les fenêtres que le faux moteur a dessinées à la dernière image.
        pub(crate) static DESSINEES: RefCell<Vec<ViewportId>> = const { RefCell::new(Vec::new()) };
        /// Les fenêtres dont la croix est cliquée à la prochaine image.
        pub(crate) static CROIX: RefCell<Vec<ViewportId>> = const { RefCell::new(Vec::new()) };
        /// Le faux moteur rate la création des fenêtres (il rend la main sans dessiner, comme
        /// eframe quand Windows refuse la fenêtre ou son contexte OpenGL).
        pub(crate) static CREATION_RATEE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// Les fenêtres sont réduites dans la barre des tâches.
        pub(crate) static REDUITE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// Les ordres que les fenêtres ont donnés (taille, titre…), depuis le début.
        pub(crate) static ORDRES: RefCell<Vec<(ViewportId, ViewportCommand)>> = const { RefCell::new(Vec::new()) };
    }

    /// Un faux moteur de fenêtres : egui croit avoir de vraies fenêtres, rien ne s'ouvre.
    pub(crate) fn contexte() -> egui::Context {
        let ctx = egui::Context::default();
        ctx.set_embed_viewports(false);
        egui::Context::set_immediate_viewport_renderer(|ctx, mut vp| {
            if CREATION_RATEE.with(std::cell::Cell::get) {
                return;
            }
            DESSINEES.with(|d| d.borrow_mut().push(vp.ids.this));
            let mut input = egui::RawInput {
                viewport_id: vp.ids.this,
                ..Default::default()
            };
            let mut info = egui::ViewportInfo {
                minimized: Some(REDUITE.with(std::cell::Cell::get)),
                ..Default::default()
            };
            if CROIX.with(|c| c.borrow().contains(&vp.ids.this)) {
                info.events.push(egui::ViewportEvent::Close);
            }
            input.viewports.insert(vp.ids.this, info);
            let mut sortie = ctx.run_ui(input, |ui| (vp.viewport_ui_cb)(ui));
            sortie.textures_delta.clear();
        });
        ctx
    }

    /// Une image de la fenêtre principale ; rend les fenêtres dessinées et celles qu'egui
    /// garde.
    pub(crate) fn image(ctx: &egui::Context, f: &AutresFenetres) -> (Vec<ViewportId>, Vec<ViewportId>) {
        DESSINEES.with(|d| d.borrow_mut().clear());
        let p = Palette::de(&crate::theme::ChoixWindows::default());
        let mut sortie = ctx.run_ui(egui::RawInput::default(), |ui| f.montrer(ui.ctx(), &p));
        sortie.textures_delta.clear();
        ORDRES.with(|o| {
            for (id, v) in &sortie.viewport_output {
                o.borrow_mut().extend(v.commands.iter().map(|c| (*id, c.clone())));
            }
        });
        let dessinees = DESSINEES.with(|d| d.borrow().clone());
        let gardees = sortie
            .viewport_output
            .keys()
            .copied()
            .filter(|i| *i != ViewportId::ROOT)
            .collect();
        (dessinees, gardees)
    }
}

#[cfg(test)]
mod tests {
    use super::essais::{CREATION_RATEE, CROIX, contexte, image};
    use super::*;

    #[derive(Clone, Default)]
    struct Trace(Arc<Mutex<Vec<String>>>);

    struct Essai {
        nom: &'static str,
        trace: Trace,
        fermer_a: Option<u32>,
    }

    impl Contenu for Essai {
        fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
            ui.label(self.nom);
            self.trace.0.lock().unwrap().push(format!(
                "{} image {} montrée {}",
                self.nom, cadre.image, cadre.montree
            ));
            if Some(cadre.image) == self.fermer_a {
                cadre.fermer();
            }
        }

        fn fermee(&mut self, _place: Option<Place>) {
            self.trace.0.lock().unwrap().push(format!("{} fermée", self.nom));
        }
    }

    /// Le défaut corrigé : eframe ne peut pas créer la fenêtre (Windows refait l'affichage) et
    /// ne dessine rien ; egui paniquait (« the user callback was never called ») et la panique
    /// emportait la boucle des fenêtres. Maintenant : aucune panique, la fenêtre reste et
    /// réessaie ; dessinée dès que la création réussit ; après trois échecs de suite, fermée.
    #[test]
    fn creation_ratee_sans_panique_puis_nouvel_essai() {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let trace = Trace::default();
        f.ouvrir(
            "p",
            Ouverture::new("P", [200.0, 100.0]),
            Essai {
                nom: "p",
                trace: trace.clone(),
                fermer_a: None,
            },
        );
        CREATION_RATEE.with(|c| c.set(true));
        let (dessinees, _) = image(&ctx, &f);
        assert!(dessinees.is_empty());
        assert!(
            f.ouverte("p"),
            "une création ratée : la fenêtre attend un nouvel essai"
        );
        // Elle attend ~500 ms : les images qui suivent ne refont pas l'essai (ni ne le
        // comptent comme un échec de plus), et la fenêtre principale est réveillée après
        // l'attente, pas tout de suite.
        let attente = f.prochaine_image().expect("un nouvel essai est à faire");
        assert!(attente > std::time::Duration::from_millis(100), "{attente:?}");
        assert!(attente <= NOUVEL_ESSAI, "{attente:?}");
        for _ in 0..5 {
            let _ = image(&ctx, &f);
        }
        assert!(f.ouverte("p"), "pas d'essai avant la fin de l'attente");
        // La création réussit à l'essai suivant : dessinée, le compte repart.
        f.sans_attente();
        CREATION_RATEE.with(|c| c.set(false));
        let (dessinees, _) = image(&ctx, &f);
        assert_eq!(dessinees, vec![id_de("p")]);
        assert!(trace.0.lock().unwrap().iter().any(|l| l.starts_with("p image")));
        // Trois échecs de suite : fermée (son contenu l'apprend), la boucle continue.
        CREATION_RATEE.with(|c| c.set(true));
        for _ in 0..CREATIONS_MAX {
            f.sans_attente();
            let _ = image(&ctx, &f);
        }
        CREATION_RATEE.with(|c| c.set(false));
        assert!(!f.ouverte("p"), "abandonnée après {CREATIONS_MAX} échecs");
        assert!(trace.0.lock().unwrap().iter().any(|l| l == "p fermée"));
    }

    /// L'attente avant la création d'une fenêtre : après un changement d'affichage, jusqu'à la
    /// fin de la reprise ; après une création ratée, jusqu'au nouvel essai ; le plus long des
    /// deux ; rien sinon (dessiner tout de suite).
    #[test]
    fn attendre_ou_dessiner() {
        use std::time::Duration as D;
        let ms = D::from_millis;
        // Aucun changement d'affichage, aucun échec : dessiner.
        assert_eq!(attente_avant_creation(None, None, None), None);
        // Un changement d'affichage tout juste arrivé : attendre la reprise entière.
        assert_eq!(attente_avant_creation(Some(D::ZERO), None, None), Some(REPRISE));
        // À mi-chemin : attendre le reste.
        assert_eq!(attente_avant_creation(Some(ms(400)), None, None), Some(ms(600)));
        // Reprise finie (pile, ou bien après) : dessiner.
        assert_eq!(attente_avant_creation(Some(REPRISE), None, None), None);
        assert_eq!(attente_avant_creation(Some(D::from_secs(30)), None, None), None);
        // Une création ratée attend son nouvel essai ; avec un changement d'affichage : le plus
        // long des deux.
        assert_eq!(attente_avant_creation(None, Some(ms(500)), None), Some(ms(500)));
        assert_eq!(
            attente_avant_creation(Some(ms(900)), Some(ms(500)), None),
            Some(ms(500))
        );
        assert_eq!(
            attente_avant_creation(Some(ms(100)), Some(ms(500)), None),
            Some(ms(900))
        );
        // Un reste nul n'est pas une attente.
        assert_eq!(attente_avant_creation(None, Some(D::ZERO), None), None);
        // Jamais plus d'une seconde d'attente pour un changement d'affichage.
        assert!(REPRISE <= D::from_secs(1));
    }

    /// La création après destruction : rien ne se crée tant qu'une fenêtre retirée existe,
    /// ni pendant 100 ms après la dernière destruction ; une fenêtre qui ne disparaît pas
    /// n'attend pas plus de 2 s ; une destruction constatée tard date de son retrait.
    #[test]
    fn creation_apres_destruction() {
        use std::time::{Duration as D, Instant};
        let t0 = Instant::now();
        let ms = D::from_millis;
        // La décision pure.
        assert_eq!(attente_apres_destruction(false, None), None);
        assert_eq!(attente_apres_destruction(true, None), Some(VERIFICATION));
        assert_eq!(attente_apres_destruction(false, Some(ms(30))), Some(ms(70)));
        assert_eq!(attente_apres_destruction(false, Some(APRES_DESTRUCTION)), None);
        assert_eq!(attente_apres_destruction(false, Some(D::from_secs(9))), None);

        // Rien de retiré : créer.
        let mut d = Destructions::default();
        assert_eq!(d.attente(t0, |_| true), None);

        // Deux fenêtres retirées, encore là : attendre la vérification suivante.
        d.retiree(10, t0);
        d.retiree(11, t0);
        assert_eq!(d.attente(t0 + ms(5), |_| true), Some(VERIFICATION));
        // L'une détruite, l'autre encore là : toujours attendre.
        assert_eq!(d.attente(t0 + ms(20), |h| h == 11), Some(VERIFICATION));
        // Les deux détruites à t0 + 30 ms : encore 100 ms de calme.
        assert_eq!(d.attente(t0 + ms(30), |_| false), Some(APRES_DESTRUCTION));
        assert_eq!(d.attente(t0 + ms(80), |_| false), Some(ms(50)));
        // Le calme passé : créer.
        assert_eq!(d.attente(t0 + ms(130), |_| false), None);

        // Une fenêtre qui ne disparaît jamais n'arrête pas la création pour toujours.
        let mut d = Destructions::default();
        d.retiree(20, t0);
        assert_eq!(d.attente(t0 + ms(500), |_| true), Some(VERIFICATION));
        assert_eq!(d.attente(t0 + DESTRUCTION_MAX + ms(1), |_| true), None);

        // Détruite il y a longtemps (personne ne regardait) : pas de calme de plus.
        let mut d = Destructions::default();
        d.retiree(30, t0);
        assert_eq!(d.attente(t0 + D::from_secs(1), |_| false), None);
    }

    /// Une création différée (une fenêtre vient d'être retirée) ne montre rien à egui :
    /// `show_viewport_immediate` n'est pas appelée tant qu'on attend (sinon, hors du contexte de
    /// winit, eframe rend la main sans dessiner et egui paniquait). La reprise vient d'un réveil
    /// par message (`reveiller_dans`), pas d'une minuterie de repeinture ; puis la fenêtre est
    /// créée et dessinée.
    #[test]
    fn creation_differee_jamais_montree_puis_reveillee() {
        use std::time::{Duration as D, Instant};
        let ctx = contexte();
        let f = AutresFenetres::default();
        f.ouvrir("d", Ouverture::new("D", [100.0, 100.0]), Vide);
        // Une fenêtre vient d'être retirée : 100 ms de calme avant toute création.
        verrou(&f.destructions).retiree(1, Instant::now());
        for _ in 0..3 {
            let (dessinees, _) = image(&ctx, &f);
            assert!(
                dessinees.is_empty(),
                "création différée : rien à egui, {dessinees:?}"
            );
            assert!(f.ouverte("d"));
        }
        let attente = f.prochaine_image().expect("la création attend");
        assert!(attente > D::ZERO && attente <= APRES_DESTRUCTION, "{attente:?}");
        // Le réveil programmé sonne (par `reveiller`, pas par une repeinture d'egui).
        let fin = Instant::now() + D::from_secs(2);
        while f.reveils.load(std::sync::atomic::Ordering::Acquire) == 0 && Instant::now() < fin {
            std::thread::sleep(D::from_millis(10));
        }
        assert!(
            f.reveils.load(std::sync::atomic::Ordering::Acquire) >= 1,
            "réveil programmé"
        );
        // Le calme passé : la fenêtre est créée et dessinée.
        std::thread::sleep(APRES_DESTRUCTION + D::from_millis(50));
        let (dessinees, _) = image(&ctx, &f);
        assert_eq!(dessinees, vec![id_de("d")]);
    }

    /// Un contenu sans rien dedans.
    struct Vide;
    impl Contenu for Vide {
        fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {}
    }

    /// Le plus long qu'on attend un essai de verrous : au-delà, il est figé (son fil est laissé).
    const FIGE: std::time::Duration = std::time::Duration::from_secs(10);

    /// Fait `quoi` sur un fil à part ; l'essai échoue, au lieu de rester pris, s'il se fige.
    fn sans_se_figer(nom: &str, quoi: impl FnOnce() + Send + 'static) {
        let (fini, fin) = std::sync::mpsc::channel();
        let fil = std::thread::spawn(move || {
            quoi();
            let _ = fini.send(());
        });
        match fin.recv_timeout(FIGE) {
            Ok(()) => fil.join().expect("le fil de l'essai"),
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => panic!("{nom} : figé"),
            // Il a paniqué avant la fin : sa panique est celle de l'essai.
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                std::panic::resume_unwind(fil.join().expect_err("le fil de l'essai a paniqué"))
            }
        }
    }

    /// Un contenu qui agit sur les fenêtres pendant qu'il dessine, et pendant qu'il se ferme.
    struct Agit<D: FnMut(&AutresFenetres) + Send + 'static> {
        autres: AutresFenetres,
        agir: D,
    }

    impl<D: FnMut(&AutresFenetres) + Send + 'static> Contenu for Agit<D> {
        fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
            (self.agir)(&self.autres);
        }
        fn peut_fermer(&mut self, _: bool) -> bool {
            (self.agir)(&self.autres);
            true
        }
        fn fermee(&mut self, _: Option<Place>) {
            (self.agir)(&self.autres);
        }
    }

    /// C-133, un seul fil : un contenu agit sur **sa propre** fenêtre pendant son dessin, quand
    /// on lui demande de se fermer, et quand il est fermé. Avant : figé à coup sûr (sauf « cles »
    /// et « redessiner »).
    #[test]
    fn un_contenu_agit_sur_sa_propre_fenetre() {
        type Geste = fn(&AutresFenetres);
        let gestes: [(&str, Geste); 8] = [
            ("ouverte", |f| {
                let _ = f.ouverte("moi");
            }),
            ("devant", |f| f.devant("moi")),
            ("ouvrir", |f| {
                if f.ouverte("moi") {
                    f.ouvrir("moi", Ouverture::new("Moi", [100.0, 100.0]), Vide);
                }
            }),
            ("fermer", |f| f.fermer("moi")),
            ("tout_fermer", AutresFenetres::tout_fermer),
            ("a_faire", |f| {
                let _ = f.a_faire();
            }),
            ("cles", |f| {
                let _ = f.cles();
            }),
            ("redessiner", AutresFenetres::redessiner),
        ];
        for (nom, geste) in gestes {
            sans_se_figer(nom, move || {
                let ctx = contexte();
                let f = AutresFenetres::default();
                f.lier(Some(ctx.clone()));
                f.ouvrir(
                    "moi",
                    Ouverture::new("Moi", [100.0, 100.0]),
                    Agit {
                        autres: f.clone(),
                        agir: geste,
                    },
                );
                let _ = image(&ctx, &f);
                let _ = image(&ctx, &f);
                f.fermer("moi");
                let _ = image(&ctx, &f);
                let _ = image(&ctx, &f);
                assert!(!f.ouverte("moi"), "{nom} : pas fermée");
            });
        }
    }

    /// C-133, deux fils : un contenu ouvre une fenêtre pendant son dessin, un autre fil (l'icône,
    /// le logiciel) agit sur la sienne au même moment. Avant : chacun tenait le verrou que
    /// l'autre attendait.
    #[test]
    fn un_autre_fil_agit_pendant_le_dessin() {
        type Geste = fn(&AutresFenetres);
        let gestes: [(&str, Geste); 6] = [
            ("ouverte", |f| {
                let _ = f.ouverte("moi");
            }),
            ("devant", |f| f.devant("moi")),
            ("ouvrir", |f| {
                f.ouvrir("moi", Ouverture::new("Moi", [100.0, 100.0]), Vide);
            }),
            ("fermer", |f| f.fermer("moi")),
            ("tout_fermer", AutresFenetres::tout_fermer),
            ("a_faire", |f| {
                let _ = f.a_faire();
            }),
        ];
        for (nom, geste) in gestes {
            sans_se_figer(nom, move || {
                let ctx = contexte();
                let f = AutresFenetres::default();
                let (dessine, en_dessin) = std::sync::mpsc::channel();
                let (fait, geste_fait) = std::sync::mpsc::channel();
                let sans_attendre = Arc::new(AtomicBool::new(false));
                let s2 = sans_attendre.clone();
                f.ouvrir(
                    "moi",
                    Ouverture::new("Moi", [100.0, 100.0]),
                    Agit {
                        autres: f.clone(),
                        agir: move |f: &AutresFenetres| {
                            if dessine.send(()).is_ok()
                                && geste_fait.recv_timeout(std::time::Duration::from_secs(3)).is_ok()
                            {
                                // Le geste de l'autre fil a fini pendant ce dessin.
                                s2.store(true, Ordering::Release);
                            }
                            f.ouvrir("autre", Ouverture::new("Autre", [100.0, 100.0]), Vide);
                        },
                    },
                );
                let f2 = f.clone();
                let autre = std::thread::spawn(move || {
                    en_dessin.recv().expect("le dessin a commencé");
                    geste(&f2);
                    let _ = fait.send(());
                });
                let _ = image(&ctx, &f);
                autre.join().expect("l'autre fil");
                assert!(
                    sans_attendre.load(Ordering::Acquire),
                    "{nom} : a attendu la fin du dessin"
                );
            });
        }
    }

    /// C-133 : fermer puis ouvrir la même clé avant que la fenêtre soit partie la garde ouverte ;
    /// une fois ôtée, l'ouverture en fait une neuve. Jamais « déjà ouverte » pour une fenêtre
    /// qui part.
    #[test]
    fn une_ouverture_pendant_la_fermeture_n_est_pas_perdue() {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let o = || Ouverture::new("X", [100.0, 100.0]);
        f.ouvrir("x", o(), Vide);
        let _ = image(&ctx, &f);
        let partagee = verrou(&f.registre).fenetres.get("x").cloned().unwrap();
        // Fermée, puis rouverte avant d'être ôtée : elle reste, et reste dessinée.
        f.fermer("x");
        assert!(!f.ouvrir("x", o(), Vide), "encore là : pas neuve");
        assert!(!f.oter_si_voulu("x", &partagee), "ôtée malgré l'ouverture");
        let (dessinees, gardees) = image(&ctx, &f);
        assert_eq!(dessinees, vec![id_de("x")]);
        assert_eq!(gardees, vec![id_de("x")]);
        // Fermée et ôtée : l'ouverture suivante en fait une neuve.
        f.fermer("x");
        assert!(f.oter_si_voulu("x", &partagee));
        assert!(f.ouvrir("x", o(), Vide), "perdue : dite déjà ouverte");
        assert!(f.ouverte("x"));
        // Une fenêtre déjà remplacée n'emporte pas la neuve.
        f.oter("x", &partagee);
        assert!(f.ouverte("x"));
    }

    /// C-133 : la même clé rouverte pendant que la fenêtre d'avant se ferme : sa fenêtre de
    /// Windows, gardée (C-131) après cette ouverture, est reprise quand même (les deux ont le
    /// même nom pour egui) ; d'une autre forme, elle est détruite et la neuve attend.
    #[test]
    fn la_fenetre_gardee_pendant_l_ouverture_est_reprise() {
        let o = Ouverture::new("X", [100.0, 100.0]);
        let gardee = |ouverture: Ouverture| Garee {
            cle: "x".into(),
            hwnd: 1,
            ouverture,
            titre: "Avant".into(),
        };
        for (forme, reprise) in [(o.clone(), true), (o.clone().fixe(), false)] {
            let f = AutresFenetres::default();
            f.ouvrir("x", o.clone(), Vide);
            let partagee = verrou(&f.registre).fenetres.get("x").cloned().unwrap();
            f.raccorder("x", &partagee);
            assert_eq!(verrou(&partagee.fenetre).hwnd, None, "rien au garage");
            verrou(&f.garage).push(gardee(forme));
            f.raccorder("x", &partagee);
            assert_eq!(f.gardees(), 0);
            let g = verrou(&partagee.fenetre);
            assert_eq!(g.hwnd, reprise.then_some(1));
            assert_eq!(g.reprise, reprise);
            assert_eq!(
                partagee.marques.a_reprendre.load(Ordering::Acquire),
                reprise,
                "à montrer à egui avant sa première image"
            );
            assert_eq!(
                f.attente_destruction().is_some(),
                !reprise,
                "attend la destruction"
            );
        }
    }

    /// Un contenu qui se ferme lui-même pendant l'image `fermer_a` et rouvre sa clé au même
    /// moment ; ou seulement quand la croix le ferme (`fermer_a` : `None`).
    struct Revient {
        autres: AutresFenetres,
        trace: Trace,
        fermer_a: Option<u32>,
    }

    impl Revient {
        fn revenir(&self) {
            self.autres.ouvrir(
                "x",
                Ouverture::new("X", [100.0, 100.0]),
                Essai {
                    nom: "neuve",
                    trace: self.trace.clone(),
                    fermer_a: None,
                },
            );
        }
    }

    impl Contenu for Revient {
        fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
            if Some(cadre.image) == self.fermer_a {
                cadre.fermer();
                self.revenir();
            }
        }
        fn peut_fermer(&mut self, imposee: bool) -> bool {
            if !imposee {
                self.revenir();
            }
            true
        }
        fn fermee(&mut self, _: Option<Place>) {
            self.trace.0.lock().unwrap().push("ancienne fermée".into());
        }
    }

    /// C-134 : une ouverture demandée pendant qu'une fenêtre de la même clé se ferme (sa croix,
    /// son contenu) n'est jamais perdue : la neuve s'ouvre, avec le nouveau contenu. Avant : dite
    /// « déjà ouverte », puis plus rien à l'écran.
    #[test]
    fn une_fenetre_qui_se_ferme_se_rouvre() {
        for (nom, fermer_a, croix, du_dehors) in [
            ("la croix, rouverte par son contenu", None, true, false),
            ("son contenu", Some(3), false, false),
            ("la croix, rouverte juste avant par le logiciel", None, true, true),
        ] {
            let ctx = contexte();
            let f = AutresFenetres::default();
            let trace = Trace::default();
            let ancienne = Revient {
                autres: f.clone(),
                trace: trace.clone(),
                fermer_a,
            };
            f.ouvrir("x", Ouverture::new("X", [100.0, 100.0]), ancienne);
            let _ = image(&ctx, &f);
            let _ = image(&ctx, &f);
            if du_dehors {
                let neuve = Essai {
                    nom: "neuve",
                    trace: trace.clone(),
                    fermer_a: None,
                };
                f.ouvrir("x", Ouverture::new("X", [100.0, 100.0]), neuve);
            }
            if croix {
                CROIX.with(|c| c.borrow_mut().push(id_de("x")));
            }
            let _ = image(&ctx, &f);
            CROIX.with(|c| c.borrow_mut().clear());
            assert!(f.ouverte("x"), "{nom} : ouverture perdue");
            assert!(f.a_faire(), "{nom} : personne ne dessinera la neuve");
            let _ = image(&ctx, &f);
            let (dessinees, _) = image(&ctx, &f);
            assert_eq!(dessinees, vec![id_de("x")], "{nom}");
            let t = trace.0.lock().unwrap().clone();
            assert_eq!(
                t,
                vec![
                    "ancienne fermée",
                    "neuve image 1 montrée false",
                    "neuve image 2 montrée true"
                ],
                "{nom}"
            );
        }
    }

    /// C-134 : une fenêtre fermée par sa poignée et rouverte **pendant son propre dessin** (un
    /// bouton qui la remplace), que ce dessin la ferme aussi ou non : elle se ferme une seule fois, avant le premier dessin de la neuve.
    #[test]
    fn retiree_et_rouverte_pendant_son_dessin() {
        struct Remplace {
            autres: AutresFenetres,
            jeton: Arc<Mutex<Option<Jeton>>>,
            trace: Trace,
            ferme_aussi: bool,
        }
        impl Contenu for Remplace {
            fn dessiner(&mut self, _: &mut egui::Ui, cadre: &mut Cadre<'_>) {
                let Some(j) = verrou(&self.jeton).clone().filter(|_| cadre.image == 2) else {
                    return;
                };
                self.autres.retirer("x", &j);
                assert!(!self.autres.ouverte("x"));
                let neuve = Essai {
                    nom: "neuve",
                    trace: self.trace.clone(),
                    fermer_a: None,
                };
                let o = Ouverture::new("X", [100.0, 100.0]);
                assert!(self.autres.ouvrir("x", o, neuve), "une neuve");
                // Sans effet sur la neuve.
                self.autres.retirer("x", &j);
                assert!(self.autres.ouverte("x"));
                if self.ferme_aussi {
                    cadre.fermer();
                }
            }
            fn fermee(&mut self, _: Option<Place>) {
                self.trace.0.lock().unwrap().push("ancienne fermée".into());
            }
        }
        for ferme_aussi in [false, true] {
            let ctx = contexte();
            let f = AutresFenetres::default();
            let (trace, jeton) = (Trace::default(), Arc::new(Mutex::new(None)));
            *verrou(&jeton) = f.inscrire(
                "x",
                Ouverture::new("X", [100.0, 100.0]),
                Box::new(Remplace {
                    autres: f.clone(),
                    jeton: jeton.clone(),
                    trace: trace.clone(),
                    ferme_aussi,
                }),
            );
            for _ in 0..4 {
                let _ = image(&ctx, &f);
            }
            let (dessinees, _) = image(&ctx, &f);
            assert_eq!(dessinees, vec![id_de("x")]);
            let t = trace.0.lock().unwrap().clone();
            assert_eq!(t.iter().filter(|l| *l == "ancienne fermée").count(), 1, "{t:?}");
            assert_eq!(t[0], "ancienne fermée", "{t:?}");
            assert_eq!(t[1], "neuve image 1 montrée false", "{t:?}");
        }
    }

    /// C-134 : l'ouverture d'une fenêtre qui reste ouverte n'est pas gardée : son contenu est lâché
    /// à l'image suivante, et la fenêtre, fermée plus tard, ne se rouvre pas toute seule. Fermée
    /// par le logiciel après l'ouverture : elle se ferme aussi, sans rien rouvrir.
    #[test]
    fn une_ouverture_refusee_ne_revient_pas_plus_tard() {
        struct Compte(Arc<()>);
        impl Contenu for Compte {
            fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
                assert!(Arc::strong_count(&self.0) > 1);
            }
        }
        let o = || Ouverture::new("X", [100.0, 100.0]);
        for par_le_logiciel in [false, true] {
            let ctx = contexte();
            let f = AutresFenetres::default();
            let vivant = Arc::new(());
            f.ouvrir("x", o(), Vide);
            let _ = image(&ctx, &f);
            for _ in 0..3 {
                assert!(!f.ouvrir("x", o(), Compte(vivant.clone())), "déjà ouverte");
            }
            if par_le_logiciel {
                f.fermer("x");
            } else {
                let _ = image(&ctx, &f);
                assert!(f.ouverte("x"));
                assert_eq!(Arc::strong_count(&vivant), 1, "le contenu refusé est gardé");
                CROIX.with(|c| c.borrow_mut().push(id_de("x")));
            }
            let _ = image(&ctx, &f);
            CROIX.with(|c| c.borrow_mut().clear());
            assert!(f.cles().is_empty(), "rouverte toute seule");
            assert!(!f.ouverte("x"));
            assert_eq!(Arc::strong_count(&vivant), 1);
        }
    }

    /// C-133, C-134 : le contenu d'une ouverture refusée est lâché hors de tout verrou : en étant
    /// lâché, il peut appeler toutes les fonctions publiques.
    #[test]
    fn un_contenu_refuse_est_lache_hors_des_verrous() {
        struct Appelle(AutresFenetres);
        impl Contenu for Appelle {
            fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {}
        }
        impl Drop for Appelle {
            fn drop(&mut self) {
                assert_eq!(self.0.cles(), vec!["x".to_string()]);
            }
        }
        for avec_poignee in [true, false] {
            // Sur un fil à part : figé, il ferait échouer l'essai au lieu de l'arrêter.
            let (fini, attendu) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let f = AutresFenetres::default();
                let o = || Ouverture::new("X", [100.0, 100.0]);
                f.ouvrir("x", o(), Vide);
                for _ in 0..2 {
                    let contenu = Appelle(f.clone());
                    if avec_poignee {
                        assert!(f.inscrire("x", o(), Box::new(contenu)).is_none());
                    } else {
                        assert!(!f.ouvrir("x", o(), contenu));
                    }
                }
                f.fermer("x");
                fini.send(()).unwrap();
            });
            let r = attendu.recv_timeout(std::time::Duration::from_secs(5));
            assert!(r.is_ok(), "figée (avec poignée : {avec_poignee})");
        }
    }

    /// Une panique du contenu lui-même (son dessin a commencé) n'est pas prise pour une
    /// création ratée : elle suit son cours (la boucle la rattrape plus haut).
    #[test]
    fn panique_du_contenu_suit_son_cours() {
        struct Panique;
        impl Contenu for Panique {
            fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
                panic!("dessin (essai)");
            }
        }
        let ctx = contexte();
        let f = AutresFenetres::default();
        f.ouvrir("q", Ouverture::new("Q", [200.0, 100.0]), Panique);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| image(&ctx, &f)));
        assert!(r.is_err());
    }

    /// Un contenu qui refuse de se fermer tant que son enregistrement échoue.
    struct Refuse {
        trace: Trace,
        enregistre: Arc<std::sync::atomic::AtomicBool>,
    }

    impl Contenu for Refuse {
        fn dessiner(&mut self, ui: &mut egui::Ui, _: &mut Cadre<'_>) {
            ui.label("refuse");
        }

        fn peut_fermer(&mut self, imposee: bool) -> bool {
            let ok = self.enregistre.load(std::sync::atomic::Ordering::Relaxed);
            self.trace
                .0
                .lock()
                .unwrap()
                .push(format!("peut_fermer imposée {imposee} → {ok}"));
            ok
        }

        fn fermee(&mut self, _place: Option<Place>) {
            self.trace.0.lock().unwrap().push("fermée".into());
        }
    }

    /// La croix passe par le crochet : refusée, la fenêtre reste ouverte (et l'ordre
    /// d'annuler la fermeture part) ; acceptée, elle se ferme, sans second appel. Fermée par
    /// le logiciel, le crochet est appelé quand même (imposée), et son refus est ignoré.
    #[test]
    fn crochet_de_fermeture_avec_refus() {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let trace = Trace::default();
        let enregistre = Arc::new(std::sync::atomic::AtomicBool::new(false));
        f.ouvrir(
            "p",
            Ouverture::new("P", [200.0, 100.0]),
            Refuse {
                trace: trace.clone(),
                enregistre: enregistre.clone(),
            },
        );
        let _ = image(&ctx, &f);
        let _ = image(&ctx, &f);
        CROIX.with(|c| c.borrow_mut().push(id_de("p")));
        let _ = image(&ctx, &f);
        assert!(f.ouverte("p"), "refusée : reste ouverte");
        assert!(
            super::essais::ORDRES.with(|o| o
                .borrow()
                .iter()
                .any(|(i, c)| *i == id_de("p") && matches!(c, ViewportCommand::CancelClose))),
            "l'ordre d'annuler la fermeture part"
        );
        enregistre.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = image(&ctx, &f);
        assert!(f.cles().is_empty(), "acceptée : fermée");
        CROIX.with(|c| c.borrow_mut().clear());
        assert_eq!(
            trace.0.lock().unwrap().clone(),
            vec![
                "peut_fermer imposée false → false",
                "peut_fermer imposée false → true",
                "fermée"
            ]
        );
        // Imposée : le contenu est consulté, sa réponse ne retient rien.
        enregistre.store(false, std::sync::atomic::Ordering::Relaxed);
        let trace = Trace::default();
        f.ouvrir(
            "q",
            Ouverture::new("Q", [200.0, 100.0]),
            Refuse {
                trace: trace.clone(),
                enregistre,
            },
        );
        let _ = image(&ctx, &f);
        f.tout_fermer();
        let _ = image(&ctx, &f);
        assert!(f.cles().is_empty());
        assert_eq!(
            trace.0.lock().unwrap().clone(),
            vec!["peut_fermer imposée true → false", "fermée"]
        );
    }

    /// Un contenu pas prêt garde sa fenêtre cachée, même après ses deux images ; elle se montre
    /// à l'image qui suit le moment où il l'est.
    #[test]
    fn un_contenu_pas_pret_garde_sa_fenetre_cachee() {
        struct Attend(Arc<std::sync::atomic::AtomicBool>, Trace);
        impl Contenu for Attend {
            fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
                ui.label("attend");
                self.1
                    .0
                    .lock()
                    .unwrap()
                    .push(format!("image {} montrée {}", cadre.image, cadre.montree));
            }
            fn prete(&self) -> bool {
                self.0.load(std::sync::atomic::Ordering::Acquire)
            }
        }
        let ctx = contexte();
        let f = AutresFenetres::default();
        f.lier(Some(ctx.clone()));
        let (pret, trace) = (
            Arc::new(std::sync::atomic::AtomicBool::new(false)),
            Trace::default(),
        );
        f.ouvrir(
            "carte",
            Ouverture::new("Carte", [300.0, 200.0]).sans_focus(),
            Attend(pret.clone(), trace.clone()),
        );
        for _ in 0..4 {
            let _ = image(&ctx, &f);
        }
        assert!(f.a_faire(), "pas prête : encore cachée");
        pret.store(true, std::sync::atomic::Ordering::Release);
        let _ = image(&ctx, &f);
        assert!(!f.a_faire(), "prête : montrée");
        let t = trace.0.lock().unwrap().clone();
        assert_eq!(t[3], "image 4 montrée false", "{t:?}");
        assert_eq!(t[4], "image 5 montrée true", "{t:?}");
    }

    /// Une deuxième fenêtre s'ouvre puis se ferme dans la même boucle, sans en créer une
    /// autre ; elle est dessinée cachée deux fois avant d'être montrée.
    #[test]
    fn deuxieme_fenetre_ouverte_puis_fermee_dans_la_meme_boucle() {
        let ctx = contexte();
        let f = AutresFenetres::default();
        f.lier(Some(ctx.clone()));
        let trace = Trace::default();
        let id = id_de("lecture");
        assert!(f.ouvrir(
            "lecture",
            Ouverture::new("Lecture", [300.0, 200.0]),
            Essai {
                nom: "lecture",
                trace: trace.clone(),
                fermer_a: None,
            },
        ));
        assert!(
            f.a_faire(),
            "à ouvrir : une image même la fenêtre principale cachée"
        );
        let (d, g) = image(&ctx, &f);
        assert_eq!(d, vec![id]);
        assert_eq!(g, vec![id]);
        let _ = image(&ctx, &f);
        assert!(!f.a_faire(), "montrée : plus rien à faire");
        assert!(f.ouverte("lecture"));
        // Une deuxième ouverture de la même clé ne la recrée pas : elle passe devant.
        assert!(!f.ouvrir(
            "lecture",
            Ouverture::new("Lecture", [300.0, 200.0]),
            Essai {
                nom: "autre",
                trace: trace.clone(),
                fermer_a: None,
            },
        ));
        f.fermer("lecture");
        assert!(!f.ouverte("lecture"));
        assert!(f.a_faire());
        let (d, g) = image(&ctx, &f);
        assert!(d.is_empty(), "{d:?}");
        assert!(g.is_empty(), "egui détruit la fenêtre : {g:?}");
        assert!(f.cles().is_empty());
        let t = trace.0.lock().unwrap().clone();
        assert_eq!(
            t,
            vec![
                "lecture image 1 montrée false",
                "lecture image 2 montrée true",
                "lecture fermée",
            ]
        );
    }

    /// Plusieurs fenêtres à la fois ; la croix ou le contenu en ferment une, les autres
    /// restent.
    #[test]
    fn plusieurs_fenetres_et_croix() {
        let ctx = contexte();
        let f = AutresFenetres::default();
        let trace = Trace::default();
        for (cle, fermer_a) in [("a", None), ("b", Some(3)), ("c", None)] {
            f.ouvrir(
                cle,
                Ouverture::new(cle, [200.0, 100.0]),
                Essai {
                    nom: cle,
                    trace: trace.clone(),
                    fermer_a,
                },
            );
        }
        let (d, _) = image(&ctx, &f);
        assert_eq!(d.len(), 3);
        let _ = image(&ctx, &f);
        CROIX.with(|c| c.borrow_mut().push(id_de("a")));
        let _ = image(&ctx, &f);
        CROIX.with(|c| c.borrow_mut().clear());
        let (d, g) = image(&ctx, &f);
        assert_eq!(f.cles(), vec!["c".to_string()]);
        assert_eq!(d, vec![id_de("c")]);
        assert_eq!(g, vec![id_de("c")]);
        let t = trace.0.lock().unwrap().clone();
        assert!(t.contains(&"a fermée".to_string()), "{t:?}");
        assert!(t.contains(&"b fermée".to_string()), "{t:?}");
        f.tout_fermer();
        let (_, g) = image(&ctx, &f);
        assert!(g.is_empty());
    }

    /// Une fenêtre gardée n'est reprise que par une ouverture de la même forme (C-131) : le
    /// titre, la taille et la place peuvent changer ; le cadre, le focus, la barre des tâches,
    /// « toujours devant », le redimensionnement, la taille minimale et l'icône, non.
    #[test]
    fn fenetre_gardee_reprise_seulement_de_la_meme_forme() {
        let base = Ouverture::new("Lecture", [300.0, 200.0]);
        let pareilles = [
            Ouverture::new("Autre titre", [640.0, 480.0]),
            base.clone().place(Some([10, 20, 300, 200])),
            base.clone().loin_de(Some([5, 5])),
            base.clone().pose_par_le_contenu(),
        ];
        for o in &pareilles {
            assert!(base.meme_forme(o), "{o:?}");
        }
        let icone = egui::IconData {
            rgba: vec![255; 16 * 16 * 4],
            width: 16,
            height: 16,
        };
        let autres = [
            base.clone().sans_cadre(),
            base.clone().sans_focus(),
            base.clone().hors_barre_des_taches(),
            base.clone().toujours_devant(),
            base.clone().fixe(),
            base.clone().taille_min([100.0, 100.0]),
            base.clone().icone(icone),
        ];
        for o in &autres {
            assert!(!base.meme_forme(o), "{o:?}");
        }
        // Sans fenêtre de Windows (faux moteur), rien n'est gardé : egui détruit.
        let ctx = contexte();
        let f = AutresFenetres::default();
        f.ouvrir("g", base.clone(), Vide);
        let _ = image(&ctx, &f);
        f.fermer("g");
        let (_, g) = image(&ctx, &f);
        assert!(g.is_empty(), "{g:?}");
        assert_eq!(f.gardees(), 0);
    }

    /// Un contenu peut ouvrir une autre fenêtre pendant son dessin (aucun verrou tenu).
    #[test]
    fn un_contenu_ouvre_une_autre_fenetre() {
        struct Ouvre(AutresFenetres);
        impl Contenu for Ouvre {
            fn dessiner(&mut self, _: &mut egui::Ui, _: &mut Cadre<'_>) {
                self.0.ouvrir(
                    "fille",
                    Ouverture::new("Fille", [100.0, 100.0]),
                    Essai {
                        nom: "fille",
                        trace: Trace::default(),
                        fermer_a: None,
                    },
                );
            }
        }
        let ctx = contexte();
        let f = AutresFenetres::default();
        f.ouvrir("mere", Ouverture::new("Mère", [100.0, 100.0]), Ouvre(f.clone()));
        let _ = image(&ctx, &f);
        let (d, _) = image(&ctx, &f);
        assert_eq!(d.len(), 2);
    }
}
