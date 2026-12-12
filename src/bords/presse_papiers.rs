//! Le copier-coller des champs (C-142) ; le pourquoi : [`crate::presse_papiers`].
//!
//! Un greffon d'egui reconnaît les raccourcis ; le presse-papiers n'est touché que par un fil à
//! part, une demande après l'autre ; la réponse n'est collée que si elle arrive à temps, dans la
//! même fenêtre et le même champ. Rien n'attend ce fil, pas même la fermeture du logiciel.
//!
//! Le texte n'est jamais écrit au journal. Un champ de mot de passe ne laisse rien copier : c'est
//! egui qui le refuse, et un essai le vérifie. La fenêtre « Signaler un problème » retient ses
//! copies avant qu'elles n'arrivent ici (C-137).
//!
//! - ce qui se décide (les raccourcis, les deux secondes, où coller) : le cœur
//!   (`ic_coeur::gestes::presse_papiers`) ;
//! - l'appel à Windows : [`systeme::presse_papiers`](crate::bords::systeme::presse_papiers).

#[cfg(test)]
mod essais;

use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;

use eframe::NativeOptions;
use egui::{Context, Event, FullOutput, Id, Key, OutputCommand, Ui, ViewportId};
use ic_coeur::gestes::presse_papiers::{
    self as coeur, Collage, GestePressePapiers, TEXTE_MAX, Tenues, TouchePressePapiers,
};

use super::systeme::presse_papiers as systeme;
use super::verrou::sans_poison;
use crate::bords::ignorer::ignorer;

/// Pour un logiciel qui ouvre sa fenêtre lui-même : egui laisse les raccourcis au greffon. Va
/// toujours avec [`brancher`] ; l'un sans l'autre, plus rien ne se copie.
pub fn laisser_les_raccourcis(options: &mut NativeOptions) {
    options.clipboard_shortcuts = false;
}

/// Branche le copier-coller sur ce contexte ; sans effet s'il l'est déjà. Va toujours avec
/// [`laisser_les_raccourcis`].
///
/// **Jamais dans un essai** : le greffon se sert du vrai presse-papiers.
pub fn brancher(ctx: &Context) {
    ctx.add_plugin(Greffon::new(Box::new(Windows)));
}

/// Le presse-papiers, ou son imitation. Appelé par le fil à part seulement.
trait Acces: Send + Sync {
    /// Le texte seul, ou rien (une image, un programme figé, rien du tout).
    fn lire(&self) -> Option<String>;
    fn ecrire(&self, texte: &str) -> bool;
    /// Une ligne au journal, jamais le texte (aussi appelé par le fil des fenêtres).
    fn noter(&self, ligne: &str) {
        crate::sonde::noter(ligne.into());
    }
}

struct Windows;

impl Acces for Windows {
    fn lire(&self) -> Option<String> {
        systeme::lire(TEXTE_MAX)
    }

    fn ecrire(&self, texte: &str) -> bool {
        systeme::copier_simplement(texte)
    }
}

/// Ce que demande cet appui, s'il est un de nos raccourcis.
fn geste(evenement: &Event) -> Option<GestePressePapiers> {
    let Event::Key {
        key,
        pressed: true,
        modifiers: m,
        ..
    } = evenement
    else {
        return None;
    };
    let touches = [
        (Key::X, TouchePressePapiers::X),
        (Key::C, TouchePressePapiers::C),
        (Key::V, TouchePressePapiers::V),
        (Key::Delete, TouchePressePapiers::Suppr),
        (Key::Insert, TouchePressePapiers::Inser),
        (Key::Cut, TouchePressePapiers::Couper),
        (Key::Copy, TouchePressePapiers::Copier),
        (Key::Paste, TouchePressePapiers::Coller),
    ];
    let (_, touche) = touches.into_iter().find(|(k, _)| k == key)?;
    let tenues = Tenues {
        ctrl: m.ctrl,
        maj: m.shift,
        alt: m.alt,
    };
    coeur::geste(touche, tenues)
}

/// Ce que fait le fil à part.
enum Ordre {
    Lire {
        depuis: Instant,
        reponse: mpsc::Sender<Option<String>>,
        /// De quoi redessiner la fenêtre qui attend.
        fenetre: (Context, ViewportId),
    },
    Ecrire {
        depuis: Instant,
        texte: String,
    },
}

fn fil(acces: &dyn Acces, ordres: &mpsc::Receiver<Ordre>) {
    for ordre in ordres {
        match ordre {
            Ordre::Lire {
                depuis,
                reponse,
                fenetre: (ctx, vue),
            } => {
                let texte = (!coeur::trop_tard(depuis, Instant::now()))
                    .then(|| acces.lire())
                    .flatten();
                ignorer(reponse.send(texte), "plus personne n'attend");
                ctx.request_repaint_of(vue);
            }
            Ordre::Ecrire { depuis, texte } => {
                if coeur::trop_tard(depuis, Instant::now()) || !acces.ecrire(&texte) {
                    acces.noter("copier : le presse-papiers de Windows est occupé, rien n'est copié");
                }
            }
        }
    }
}

