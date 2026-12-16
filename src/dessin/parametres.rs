//! Le dessin des Paramètres (bloc H de la refonte) : le squelette commun, d'après l'état que
//! tient le cœur (`ic_coeur::parametres`, bloc E). Ce module ne décide rien (le cœur le fait)
//! et n'ouvre aucune fenêtre (`crate::parametres::fenetre` le fait) ; il ne lit pas Windows :
//! les « effets d'animation » lui arrivent de [`crate::parametres`] ([`Parametres::dessiner`]).
//!
//! Un fichier par partie : la navigation à gauche (`navigation`), le contexte donné aux pages
//! du logiciel (`contexte`), les gestes rendus au logiciel (`gestes`), la bulle « Annuler » et
//! la carte « Conserver ? » (`bulles`), puis une page commune par fichier (`general`,
//! `mise_a_jour`, `a_propos`).

mod a_propos;
mod bulles;
mod contexte;
mod general;
mod gestes;
mod mise_a_jour;
mod navigation;

use std::time::Instant;

use crate::Reglages;
use crate::dessin::couleur::couleur;
use crate::mesures::NAVIGATION_MARGES as MARGE_NAVIGATION;
use crate::textes::{Textes, remplir};
use crate::theme::Palette;
use ic_coeur::parametres::{self as coeur, PageSuivie, SuiviNavigation};

use crate::parametres::modele;
pub use contexte::Contexte;
use modele::{Annulation, Conservation, Page};

/// Le logo dessiné, gardé entre deux images (une texture par taille et par thème).
struct Logo {
    /// Le contexte egui de la texture : dans un autre (la boucle des fenêtres relancée, C-135),
    /// elle ne vaut plus rien.
    contexte: egui::Context,
    pixels: u32,
    sombre: bool,
    texture: Option<egui::TextureHandle>,
}

/// Ce que la fenêtre des Paramètres retient entre deux images.
pub struct Parametres {
    /// La navigation, de haut en bas.
    pub pages: Vec<Page>,
    /// Le rang, dans `pages`, de la page montrée. Pour changer de page, passer par
    /// [`Parametres::aller_a`] : écrire ce champ laisse ouvertes la sous-page et les questions.
    pub page: usize,
    /// Le titre de la sous-page montrée dans la page, s'il y en a une.
    pub sous_page: Option<String>,
    /// Ce qui est écrit dans « Rechercher un paramètre ».
    pub recherche: String,
    /// Les changements que « Annuler » peut encore défaire.
    pub annulation: Annulation,
    /// « Conserver ces modifications ? » : ce qui attend la réponse.
    pub confirmation: Conservation,
    /// Le focus est déjà posé sur « Revenir » (le bouton par défaut) pour cette carte.
    focus_conserver: bool,
    /// Le redémarrage demandé par un réglage (la raison), jusqu'au redémarrage.
    pub redemarrage: Option<String>,
    /// Le brouillon entier du logiciel au début de l'image en cours (pour « Annuler »).
    avant_image: Option<modele::Instantane>,
    /// « Rétablir les réglages par défaut » attend sa confirmation.
    pub confirmer_retablir: bool,
    /// « Effacer le journal » attend sa confirmation.
    pub confirmer_effacer: bool,
    /// Où va le focus de l'utilisateur du clavier quand une question s'ouvre ou se referme.
    focus_attendu: general::FocusAttendu,
    /// Les textes avec lesquels la navigation a été faite (une autre langue la refait).
    textes: Textes,
    /// L'Accueil et les clés des pages propres avec lesquels la navigation a été faite :
    /// des pages qui changent (arrivées après l'ouverture) la refont.
    faite_avec: SuiviNavigation,
    logo: Option<Logo>,
    /// Le numéro de cette ouverture (les sections repliables repartent repliées).
    session: u64,
    /// Ce qui était tapé dans la recherche quand la page montrée a été choisie.
    recherche_page: String,
    /// Les « effets d'animation » de Windows, tels qu'ils étaient au début de l'image
    /// (donnés par [`crate::parametres`] : le dessin ne lit pas Windows).
    animations: bool,
}

/// Un numéro propre à chaque ouverture des Paramètres, pour que chacune reparte avec des
/// sections repliées. Sans compteur global (aucun état global dans le dessin) : `RandomState`
/// change de clé à chaque appel, donc deux ouvertures n'ont pas le même numéro.
fn numero_d_ouverture() -> u64 {
    use std::hash::BuildHasher;
    std::collections::hash_map::RandomState::new().hash_one(0u8)
}

