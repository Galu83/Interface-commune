//! Ce que partagent le fil principal (l'icône), le fil des fenêtres et le logiciel : les
//! demandes que l'icône envoie ([`Demande`]), l'aiguillage d'un clic ([`envoyer_le_clic`]) et
//! les liens ([`Liens`]). La décision du clic est dans le cœur (`ic_coeur::gestes::ouverture`,
//! bloc D).

use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use ic_coeur::gestes::ouverture::{
    DecisionDuClic, Ouvert, decider_le_clic, decider_le_clic_vu, phrase_du_clic,
};

use super::autres::AutresFenetres;
use super::canal::{Demandes, Reception};
use crate::bords::ignorer::ignorer;
use crate::bords::verrou::verrou;
use crate::place::Rect;
use crate::theme::Surface;

/// Ce que l'icône (fil principal) demande au fil des fenêtres.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Demande {
    /// Ouvrir le volet contre l'icône (rectangle de l'icône, en pixels) : clic gauche,
    /// Entrée ou Espace. `clic` : quand l'icône a été cliquée (le temps d'ouverture).
    Volet {
        /// Le rectangle de l'icône cliquée (pixels de l'écran).
        icone: Rect,
        /// L'instant du clic.
        clic: Instant,
    },
    /// Ouvrir le petit menu au point `ancre` (pixels) : clic droit, touche menu, Maj+F10.
    Menu {
        /// Le rectangle de l'icône cliquée (pixels de l'écran).
        icone: Rect,
        /// Le point d'où le menu s'ouvre (pixels de l'écran).
        ancre: [i32; 2],
        /// L'instant du clic.
        clic: Instant,
    },
    /// Les Paramètres, à cette page (sa clé) ou à la première : une fenêtre de plus de la
    /// boucle, à côté de la fenêtre du volet.
    Parametres(Option<String>),
    /// Le logiciel se ferme : le fil des fenêtres s'arrête.
    Quitter,
}

/// Ce qu'est devenu un clic sur une icône ([`envoyer_le_clic`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Aiguillage {
    /// Rien à faire de plus : le clic ferme la surface montrée, ou il est ignoré.
    Rien,
    /// La demande est partie au fil des fenêtres : réveiller la fenêtre prête
    /// ([`Liens::surface_prete`]) pour qu'elle se montre tout de suite. À 0 (Windows refuse
    /// l'opacité, ou la fenêtre se prépare), rien à réveiller : la demande suffit, lue environ
    /// 0,1 s plus tard.
    Envoye,
    /// Les fenêtres modernes sont impossibles (ou le fil des fenêtres ne répond plus) : le
    /// menu de secours de Windows, au point du clic.
    Secours,
}

/// Le clic sur une icône pour `surface` (le volet, ou le petit menu avec son point `ancre`),
/// par les mécanismes communs : ouvert devant les Paramètres, refermé par un second clic,
/// ignoré juste après une fermeture ([`decider_le_clic`]), envoyé au fil des fenêtres
/// ([`Demandes`]). Si le fil des fenêtres ne répond plus, l'icône passe au menu de secours pour
/// de bon ([`Liens::egui_impossible`]). Le même pour l'icône unique (`horloge`) et pour les
/// icônes d'une `zone`.
///
/// Une surface notée ouverte que Windows ne montre pas (cachée, ou réduite : elle ne ferait
/// aucune image et ne lirait jamais la demande de fermeture) n'est pas fermée : la demande
/// d'ouverture part ([`decider_le_clic_vu`]).
pub fn envoyer_le_clic(
    liens: &Liens,
    demandes: &Demandes,
    surface: Surface,
    icone: Rect,
    ancre: Option<[i32; 2]>,
    clic: Instant,
) -> Aiguillage {
    aiguiller_le_clic(liens, demandes, surface, icone, ancre, clic).0
}