/// Un collage demandé, pas encore arrivé.
struct Attente {
    collage: Collage<ViewportId, Id, Instant>,
    /// Sous verrou parce qu'egui veut un greffon partageable ; jamais attendu (`get_mut`).
    reponse: Mutex<mpsc::Receiver<Option<String>>>,
    /// Le journal sait déjà qu'elle a trop tardé.
    notee: bool,
}

impl Attente {
    /// Note, une seule fois, que ce collage est abandonné s'il a trop tardé.
    fn noter_le_retard(&mut self, acces: &dyn Acces, maintenant: Instant) {
        if !self.notee && coeur::trop_tard(self.collage.depuis, maintenant) {
            self.notee = true;
            acces.noter("coller : le presse-papiers de Windows a trop tardé, rien n'est collé");
        }
    }
}

struct Greffon {
    acces: Arc<dyn Acces>,
    /// Le fil à part, lancé au premier geste.
    fil: Option<mpsc::Sender<Ordre>>,
    attente: Option<Attente>,
}

impl Greffon {
    fn new(acces: Box<dyn Acces>) -> Greffon {
        Greffon {
            acces: acces.into(),
            fil: None,
            attente: None,
        }
    }

    /// Confie cet ordre au fil, qu'elle lance s'il le faut (le premier geste, ou une panique).
    fn confier(&mut self, ordre: Ordre) {
        let ordre = match &self.fil {
            Some(fil) => match fil.send(ordre) {
                Ok(()) => return,
                Err(mpsc::SendError(ordre)) => ordre,
            },
            None => ordre,
        };
        let (envoi, ordres) = mpsc::channel();
        let acces = self.acces.clone();
        // Lancement refusé (déjà noté) : pas de fil, l'ordre est perdu ; le geste suivant réessaie.
        let lance = crate::bords::lanceur::lancer("presse-papiers", move || fil(&*acces, &ordres)).is_some();
        self.fil = (lance && envoi.send(ordre).is_ok()).then_some(envoi);
    }

    /// Demande un collage dans ce champ ; rien si un autre n'est pas revenu.
    fn demander(&mut self, ctx: &Context, fenetre: ViewportId, champ: Id) {
        if let Some(attente) = &mut self.attente {
            attente.noter_le_retard(&*self.acces, Instant::now());
            return;
        }
        let (envoi, reponse) = mpsc::channel();
        let depuis = Instant::now();
        self.confier(Ordre::Lire {
            depuis,
            reponse: envoi,
            fenetre: (ctx.clone(), fenetre),
        });
        self.attente = Some(Attente {
            collage: Collage {
                fenetre,
                champ,
                depuis,
            },
            reponse: Mutex::new(reponse),
            notee: false,
        });
    }

    /// Le texte arrivé pour cette fenêtre et ce champ. Trop tard, ou le champ a changé : jeté.
    fn arrivee(&mut self, fenetre: ViewportId, champ: Option<Id>) -> Option<String> {
        let maintenant = Instant::now();
        let attente = self.attente.as_mut()?;
        let collage = attente.collage;
        if !collage.se_regarde(fenetre, maintenant) {
            return None;
        }
        let texte = match sans_poison(attente.reponse.get_mut()).try_recv() {
            Ok(texte) => texte,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => None,
        };
        attente.noter_le_retard(&*self.acces, maintenant);
        self.attente = None;
        texte
            .filter(|_| collage.se_colle(fenetre, champ, maintenant))
            .and_then(|texte| coeur::pour_un_champ(&texte))
    }
}

impl egui::Plugin for Greffon {
    fn debug_name(&self) -> &'static str {
        "copier-coller (interface commune)"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx();
        let fenetre = ctx.viewport_id();
        let champ = ctx.memory(|m| m.focused());
        let arrive = self.arrivee(fenetre, champ);
        let mut coller = false;
        ctx.input_mut(|i| {
            i.events.retain_mut(|evenement| match geste(evenement) {
                None => true,
                Some(GestePressePapiers::Couper) => {
                    *evenement = Event::Cut;
                    true
                }
                Some(GestePressePapiers::Copier) => {
                    *evenement = Event::Copy;
                    true
                }
                Some(GestePressePapiers::Coller) => {
                    coller = true;
                    false
                }
            });
            if let Some(texte) = arrive {
                // Demandé avant tout ce qui s'est tapé depuis.
                i.events.insert(0, Event::Paste(texte));
            }
        });
        if let Some(champ) = champ.filter(|_| coller) {
            self.demander(ctx, fenetre, champ);
        }
    }

    fn output_hook(&mut self, _ctx: &Context, sortie: &mut FullOutput) {
        let mut copie = None;
        sortie.platform_output.commands.retain(|commande| {
            let OutputCommand::CopyText(texte) = commande else {
                return true;
            };
            copie = Some(texte.clone());
            false
        });
        if let Some(texte) = copie.filter(|texte| !texte.is_empty()) {
            self.confier(Ordre::Ecrire {
                depuis: Instant::now(),
                texte,
            });
        }
    }
}