/// La navigation, avec les mots que le logiciel donne pour les pages communes.
fn navigation_de(l: &dyn Reglages, textes: &Textes, accueil: bool, propres: &[Page]) -> Vec<Page> {
    let mut pages = modele::navigation(textes, accueil, propres);
    coeur::ajouter_mots_communs(&mut pages, |cle| l.mots_communs(cle));
    pages
}

impl Parametres {
    /// Les Paramètres de ce logiciel, à la page de cette clé (`None` ou inconnue : la première).
    pub fn new(l: &dyn Reglages, page: Option<&str>) -> Parametres {
        let textes = l.textes().clone();
        let accueil = l.accueil();
        let propres = l.pages();
        let faite_avec = SuiviNavigation::de(accueil, &propres);
        let pages = navigation_de(l, &textes, accueil, &propres);
        let page = modele::rang_de_page(&pages, page);
        Parametres {
            pages,
            page,
            sous_page: None,
            recherche: String::new(),
            annulation: Annulation::default(),
            confirmation: Conservation::default(),
            focus_conserver: false,
            redemarrage: None,
            avant_image: None,
            confirmer_retablir: false,
            confirmer_effacer: false,
            focus_attendu: general::FocusAttendu::default(),
            textes,
            faite_avec,
            logo: None,
            session: numero_d_ouverture(),
            recherche_page: String::new(),
            animations: true,
        }
    }

    /// Va à la page de cette clé, si elle existe.
    pub fn aller_a(&mut self, cle: &str) {
        if let Some(i) = coeur::rang_de_cle(&self.pages, cle) {
            self.montrer_la_page(i, String::new());
        }
    }

    /// Montre la page de ce rang, choisie en cherchant ces mots. **Le seul endroit de la
    /// bibliothèque qui change de page** (un logiciel peut écrire `page` lui-même) : la sous-page et
    /// les questions restées ouvertes (« effacer ? », « rétablir ? ») s'y referment. La même
    /// page gardée à un autre rang n'est pas un changement ([`Parametres::suivre`]).
    /// Les champs sont tous nommés, sans `..` : un champ neuf ne compile pas tant qu'on n'a pas
    /// décidé s'il se referme ou s'il se garde.
    fn montrer_la_page(&mut self, rang: usize, recherche: String) {
        let Parametres {
            // Ce qui change avec la page.
            page,
            sous_page,
            recherche_page,
            confirmer_retablir,
            confirmer_effacer,
            focus_attendu,
            // Ce qui se garde d'une page à l'autre.
            pages: _,
            recherche: _,
            annulation: _,
            confirmation: _,
            focus_conserver: _,
            redemarrage: _,
            avant_image: _,
            textes: _,
            faite_avec: _,
            logo: _,
            session: _,
            animations: _,
        } = self;
        *page = rang;
        *sous_page = None;
        *recherche_page = recherche;
        *confirmer_retablir = false;
        *confirmer_effacer = false;
        *focus_attendu = general::FocusAttendu::default();
    }

    /// Va à la page de cette clé comme si l'utilisateur avait tapé `tape` dans « Rechercher un
    /// paramètre » puis choisi cette page dans les résultats : les sections repliables qui
    /// contiennent ces mots s'ouvrent ([`Contexte::recherche`]).
    pub fn aller_a_par_recherche(&mut self, cle: &str, tape: &str) {
        self.aller_a(cle);
        self.recherche = tape.into();
        self.recherche_page = tape.trim().to_string();
    }

    /// La clé de la page montrée.
    pub fn cle(&self) -> &str {
        self.pages.get(self.page).map_or("", |p| p.cle.as_str())
    }

    /// Le titre de la fenêtre : « Paramètres de `<logiciel>` », dans la langue du logiciel.
    pub fn titre_fenetre(l: &dyn Reglages) -> String {
        remplir(l.textes().parametres_de, &[&l.identite().nom])
    }