/// [`envoyer_le_clic`], avec la ligne du journal d'un clic qui n'ouvre pas tout droit (fermé,
/// ignoré, ou rouvert parce que Windows ne montre pas la surface ; [`phrase_du_clic`]).
pub(crate) fn aiguiller_le_clic(
    liens: &Liens,
    demandes: &Demandes,
    surface: Surface,
    icone: Rect,
    ancre: Option<[i32; 2]>,
    clic: Instant,
) -> (Aiguillage, Option<String>) {
    if liens.egui_impossible.load(Ordering::Acquire) {
        return (Aiguillage::Secours, None);
    }
    let (ouvert, juste) = (liens.ouvert(), liens.juste_fermee(surface));
    let brute = decider_le_clic(ouvert, surface, juste);
    let finale = match brute {
        // Windows n'est lu que si le clic fermerait.
        DecisionDuClic::Fermer => decider_le_clic_vu(ouvert, surface, juste, liens.montree_pour_windows()),
        d @ (DecisionDuClic::Ouvrir | DecisionDuClic::Ignorer) => d,
    };
    let phrase = phrase_du_clic(surface, brute, finale);
    let aiguillage = match finale {
        DecisionDuClic::Fermer => {
            liens.fermer_au_clic(surface, clic);
            Aiguillage::Rien
        }
        DecisionDuClic::Ignorer => Aiguillage::Rien,
        DecisionDuClic::Ouvrir => {
            let d = match (surface, ancre) {
                (Surface::Menu, Some(ancre)) => Demande::Menu { icone, ancre, clic },
                (Surface::Menu, None) => Demande::Menu {
                    icone,
                    ancre: crate::place::centre_de(icone),
                    clic,
                },
                (Surface::Volet, _) => {
                    // Un clic sur l'icône montre le volet tel quel, sans alerte en attente.
                    liens.poser_alerte(None);
                    Demande::Volet { icone, clic }
                }
            };
            if demandes.send(d).is_err() {
                liens.egui_impossible.store(true, Ordering::Release);
                return (Aiguillage::Secours, phrase);
            }
            Aiguillage::Envoye
        }
    };
    (aiguillage, phrase)
}

/// Ouvre le volet **par le logiciel** (un raccourci clavier, sans clic sur l'icône) contre
/// l'icône `icone`, et y montre tout de suite l'alerte du choix `alerte` (`crate::alerte`) ;
/// `None` : le volet seul. Il ne se ferme jamais ainsi : déjà montré, il reste, et montre
/// l'alerte. Noté ouvert mais pas montré par Windows (caché ou réduit), il est redemandé, comme au
/// clic (C-146) ; en train de se fermer, aussi (A16-5). Le petit menu montré laisse la place au volet.
pub(crate) fn ouvrir_le_volet(
    liens: &Liens,
    demandes: &Demandes,
    icone: Rect,
    alerte: Option<String>,
    clic: Instant,
) -> Aiguillage {
    if liens.egui_impossible.load(Ordering::Acquire) {
        return Aiguillage::Secours;
    }
    liens.poser_alerte(alerte);
    // Réduit, il ne ferait aucune image : l'alerte ne se verrait pas, et rien ne le remontrerait.
    if liens.le_volet_reste() && liens.montree_pour_windows() != Some(false) {
        liens.redessiner();
        return Aiguillage::Rien;
    }
    if demandes.send(Demande::Volet { icone, clic }).is_err() {
        liens.egui_impossible.store(true, Ordering::Release);
        return Aiguillage::Secours;
    }
    Aiguillage::Envoye
}

/// La surface montrée, et si sa fermeture a commencé : elle reste montrée le temps du fondu.
#[derive(Default)]
struct Montre {
    quoi: Ouvert,
    se_ferme: bool,
}

/// Ce que partagent le fil principal (l'icône), le fil des fenêtres et le logiciel.
#[derive(Default)]
pub struct Liens {
    /// La fenêtre cachée du fil principal (0 tant qu'elle n'existe pas).
    pub(crate) fenetre: AtomicIsize,
    /// Le menu moderne n'a pas pu s'ouvrir : le menu de secours prend sa place.
    pub egui_impossible: AtomicBool,
    /// Le contexte egui de la fenêtre ouverte (pour la redessiner).
    pub contexte: Mutex<Option<egui::Context>>,
    montre: Mutex<Montre>,
    /// Le clic (volet ou petit menu) en train d'être ouvert : refait si la fenêtre est perdue
    /// avant de s'être montrée.
    en_cours: Mutex<Option<Demande>>,
    /// Quand le volet ou le petit menu s'est fermé, et lequel (un clic sur l'icône qui vient
    /// de le fermer, par la perte du focus, ne le rouvre pas).
    pub(crate) ferme_a: Mutex<Option<(Instant, Surface)>>,
    /// Le dernier clic sur l'icône qui a demandé une fermeture, et de quelle surface : venu après une
    /// demande d'ouverture pas encore lue, il l'annule ([`Liens::lire_l_ouverture`]).
    pub(super) clic_qui_ferme: Mutex<Option<(Instant, Surface)>>,
    /// La fenêtre du volet et du petit menu, prête et cachée (0 : pas prête). Le fil
    /// principal la montre lui-même au clic, encore transparente, pour qu'elle se dessine
    /// tout de suite.
    pub surface_prete: AtomicIsize,
    /// La fenêtre du volet et du petit menu, préparée (0 : aucune), que Windows ait accepté son
    /// opacité ou non : [`Liens::surface_prete`] ne la dit que dans le premier cas. Le clic y lit
    /// si la surface notée ouverte est vraiment montrée ([`aiguiller_le_clic`], C-146).
    fenetre_du_volet: AtomicIsize,
    /// La fenêtre du volet qui répond aux demandes de signe de vie de la sonde (`bords::signe`,
    /// C-132) ; valable seulement si c'est aussi [`Liens::surface_prete`].
    pub(super) surface_a_l_ecoute: AtomicIsize,
    /// Le logiciel se ferme : le fil des fenêtres ne prépare plus rien.
    pub(crate) quitter: AtomicBool,
    /// Le volet ou le petit menu montré doit se fermer.
    pub fermer: AtomicBool,
    /// Les Paramètres ouverts doivent montrer cette page.
    pub page_voulue: Arc<Mutex<Option<String>>>,
    /// Les Paramètres et les autres fenêtres du logiciel, dans la boucle des fenêtres.
    pub autres: AutresFenetres,
    /// Le choix dont le volet doit montrer l'alerte dès qu'il est montré
    /// ([`ouvrir_le_volet`], `crate::alerte`) ; pris par le volet.
    pub(crate) alerte_voulue: Mutex<Option<String>>,
}

