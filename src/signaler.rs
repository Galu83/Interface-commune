//! La fenêtre « Signaler un problème », toute faite, que le logiciel ouvre d'un appel
//! ([`ouvrir`]). Deux écrans : « Que s'est-il passé ? », puis le rapport **en entier**, où
//! l'utilisateur retire ce qu'il veut avant de le copier ou de l'enregistrer, tel qu'à l'écran.
//!
//! Elle n'envoie rien, n'ouvre ni courriel ni page, et ne connaît pas le journal : le logiciel
//! reçoit la description et rend un texte.
//!
//! ```no_run
//! # fn exemple(
//! #     fenetres: interface_commune::autres_fenetres::AutresFenetres,
//! #     reglages: &dyn interface_commune::Reglages,
//! # ) {
//! use interface_commune::signaler;
//! signaler::ouvrir(&fenetres, reglages, |description| {
//!     // Sur un fil à part : peut prendre un instant, et peut échouer.
//!     Ok(format!("Rapport d'exemple\n\n{description}"))
//! });
//! # }
//! ```
//!
//! **Copier** dit à Windows de ne garder le texte ni dans l'historique du presse-papiers ni en
//! ligne ; Ctrl+C et Ctrl+X dans la fenêtre passent par le même chemin, jamais par la copie
//! ordinaire d'egui (`page::dessiner`).
//!
//! Rien de lent sur le fil des fenêtres : préparer, copier, enregistrer se font sur un fil à part,
//! qui dépose son résultat dans un courrier lu à l'image suivante.

mod page;
pub(crate) mod sortie;

#[cfg(test)]
mod essais;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

pub use page::{BoutonSignaler, DESCRIPTION_MAX, Ecran, EtatSignaler, Geste, dessiner};

use crate::apparence::{choix_windows, couleur};
use crate::autres_fenetres::{AutresFenetres, Cadre, Contenu, Ouverture};
use crate::place::Place;
use crate::{Reglages, Textes, parametres, systeme};
use page::{Attente, Avis};

/// La clé de la fenêtre : une seule à la fois par logiciel.
pub const CLE: &str = "signaler-un-probleme";
/// Sa taille d'ouverture et sa plus petite taille (points) : en entier sur un écran de
/// 1366 × 768 à 150 %, ou de 1920 × 1080 à 200 %.
pub const TAILLE: [f32; 2] = [600.0, 440.0];
pub const TAILLE_MIN: [f32; 2] = [360.0, 320.0];

/// Ce que le logiciel fournit : la description donne le rapport, ou la raison de l'échec, montrée
/// telle quelle (vide : aucune).
pub type Preparer = dyn Fn(String) -> Result<String, String> + Send + Sync;

/// Ouvre la fenêtre « Signaler un problème ». Déjà ouverte : elle passe devant, inchangée, et la
/// réponse est `false`.
///
/// `preparer` reçoit ce que l'utilisateur a décrit (peut-être rien) et rend le texte du rapport ;
/// il est appelé sur un fil à part, peut prendre un instant, échouer, et être appelé de nouveau
/// (l'utilisateur réessaie).
pub fn ouvrir(
    autres: &AutresFenetres,
    reglages: &dyn Reglages,
    preparer: impl Fn(String) -> Result<String, String> + Send + Sync + 'static,
) -> bool {
    let textes = reglages.textes();
    let ouverture = Ouverture::new(textes.signaler_titre, TAILLE)
        .taille_min(TAILLE_MIN)
        .icone(parametres::fenetre::icone_fenetre(
            reglages,
            choix_windows().sombre,
        ));
    let bord = BordWindows {
        autres: autres.clone(),
    };
    let contenu = ContenuSignaler::new(
        textes,
        &reglages.identite().nom,
        Arc::new(preparer),
        Arc::new(bord),
    );
    autres.ouvrir(CLE, ouverture, contenu)
}

// ---------------------------------------------------------------------------------------
// Le bord : ce que la fenêtre demande à Windows, et que les essais imitent

type Travail = Box<dyn FnOnce() + Send>;

