//! Ce qui touche à la boucle dans les fenêtres toutes faites : la poignée, l'ouverture, le
//! rappel, la hauteur demandée à Windows ; le détail : [`crate::toutes_faites`].

use std::sync::{Arc, Mutex};
use std::time::Instant;

use eframe::egui::{self, Ui, ViewportCommand, vec2};
use ic_coeur::gestes::simple::HAUTEUR_A_L_OUVERTURE;
use ic_coeur::gestes::toutes_faites::{Echap, apres_echap, phrase_changement_remplace};

use super::autres::{AutresFenetres, Cadre, Contenu, Jeton, Ouverture};
use crate::Textes;
use crate::bords::verrou::verrou;
use crate::dessin::couleur::couleur;
use crate::mesures::LECTURE_BARRE_MARGES;
use crate::place::Place;
use crate::theme::Palette;

use crate::dessin::toutes_faites::{
    ClicSimple, EtatLecture, EtatSimple, Lecture, Simple, dessiner_lecture, dessiner_simple,
};

// ======================================================================================
// La poignée commune
// ======================================================================================

struct Partage<T> {
    /// Partagées sans copie : le dessin en prend une part à chaque image, un changement les
    /// remplace.
    donnees: Arc<T>,
    fermer: bool,
}

type Partagee<T> = Arc<Mutex<Partage<T>>>;

/// Ce qu'il faut dessiner, pris sous le verrou (une part des données, sans les copier), le
/// verrou rendu aussitôt : egui ne s'appelle jamais en le tenant (`docs/ORGANIGRAMME.md`, §6).
/// `None` : la poignée a demandé la fermeture.
fn a_dessiner<T>(partage: &Partagee<T>) -> Option<Arc<T>> {
    let g = verrou(partage);
    (!g.fermer).then(|| Arc::clone(&g.donnees))
}

/// Ce qui reste au logiciel d'une fenêtre toute faite ouverte : la changer, la fermer. Se
/// clone et s'utilise depuis n'importe quel fil.
pub struct Poignee<T> {
    partage: Partagee<T>,
    autres: AutresFenetres,
    cle: String,
    /// La fenêtre de cette poignée, et pas une autre ouverte plus tard sous la même clé.
    jeton: Jeton,
}

impl<T> Clone for Poignee<T> {
    fn clone(&self) -> Self {
        Poignee {
            partage: self.partage.clone(),
            autres: self.autres.clone(),
            cle: self.cle.clone(),
            jeton: self.jeton.clone(),
        }
    }
}

impl<T> Poignee<T> {
    /// Change ce que montre la fenêtre ; elle se redessine. `f` travaille sur une copie, le
    /// verrou rendu : elle peut rappeler la poignée sans interblocage. Un changement fait pendant
    /// `f` (par `f` elle-même, ou depuis un autre fil) est remplacé par celui-ci, le dernier
    /// fini : il est perdu, et le journal le dit. Pour changer deux choses, un seul `changer`.
    pub fn changer(&self, f: impl FnOnce(&mut T))
    where
        T: Clone,
    {
        self.changer_en_notant(f, crate::sonde::noter);
    }

    /// [`Poignee::changer`], la perte notée par `noter`.
    fn changer_en_notant(&self, f: impl FnOnce(&mut T), noter: impl FnOnce(String))
    where
        T: Clone,
    {
        let avant = Arc::clone(&verrou(&self.partage).donnees);
        let mut copie = T::clone(&avant);
        f(&mut copie);
        let remplace = {
            let mut g = verrou(&self.partage);
            let remplace = !Arc::ptr_eq(&g.donnees, &avant);
            g.donnees = Arc::new(copie);
            remplace
        };
        if remplace {
            noter(phrase_changement_remplace(&self.cle));
        }
        self.autres.redessiner();
    }