impl Liens {
    /// Ce qui est ouvert : le volet ou le petit menu s'il est montré ; sinon les Paramètres
    /// s'ils sont ouverts.
    pub fn ouvert(&self) -> Ouvert {
        let o = verrou(&self.montre).quoi;
        if o == Ouvert::Rien && self.autres.ouverte(crate::parametres::CLE_FENETRE) {
            Ouvert::Parametres
        } else {
            o
        }
    }

    /// Retient ce qui est montré, pour [`Liens::ouvert`].
    pub fn mettre(&self, o: Ouvert) {
        *verrou(&self.montre) = Montre {
            quoi: o,
            se_ferme: false,
        };
    }

    /// La surface montrée commence à se fermer (jusqu'au prochain [`Liens::mettre`]).
    pub(super) fn noter_la_fermeture(&self) {
        verrou(&self.montre).se_ferme = true;
    }

    /// Le volet est noté ouvert, et rien ne le ferme : ni une demande pas encore lue, ni un fondu
    /// commencé. La demande se regarde d'abord : la fenêtre note le fondu avant de l'effacer.
    fn le_volet_reste(&self) -> bool {
        if self.fermer.load(Ordering::Acquire) {
            return false;
        }
        let m = verrou(&self.montre);
        m.quoi == Ouvert::Surface(Surface::Volet) && !m.se_ferme
    }

    /// La fenêtre du volet est préparée : le clic peut demander à Windows si elle est montrée.
    pub(crate) fn retenir_la_fenetre(&self, h: isize) {
        self.fenetre_du_volet.store(h, Ordering::Release);
    }

    /// La fenêtre du volet est-elle montrée pour Windows, visible et pas réduite ? `None` : aucune
    /// fenêtre connue.
    fn montree_pour_windows(&self) -> Option<bool> {
        crate::systeme::montree_pour_windows(self.fenetre_du_volet.load(Ordering::Acquire))
    }

    /// Plus aucune fenêtre du volet : ni prête à être montrée, ni à regarder au clic.
    pub(crate) fn plus_de_fenetre(&self) {
        self.surface_prete.store(0, Ordering::Release);
        self.fenetre_du_volet.store(0, Ordering::Release);
    }

    /// L'alerte que le volet montrera (`None` : aucune).
    pub(crate) fn poser_alerte(&self, cle: Option<String>) {
        *verrou(&self.alerte_voulue) = cle;
    }

    /// L'alerte que le volet doit montrer (retirée).
    pub(crate) fn prendre_alerte(&self) -> Option<String> {
        verrou(&self.alerte_voulue).take()
    }

    /// Le clic en train d'être ouvert (`None` : montré, ou abandonné).
    pub(crate) fn poser_en_cours(&self, d: Option<Demande>) {
        *verrou(&self.en_cours) = d;
    }

    /// Le clic qui était en train d'être ouvert (retiré).
    pub(crate) fn prendre_en_cours(&self) -> Option<Demande> {
        verrou(&self.en_cours).take()
    }

    /// La fenêtre du volet n'existe plus : plus rien n'est montré ni prêt, aucune fenêtre ne
    /// lit les demandes.
    pub(super) fn oublier_la_surface(&self, demandes: &Reception) {
        self.plus_de_fenetre();
        self.mettre(Ouvert::Rien);
        self.fermer.store(false, Ordering::Release);
        *verrou(&self.contexte) = None;
        self.autres.lier(None);
        self.autres.racine(0);
        demandes.racine(0);
        demandes.lecteur(None);
    }

    /// `surface` s'est fermée il y a moins d'[`ANTI_REBOND`](crate::fenetres::ANTI_REBOND) (le clic sur l'icône qui l'a
    /// fermée en lui prenant le focus ne doit pas la rouvrir aussitôt).
    pub(crate) fn juste_fermee(&self, surface: Surface) -> bool {
        let fermee = *verrou(&self.ferme_a);
        ic_coeur::gestes::ouverture::juste_fermee(fermee, surface, Instant::now())
    }

