//! La fenêtre « Signaler un problème » dans la boucle des fenêtres ; le détail et un exemple :
//! [`crate::signaler`]. Son dessin est dans `crate::dessin::signaler`, ses décisions dans le cœur
//! (`ic_coeur::gestes::signaler`).
//!
//! Rien de lent sur le fil des fenêtres : préparer, copier, enregistrer se font sur un fil à part,
//! qui envoie son résultat par un canal, lu à l'image suivante.
//!
//! - `sortie` : ce qu'elle demande à Windows, et que les essais imitent ;
//! - `essais` : les essais, sans fenêtre, sans fil, sans presse-papiers ni boîte de Windows.

mod sortie;

#[cfg(test)]
mod essais;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use ic_coeur::gestes::signaler::{Attente, Copies, sortie as octets, taille_d_ouverture};

use super::autres::{AutresFenetres, Cadre, Contenu, Ouverture};
use super::parametres::icone_fenetre;
use crate::apparence::{choix_windows, couleur};
use crate::bords::ignorer::ignorer;
use crate::dessin::signaler::{EtatSignaler, GesteSignaler, dessiner};
use crate::place::Place;
use crate::{Reglages, Textes};
use sortie::{Bord, BordWindows, Destination};

/// La clé de la fenêtre : une seule à la fois par logiciel.
pub const CLE: &str = "signaler-un-probleme";
/// Sa taille d'ouverture voulue et sa plus petite taille (points), décidées par le cœur ; sur un
/// petit écran, la taille d'ouverture est bornée à la zone de travail.
pub use ic_coeur::gestes::signaler::{TAILLE, TAILLE_MIN};

/// La taille d'ouverture que prend [`ouvrir`] : centrée sur l'écran de la souris, elle est bornée
/// à sa zone de travail (`lue` : largeur et hauteur en pixels, et échelle) ; sans elle (Windows
/// ne la donne pas), [`TAILLE`]. Le choix seul, sans Windows : la lecture est à part.
pub(crate) fn taille_choisie(lue: Option<([i32; 2], f32)>) -> [f32; 2] {
    lue.map_or(TAILLE, |(zone, echelle)| taille_d_ouverture(zone, echelle))
}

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
    let taille = taille_choisie(crate::systeme::zone_de_travail_de_la_souris());
    let ouverture = Ouverture::new(textes.signaler_titre, taille)
        .taille_min(TAILLE_MIN)
        .icone(icone_fenetre(reglages, choix_windows().sombre));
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

/// Ce qu'un travail rapporte.
#[derive(Debug, Clone)]
enum Resultat {
    Rapport(Result<String, String>),
    Copie(bool),
    /// `None` : l'utilisateur a annulé.
    Enregistrement(Option<bool>),
}

struct ContenuSignaler {
    etat: EtatSignaler,
    textes: Textes,
    /// Le nom du logiciel, pour le nom du fichier.
    logiciel: String,
    preparer: Arc<Preparer>,
    bord: Arc<dyn Bord>,
    /// Les résultats des fils à part, qui attendent l'image suivante.
    envoi: Sender<Resultat>,
    recus: Receiver<Resultat>,
    copies: Copies,
    /// Pour faire oublier les champs à egui à la fermeture.
    contexte: Option<egui::Context>,
}

impl ContenuSignaler {
    fn new(textes: &Textes, logiciel: &str, preparer: Arc<Preparer>, bord: Arc<dyn Bord>) -> ContenuSignaler {
        let (envoi, recus) = channel();
        ContenuSignaler {
            etat: EtatSignaler::default(),
            textes: textes.clone(),
            logiciel: logiciel.into(),
            preparer,
            bord,
            envoi,
            recus,
            copies: Copies::default(),
            contexte: None,
        }
    }

    /// Fait ce travail sur un fil à part ; `panne` : ce qu'il rapporte s'il plante, ou si le fil ne
    /// peut pas être lancé.
    fn lancer(&mut self, nom: &str, panne: Resultat, travail: impl FnOnce() -> Resultat + Send + 'static) {
        let (bord, envoi, si_plante) = (self.bord.clone(), self.envoi.clone(), panne.clone());
        let parti = self.bord.lancer(
            nom,
            Box::new(move || {
                let resultat = catch_unwind(AssertUnwindSafe(travail)).unwrap_or(si_plante);
                ignorer(
                    envoi.send(resultat),
                    "fenêtre fermée entre-temps : plus personne n'attend ce résultat",
                );
                bord.redessiner();
            }),
        );
        if !parti {
            self.recevoir(panne);
        }
    }

    fn faire(&mut self, geste: GesteSignaler, cadre: &mut Cadre<'_>) {
        match geste {
            GesteSignaler::Continuer => self.preparer(),
            GesteSignaler::Copier(texte) => self.copier(texte),
            GesteSignaler::Enregistrer => self.enregistrer(cadre.hwnd),
            GesteSignaler::Fermer => cadre.fermer(),
        }
    }

    fn preparer(&mut self) {
        if !self.etat.suivi.commencer(Attente::Preparation) {
            return;
        }
        let (preparer, description) = (self.preparer.clone(), self.etat.description.clone());
        self.lancer(
            "signaler : rapport",
            Resultat::Rapport(Err(String::new())),
            move || Resultat::Rapport(preparer(description)),
        );
    }

    fn copier(&mut self, texte: String) {
        if let Some(texte) = self.copies.demander(texte) {
            self.lancer_la_copie(texte);
        }
    }

    fn lancer_la_copie(&mut self, texte: String) {
        let bord = self.bord.clone();
        self.lancer("signaler : copie", Resultat::Copie(false), move || {
            Resultat::Copie(bord.copier(&texte))
        });
    }

    fn enregistrer(&mut self, fenetre: Option<isize>) {
        if !self.etat.suivi.commencer(Attente::Enregistrement) {
            return;
        }
        // Le texte de l'écran, au moment du clic.
        let octets_du_fichier = octets::octets_du_fichier(&self.etat.rapport);
        let nom = octets::nom_propose(&self.textes, &self.logiciel);
        let genre = self.textes.signaler_genre_fichier;
        let bord = self.bord.clone();
        self.lancer(
            "signaler : fichier",
            Resultat::Enregistrement(Some(false)),
            move || {
                Resultat::Enregistrement(match bord.destination(fenetre, &nom, genre) {
                    Destination::Fichier(f) => Some(bord.ecrire(&f, &octets_du_fichier)),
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
                self.etat.copie_finie(faite);
                if let Some(texte) = self.copies.finie() {
                    self.lancer_la_copie(texte);
                }
            }
            Resultat::Enregistrement(fait) => self.etat.suivi.enregistrement_fini(fait),
        }
    }
}

impl Contenu for ContenuSignaler {
    fn dessiner(&mut self, ui: &mut egui::Ui, cadre: &mut Cadre<'_>) {
        if cadre.image == 1 {
            self.contexte = Some(ui.ctx().clone());
            self.etat.oublier_les_champs(ui.ctx());
        }
        // Seulement ceux déjà arrivés : un travail lancé d'ici attend l'image suivante.
        let recus: Vec<Resultat> = self.recus.try_iter().collect();
        for resultat in recus {
            self.recevoir(resultat);
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && !self.etat.suivi.echap() {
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