/// Où enregistrer.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Destination {
    Fichier(PathBuf),
    Annulee,
    /// La boîte « Enregistrer sous » n'a pas pu s'ouvrir.
    Refusee,
}

trait Bord: Send + Sync {
    /// Fait ce travail sur un fil à part ; `false` : le fil n'a pas pu être lancé.
    fn lancer(&self, nom: &str, travail: Travail) -> bool;
    /// Copie ce texte, marqué « ni historique ni en ligne ».
    fn copier(&self, texte: &str) -> bool;
    /// Demande à l'utilisateur où enregistrer.
    fn destination(&self, proprietaire: Option<isize>, nom: &str, genre: &str) -> Destination;
    fn ecrire(&self, fichier: &Path, octets: &[u8]) -> bool;
    /// Une image de la fenêtre : un travail est fini.
    fn redessiner(&self);
}

struct BordWindows {
    autres: AutresFenetres,
}

impl Bord for BordWindows {
    fn lancer(&self, nom: &str, travail: Travail) -> bool {
        std::thread::Builder::new()
            .name(nom.into())
            .spawn(travail)
            .is_ok()
    }

    fn copier(&self, texte: &str) -> bool {
        systeme::presse_papiers::copier(texte)
    }

    fn destination(&self, proprietaire: Option<isize>, nom: &str, genre: &str) -> Destination {
        match systeme::enregistrer_sous::demander(proprietaire, nom, genre) {
            Ok(Some(fichier)) => Destination::Fichier(fichier),
            Ok(None) => Destination::Annulee,
            Err(_) => Destination::Refusee,
        }
    }

    fn ecrire(&self, fichier: &Path, octets: &[u8]) -> bool {
        ecrire(fichier, octets)
    }

    fn redessiner(&self) {
        self.autres.redessiner();
    }
}

/// Écrit le fichier choisi (Windows a déjà demandé s'il fallait en remplacer un).
fn ecrire(fichier: &Path, octets: &[u8]) -> bool {
    std::fs::write(fichier, octets).is_ok()
}

// ---------------------------------------------------------------------------------------
// La fenêtre

/// Ce qu'un travail rapporte.
#[derive(Debug, Clone)]
enum Resultat {
    Rapport(Result<String, String>),
    Copie(bool),
    /// `None` : l'utilisateur a annulé.
    Enregistrement(Option<bool>),
}

/// Les résultats qui attendent l'image suivante.
// VERROU : un fil à part y dépose, celui des fenêtres y prend ; tenu le temps d'un échange.
type Courrier = Arc<Mutex<Vec<Resultat>>>;

fn verrou(courrier: &Courrier) -> MutexGuard<'_, Vec<Resultat>> {
    courrier.lock().unwrap_or_else(PoisonError::into_inner)
}

struct ContenuSignaler {
    etat: EtatSignaler,
    textes: Textes,
    /// Le nom du logiciel, pour le nom du fichier.
    logiciel: String,
    preparer: Arc<Preparer>,
    bord: Arc<dyn Bord>,
    courrier: Courrier,
    /// Une copie à la fois : la dernière demandée attend son tour, les autres sont oubliées.
    copie_en_cours: bool,
    copie_suivante: Option<String>,
    /// Pour faire oublier les champs à egui à la fermeture.
    contexte: Option<egui::Context>,
}

impl ContenuSignaler {
    fn new(textes: &Textes, logiciel: &str, preparer: Arc<Preparer>, bord: Arc<dyn Bord>) -> ContenuSignaler {
        ContenuSignaler {
            etat: EtatSignaler::default(),
            textes: textes.clone(),
            logiciel: logiciel.into(),
            preparer,
            bord,
            courrier: Courrier::default(),
            copie_en_cours: false,
            copie_suivante: None,
            contexte: None,
        }
    }

    /// Fait ce travail sur un fil à part ; `panne` : ce qu'il rapporte s'il plante, ou si le fil ne
    /// peut pas être lancé.
    fn lancer(&mut self, nom: &str, panne: Resultat, travail: impl FnOnce() -> Resultat + Send + 'static) {
        let (bord, courrier, si_plante) = (self.bord.clone(), self.courrier.clone(), panne.clone());
        let parti = self.bord.lancer(
            nom,
            Box::new(move || {
                let resultat = catch_unwind(AssertUnwindSafe(travail)).unwrap_or(si_plante);
                verrou(&courrier).push(resultat);
                bord.redessiner();
            }),
        );
        if !parti {
            self.recevoir(panne);
        }
    }