    /// Le contexte egui, le verrou rendu : egui ne s'appelle jamais en le tenant (il réveille le
    /// moteur des fenêtres, et un autre fil qui veut le contexte attendrait ; C-133).
    fn contexte_egui(&self) -> Option<egui::Context> {
        verrou(&self.contexte).clone()
    }

    /// Redessine les fenêtres ouvertes : à appeler quand l'état du logiciel change (le volet,
    /// les Paramètres et les autres fenêtres le montrent aussitôt : elles sont dessinées avec
    /// la fenêtre principale).
    pub fn redessiner(&self) {
        if let Some(c) = self.contexte_egui() {
            c.request_repaint();
        }
    }

    /// Ferme le volet ou le petit menu montré, à l'image suivante.
    pub fn fermer_la_fenetre(&self) {
        self.fermer.store(true, Ordering::Release);
        self.redessiner();
    }

    /// Un clic sur l'icône, fait à `clic`, ferme `surface`. Noté et demandé d'un seul geste, le verrou
    /// tenu : entre les deux, une demande plus ancienne lue par le fil des fenêtres l'effacerait.
    pub(super) fn fermer_au_clic(&self, surface: Surface, clic: Instant) {
        {
            let mut dernier = verrou(&self.clic_qui_ferme);
            *dernier = Some((clic, surface));
            self.fermer.store(true, Ordering::Release);
        }
        self.redessiner();
    }

    /// Une demande d'ouverture de `surface`, faite à `demande`, est lue. La dernière volonté gagne :
    /// elle efface la fermeture demandée avant elle, jamais celle d'un clic venu après (A16-5).
    pub(super) fn lire_l_ouverture(&self, surface: Surface, demande: Instant) {
        let dernier = verrou(&self.clic_qui_ferme);
        let apres = dernier.is_some_and(|(quand, s)| s == surface && quand > demande);
        self.fermer.store(apres, Ordering::Release);
    }

    /// Les Paramètres ouverts passent devant.
    pub(crate) fn mettre_devant(&self) {
        self.autres.devant(crate::parametres::CLE_FENETRE);
    }

    /// Montre les Paramètres sur cette page : ouverts, ils passent devant et changent de
    /// page ; sinon, ils s'ouvrent.
    pub fn montrer_page(&self, demandes: &Demandes, page: Option<String>) {
        if self.ouvert() == Ouvert::Parametres {
            if page.is_some() {
                *verrou(&self.page_voulue) = page;
            }
            self.mettre_devant();
        } else {
            ignorer(
                demandes.send(Demande::Parametres(page)),
                "plus de fil des fenêtres : le logiciel se ferme",
            );
        }
    }

    /// Fin du programme : fermer la fenêtre ouverte, quelle qu'elle soit, et ne plus rien
    /// préparer.
    pub fn tout_fermer(&self) {
        self.quitter.store(true, Ordering::Release);
        self.plus_de_fenetre();
        self.fermer.store(true, Ordering::Release);
        if let Some(c) = self.contexte_egui() {
            c.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use std::sync::atomic::AtomicU32;

    /// C-133 : le verrou du contexte n'est pas tenu pendant qu'egui est appelé, ni pour redessiner,
    /// ni pour fermer.
    #[test]
    fn egui_est_appele_sans_le_verrou_du_contexte() {
        type Geste = (&'static str, fn(&Liens));
        let gestes: [Geste; 4] = [
            ("redessiner", Liens::redessiner),
            ("fermer_la_fenetre", Liens::fermer_la_fenetre),
            ("tout_fermer", Liens::tout_fermer),
            ("fermer_au_clic", |l| {
                l.fermer_au_clic(Surface::Volet, Instant::now());
            }),
        ];
        for (nom, geste) in gestes {
            let liens = Arc::new(Liens::default());
            let ctx = egui::Context::default();
            let (appels, tenu) = (Arc::<AtomicU32>::default(), Arc::<AtomicBool>::default());
            let (l2, a2, t2) = (liens.clone(), appels.clone(), tenu.clone());
            ctx.set_request_repaint_callback(move |_| {
                a2.fetch_add(1, Ordering::AcqRel);
                if l2.contexte.try_lock().is_err() {
                    t2.store(true, Ordering::Release);
                }
            });
            *verrou(&liens.contexte) = Some(ctx);
            geste(&liens);
            assert!(
                appels.load(Ordering::Acquire) > 0,
                "{nom} : egui n'est pas appelé"
            );
            assert!(!tenu.load(Ordering::Acquire), "{nom} : verrou tenu");
            // Le contexte tient les liens, et les liens le contexte : séparés.
            let contexte = verrou(&liens.contexte).take();
            drop(contexte);
        }
    }
}