    /// Lit ce que montre la fenêtre. `f` est appelée le verrou rendu : elle peut rappeler la
    /// poignée sans interblocage.
    pub fn lire<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        let donnees = Arc::clone(&verrou(&self.partage).donnees);
        f(&donnees)
    }

    /// Ferme la fenêtre : plus ouverte dès maintenant (une ouverture de la même clé en fait une
    /// neuve), elle disparaît à l'image suivante.
    pub fn fermer(&self) {
        verrou(&self.partage).fermer = true;
        self.autres.retirer(&self.cle, &self.jeton);
    }

    /// La fenêtre est-elle encore ouverte ?
    pub fn ouverte(&self) -> bool {
        !verrou(&self.partage).fermer && self.autres.ouverte(&self.cle)
    }

    /// Depuis quand la fenêtre est **vraiment à l'écran**, sans interruption : pour refuser un clic
    /// qui visait autre chose, quand elle vient d'apparaître sous la souris. `None` : pas encore
    /// (l'ouverture ne fait que la demander, elle peut attendre une seconde ou plus), réduite, ou
    /// fermée : un clic est alors à refuser. Repart de zéro quand elle est cachée, réduite, ou
    /// vient de passer devant les autres (une même clé rouverte la fait passer devant).
    ///
    /// Se lit de n'importe quel fil, et pendant un rappel (celui d'un clic). Une fenêtre couverte
    /// par celle d'un autre programme compte comme étant à l'écran : Windows ne le dit pas. Et un
    /// clic fait pendant que le fil des fenêtres est figé n'arrive qu'après : si le gel commence
    /// juste après l'affichage, ce clic trop tôt paraît assez tardif.
    pub fn montree_depuis(&self) -> Option<Instant> {
        self.jeton.montree_depuis()
    }

    /// La clé donnée à l'ouverture.
    pub fn cle(&self) -> &str {
        &self.cle
    }
}

/// Ouvre la fenêtre d'un contenu toute faite fait de `donnees`, et rend sa poignée ; `None` si
/// une fenêtre de cette clé est déjà ouverte.
fn ouvrir<T, C: Contenu>(
    autres: &AutresFenetres,
    cle: &str,
    ouverture: Ouverture,
    donnees: T,
    contenu: impl FnOnce(Partagee<T>) -> C,
) -> Option<Poignee<T>> {
    let partage = Arc::new(Mutex::new(Partage {
        donnees: Arc::new(donnees),
        fermer: false,
    }));
    let jeton = autres.inscrire(cle, ouverture, Box::new(contenu(partage.clone())))?;
    Some(Poignee {
        partage,
        autres: autres.clone(),
        cle: cle.into(),
        jeton,
    })
}

// ======================================================================================
// La fenêtre simple
// ======================================================================================

/// Ce que l'utilisateur fait d'une fenêtre simple.
#[derive(Debug, Clone, PartialEq)]
pub enum Reponse {
    /// Un bouton est validé, sa confirmation comprise s'il en demande une.
    Clic(ClicSimple),
    /// La fenêtre s'est fermée (croix, Échap, ou la poignée).
    Fermee,
}

/// La poignée d'une fenêtre simple, rendue par [`ouvrir_simple`].
pub type FenetreSimple = Poignee<Simple>;

struct ContenuSimple {
    partage: Partagee<Simple>,
    textes: Textes,
    etat: EtatSimple,
    rappel: Box<dyn FnMut(Reponse) + Send>,
    /// La hauteur demandée à Windows (points).
    hauteur_posee: f32,
}

impl Contenu for ContenuSimple {
    fn dessiner(&mut self, ui: &mut Ui, cadre: &mut Cadre<'_>) {
        let p = cadre.palette;
        if cadre.image == 1 {
            // Une fenêtre de Windows neuve : sa taille aussi est à poser.
            self.hauteur_posee = 0.0;
            self.etat.fenetre_neuve();
        }
        let echap = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let Some(donnees) = a_dessiner(&self.partage) else {
            cadre.fermer();
            return;
        };
        let largeur = donnees.largeur_fenetre();
        let mut clic = None;
        egui::Frame::new().fill(couleur(p.fond)).show(ui, |ui| {
            clic = dessiner_simple(ui, p, &self.textes, &donnees, &mut self.etat);
        });
        if echap {
            match apres_echap(self.etat.confirmation_en_attente()) {
                Echap::AbandonnerLaConfirmation => self.etat.abandonner(),
                Echap::Fermer => cadre.fermer(),
            }
        }
        let h = self.etat.hauteur;
        if h > 0.0 && (h - self.hauteur_posee).abs() > 1.0 {
            // La fenêtre prend la hauteur de son contenu.
            self.hauteur_posee = h;
            ui.ctx()
                .send_viewport_cmd(ViewportCommand::InnerSize(vec2(largeur, h)));
        }
        if let Some(c) = clic {
            (self.rappel)(Reponse::Clic(c));
        }
    }