    fn faire(&mut self, geste: Geste, cadre: &mut Cadre<'_>) {
        match geste {
            Geste::Continuer => self.preparer(),
            Geste::Copier(texte) => self.copier(texte),
            Geste::Enregistrer => self.enregistrer(cadre.hwnd),
            Geste::Fermer => cadre.fermer(),
        }
    }

    fn preparer(&mut self) {
        if self.etat.attente.is_some() {
            return;
        }
        self.etat.attente = Some(Attente::Preparation);
        self.etat.avis = Some(Avis::Preparation);
        let (preparer, description) = (self.preparer.clone(), self.etat.description.clone());
        self.lancer(
            "signaler : rapport",
            Resultat::Rapport(Err(String::new())),
            move || Resultat::Rapport(preparer(description)),
        );
    }

    fn copier(&mut self, texte: String) {
        if self.copie_en_cours {
            self.copie_suivante = Some(texte);
            return;
        }
        self.copie_en_cours = true;
        let bord = self.bord.clone();
        self.lancer("signaler : copie", Resultat::Copie(false), move || {
            Resultat::Copie(bord.copier(&texte))
        });
    }

    fn enregistrer(&mut self, fenetre: Option<isize>) {
        if self.etat.attente.is_some() {
            return;
        }
        self.etat.attente = Some(Attente::Enregistrement);
        self.etat.avis = None;
        // Le texte de l'écran, au moment du clic.
        let octets = sortie::octets_du_fichier(&self.etat.rapport);
        let nom = sortie::nom_propose(&self.textes, &self.logiciel);
        let genre = self.textes.signaler_genre_fichier;
        let bord = self.bord.clone();
        self.lancer(
            "signaler : fichier",
            Resultat::Enregistrement(Some(false)),
            move || {
                Resultat::Enregistrement(match bord.destination(fenetre, &nom, genre) {
                    Destination::Fichier(f) => Some(bord.ecrire(&f, &octets)),
                    Destination::Annulee => None,
                    Destination::Refusee => Some(false),
                })
            },
        );
    }

    fn recevoir(&mut self, resultat: Resultat) {
        match resultat {
            Resultat::Rapport(Ok(texte)) => self.etat.rapport_pret(&texte),
            Resultat::Rapport(Err(raison)) => self.etat.preparation_ratee(&raison),
            Resultat::Copie(faite) => {
                self.copie_en_cours = false;
                self.etat.copie_finie(faite);
                if let Some(texte) = self.copie_suivante.take() {
                    self.copier(texte);
                }
            }
            Resultat::Enregistrement(fait) => {
                self.etat.attente = None;
                self.etat.avis = fait.map(|f| {
                    if f {
                        Avis::Enregistre
                    } else {
                        Avis::EnregistrementRefuse
                    }
                });
            }
        }
    }
}

impl Contenu for ContenuSignaler {
    fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        if cadre.image == 1 {
            self.contexte = Some(ui.ctx().clone());
            self.etat.oublier_les_champs(ui.ctx());
        }
        let recus = std::mem::take(&mut *verrou(&self.courrier));
        for resultat in recus {
            self.recevoir(resultat);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !self.etat.echap() {
            cadre.fermer();
            return;
        }
        let p = cadre.palette;
        let geste = egui::Frame::new()
            .fill(couleur(p.fond))
            .show(ui, |ui| dessiner(ui, p, &self.textes, &mut self.etat))
            .inner;
        if let Some(g) = geste {
            self.faire(g, cadre);
            // Ce qu'il change se voit à l'image suivante.
            ui.ctx().request_repaint();
        }
    }

    fn fermee(&mut self, _place: Option<Place>) {
        if let Some(ctx) = self.contexte.take() {
            self.etat.oublier_les_champs(&ctx);
        }
    }
}