    /// La langue, l'Accueil ou les pages propres ont changé (des pages envoyées après
    /// l'ouverture, par exemple) : la navigation est refaite. La page montrée reste si elle
    /// existe encore, sinon Général. Appelé à chaque image par [`Parametres::dessiner`] ; la
    /// comparaison ne porte que sur les clés.
    pub fn suivre(&mut self, l: &dyn Reglages) {
        let accueil = l.accueil();
        let propres = l.pages();
        let langue = *l.textes() != self.textes;
        let memes_pages = self.faite_avec.memes_pages(accueil, &propres);
        if !langue && memes_pages {
            return;
        }
        let cle = self.cle().to_string();
        if langue {
            self.textes = l.textes().clone();
        }
        if !memes_pages {
            self.faite_avec = SuiviNavigation::de(accueil, &propres);
        }
        self.pages = navigation_de(l, &self.textes, accueil, &propres);
        match coeur::page_suivie(&self.pages, &cle) {
            PageSuivie::Gardee(i) => self.page = i,
            PageSuivie::Perdue(i) => self.montrer_la_page(i, String::new()),
        }
    }

    /// Toute la fenêtre : navigation et page. `animations` : les « effets d'animation » de
    /// Windows (la rotation des chevrons) ; `maintenant` : l'heure de l'image.
    /// [`Parametres::dessiner`] les lit et appelle ceci.
    pub(crate) fn dessiner_avec(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        l: &dyn Reglages,
        (animations, maintenant): (bool, Instant),
    ) {
        self.animations = animations;
        self.suivre(l);
        self.tic_a(l, maintenant);
        let largeur = self.largeur_navigation(ui, l);
        let [g, d, h, b] = MARGE_NAVIGATION;
        egui::Panel::left("navigation")
            .exact_size(largeur)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(couleur(p.fond))
                    .inner_margin(egui::Margin {
                        left: g,
                        right: d,
                        top: h,
                        bottom: b,
                    }),
            )
            .show(ui, |ui| self.navigation(ui, p, l));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(couleur(p.fond))
                    .inner_margin(egui::Margin {
                        left: 18,
                        right: 4,
                        top: 22,
                        bottom: 0,
                    }),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Frame::new()
                            .inner_margin(egui::Margin {
                                left: 0,
                                right: 24,
                                top: 0,
                                bottom: 24,
                            })
                            .show(ui, |ui| {
                                ui.set_max_width(ui.available_width().max(300.0));
                                self.page_montree(ui, p, l, maintenant);
                            });
                    });
            });
        // « Conserver ces modifications ? », devant tout le reste.
        self.carte_conserver(ui, p, l, maintenant);
    }

    /// La page montrée. `maintenant` : l'heure de l'image, donnée par [`Parametres::dessiner`]
    /// (le dessin ne lit jamais l'horloge) et passée à chaque dessin qui date un geste : aucun
    /// geste ne se dessine sans elle.
    fn page_montree(&mut self, ui: &mut egui::Ui, p: &Palette, l: &dyn Reglages, maintenant: Instant) {
        let Some(page) = self.pages.get(self.page).cloned() else {
            return;
        };
        // Le bandeau de redémarrage, en haut de la page.
        self.bandeau_redemarrer(ui, p, l);
        self.entete(ui, p, &page.titre);
        self.avant_image = l.instantane();
        self.bulle_annuler(ui, p, l, maintenant);
        let communs = l.communs();
        // Chaque page a ses numéros : le focus posé sur un bouton ne passe pas à celui qu'une autre
        // page montre à la même place.
        ui.push_id(&page.cle, |ui| {
            // Complet : une page commune nouvelle ne part pas chez le logiciel sans qu'on le voie.
            match modele::PageCommune::de_cle(&page.cle) {
                Some(modele::PageCommune::General) => self.page_general(ui, p, l, &communs, maintenant),
                Some(modele::PageCommune::MiseAJour) => {
                    self.page_mise_a_jour(ui, p, l, &communs, maintenant);
                }
                Some(modele::PageCommune::APropos) => self.page_a_propos(ui, p, l, &communs, maintenant),
                // L'Accueil et les pages propres : dessinés par le logiciel, dans le cadre commun.
                Some(modele::PageCommune::Accueil) | None => {
                    self.avec_contexte(ui, p, l, maintenant, |l, ui, c| l.dessiner_page(&page.cle, ui, c));
                }
            }
        });
        // Le bas de la fenêtre, sous toutes les pages.
        self.avec_contexte(ui, p, l, maintenant, |l, ui, c| l.dessiner_pied(ui, c));
    }
}