    fn fermee(&mut self, _place: Option<Place>) {
        verrou(&self.partage).fermer = true;
        (self.rappel)(Reponse::Fermee);
    }
}

/// Ouvre une fenêtre simple parmi les fenêtres de la boucle. `ouverture` donne son titre (la
/// barre de titre) et son icône ; sa taille suit le contenu. `None` si une fenêtre de cette
/// clé est déjà ouverte (elle passe devant, inchangée) ; pas si sa poignée vient de la fermer
/// ([`Poignee::fermer`]) : la neuve la remplace aussitôt (C-134). `None` : la neuve ne s'ouvre
/// jamais, même si l'autre se ferme au même moment (sa croix) ; une fenêtre ouverte ici a toujours
/// sa poignée. **La clé va au journal** ([`AutresFenetres::ouvrir`]).
pub fn ouvrir_simple(
    autres: &AutresFenetres,
    cle: &str,
    ouverture: Ouverture,
    textes: &Textes,
    simple: Simple,
    rappel: impl FnMut(Reponse) + Send + 'static,
) -> Option<FenetreSimple> {
    let mut o = ouverture.fixe();
    o.taille = [simple.largeur_fenetre(), HAUTEUR_A_L_OUVERTURE];
    ouvrir(autres, cle, o, simple, |partage| ContenuSimple {
        partage,
        textes: textes.clone(),
        etat: EtatSimple::default(),
        rappel: Box::new(rappel),
        hauteur_posee: 0.0,
    })
}

// ======================================================================================
// La fenêtre de lecture
// ======================================================================================

/// Ce que l'utilisateur fait de la fenêtre de lecture.
#[derive(Debug, Clone, PartialEq)]
pub enum ReponseLecture {
    /// Un clic sur ce mot (son rang) : reprendre la lecture là.
    Mot(usize),
    /// La fenêtre s'est fermée (croix, Échap, ou la poignée).
    Fermee,
}

/// La poignée d'une fenêtre de lecture, rendue par [`ouvrir_lecture`].
pub type FenetreLecture = Poignee<Lecture>;

/// Une barre au-dessus du texte, dessinée par le logiciel (pause, vitesse, voix…).
pub type BarreLecture = Box<dyn FnMut(&mut Ui, &Palette) + Send>;

struct ContenuLecture {
    partage: Partagee<Lecture>,
    etat: EtatLecture,
    barre: Option<BarreLecture>,
    rappel: Box<dyn FnMut(ReponseLecture) + Send>,
}

impl Contenu for ContenuLecture {
    fn dessiner(&mut self, ui: &mut Ui, cadre: &mut Cadre<'_>) {
        let p = cadre.palette;
        // La lecture n'a pas de confirmation : Échap la ferme.
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && apres_echap(false) == Echap::Fermer {
            cadre.fermer();
        }
        let mut clic = None;
        egui::Frame::new().fill(couleur(p.fond)).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            if let Some(b) = self.barre.as_mut() {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(
                        LECTURE_BARRE_MARGES[0],
                        LECTURE_BARRE_MARGES[1],
                    ))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_centered(|ui| b(ui, p));
                    });
                ui.separator();
            }
            let Some(donnees) = a_dessiner(&self.partage) else {
                cadre.fermer();
                return;
            };
            clic = dessiner_lecture(ui, p, &donnees, &mut self.etat);
        });
        if let Some(m) = clic {
            (self.rappel)(ReponseLecture::Mot(m));
        }
    }

    fn fermee(&mut self, _place: Option<Place>) {
        verrou(&self.partage).fermer = true;
        (self.rappel)(ReponseLecture::Fermee);
    }
}

/// Ouvre la fenêtre de lecture parmi les fenêtres de la boucle. `None` si une fenêtre de
/// cette clé est déjà ouverte (elle passe devant, inchangée), comme [`ouvrir_simple`].
pub fn ouvrir_lecture(
    autres: &AutresFenetres,
    cle: &str,
    ouverture: Ouverture,
    lecture: Lecture,
    barre: Option<BarreLecture>,
    rappel: impl FnMut(ReponseLecture) + Send + 'static,
) -> Option<FenetreLecture> {
    ouvrir(autres, cle, ouverture, lecture, |partage| ContenuLecture {
        partage,
        etat: EtatLecture::default(),
        barre,
        rappel: Box::new(rappel),
    })
}

#[cfg(test)]
mod tests;
