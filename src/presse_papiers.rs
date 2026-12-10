//! Copier, couper et coller dans les champs de nos fenêtres, avec les autres logiciels (C-142).
//!
//! Sans cela, rien ne sort de nos champs ni n'y entre : egui, sans sa propre bibliothèque de
//! presse-papiers, n'échange qu'avec lui-même. Elle est écartée exprès : elle lit sur le fil des
//! fenêtres, sans limite de temps, et un programme lent y figerait toutes nos fenêtres.
//!
//! Ici, un greffon d'egui reconnaît les raccourcis ; le presse-papiers n'est touché que par un fil
//! à part, une demande après l'autre ; la réponse n'est collée que si elle arrive à temps, dans la
//! même fenêtre et le même champ. Rien n'attend ce fil, pas même la fermeture du logiciel.
//!
//! Le texte n'est jamais écrit au journal. Un champ de mot de passe ne laisse rien copier : c'est
//! egui qui le refuse, et un essai le vérifie.

use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use eframe::NativeOptions;
use egui::{Context, Event, FullOutput, Id, Key, OutputCommand, Ui, ViewportId};

#[cfg(test)]
#[path = "presse_papiers/essais.rs"]
mod essais;

/// Une demande plus vieille que cela ne se fait plus : ni un texte collé, ni une copie posée,
/// longtemps après le geste.
pub(crate) const LIMITE: Duration = Duration::from_secs(2);

/// Le texte collé s'arrête là (en unités de Windows : un caractère ordinaire en fait une). Un
/// champ d'egui deviendrait très lent bien avant.
pub(crate) const TEXTE_MAX: usize = 100_000;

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
pub(crate) trait Acces: Send + Sync {
    /// Le texte seul, ou rien (une image, un programme figé, rien du tout).
    fn lire(&self) -> Option<String>;
    fn ecrire(&self, texte: &str) -> bool;
}

struct Windows;

impl Acces for Windows {
    fn lire(&self) -> Option<String> {
        crate::systeme::presse_papiers::lire(TEXTE_MAX)
    }

    fn ecrire(&self, texte: &str) -> bool {
        crate::systeme::presse_papiers::copier_simplement(texte)
    }
}

/// Ce que demande un raccourci.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Geste {
    Couper,
    Copier,
    Coller,
}

/// Les raccourcis qu'egui reconnaît lui-même sous Windows, ni plus ni moins. `key` est déjà la
/// lettre, ou la touche à sa place sur un clavier qui n'a pas nos lettres.
fn geste(evenement: &Event) -> Option<Geste> {
    let Event::Key {
        key,
        pressed: true,
        modifiers: m,
        ..
    } = evenement
    else {
        return None;
    };
    let ctrl_seul = m.command_only();
    match key {
        Key::Cut => Some(Geste::Couper),
        Key::Copy => Some(Geste::Copier),
        Key::Paste => Some(Geste::Coller),
        Key::X if ctrl_seul => Some(Geste::Couper),
        Key::C if ctrl_seul => Some(Geste::Copier),
        Key::V if ctrl_seul => Some(Geste::Coller),
        Key::Delete if m.shift => Some(Geste::Couper),
        Key::Insert if m.ctrl => Some(Geste::Copier),
        Key::Insert if m.shift => Some(Geste::Coller),
        _ => None,
    }
}

/// Le texte tel qu'un champ l'attend.
fn pour_un_champ(texte: &str) -> String {
    texte.replace("\r\n", "\n").replace('\0', "")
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
                let texte = (depuis.elapsed() < LIMITE).then(|| acces.lire()).flatten();
                // Plus personne n'attend : sans importance.
                let _ = reponse.send(texte);
                ctx.request_repaint_of(vue);
            }
            Ordre::Ecrire { depuis, texte } => {
                if depuis.elapsed() >= LIMITE || !acces.ecrire(&texte) {
                    crate::sonde::noter(
                        "copier : le presse-papiers de Windows est occupé, rien n'est copié".into(),
                    );
                }
            }
        }
    }
}

/// Un collage demandé, pas encore arrivé.
struct Attente {
    vue: ViewportId,
    champ: Id,
    depuis: Instant,
    /// Sous verrou parce qu'egui veut un greffon partageable ; jamais attendu (`get_mut`).
    reponse: Mutex<mpsc::Receiver<Option<String>>>,
}

struct Greffon {
    /// Le presse-papiers, tant que le fil n'est pas lancé (au premier geste).
    acces: Arc<dyn Acces>,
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
        let lance = std::thread::Builder::new()
            .name("presse-papiers".into())
            .spawn(move || fil(&*acces, &ordres))
            .is_ok();
        self.fil = (lance && envoi.send(ordre).is_ok()).then_some(envoi);
    }

    /// Demande un collage dans ce champ ; rien si un autre n'est pas revenu.
    fn demander(&mut self, ctx: &Context, vue: ViewportId, champ: Id) {
        if self.attente.is_some() {
            return;
        }
        let (envoi, reponse) = mpsc::channel();
        let depuis = Instant::now();
        self.confier(Ordre::Lire {
            depuis,
            reponse: envoi,
            fenetre: (ctx.clone(), vue),
        });
        self.attente = Some(Attente {
            vue,
            champ,
            depuis,
            reponse: Mutex::new(reponse),
        });
    }

    /// Le texte arrivé pour cette fenêtre et ce champ. Trop tard, ou le champ a changé : jeté.
    fn arrivee(&mut self, vue: ViewportId, champ: Option<Id>) -> Option<String> {
        let attente = self.attente.as_mut()?;
        let trop_tard = attente.depuis.elapsed() >= LIMITE;
        if attente.vue != vue && !trop_tard {
            return None;
        }
        let reponse = attente.reponse.get_mut().unwrap_or_else(PoisonError::into_inner);
        let texte = match reponse.try_recv() {
            Ok(texte) => texte,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(mpsc::TryRecvError::Disconnected) => None,
        };
        let ici = attente.vue == vue && Some(attente.champ) == champ;
        self.attente = None;
        texte
            .filter(|_| ici && !trop_tard)
            .map(|texte| pour_un_champ(&texte))
            .filter(|texte| !texte.is_empty())
    }
}

impl egui::Plugin for Greffon {
    fn debug_name(&self) -> &'static str {
        "copier-coller (interface commune)"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx();
        let vue = ctx.viewport_id();
        let champ = ctx.memory(|m| m.focused());
        let arrive = self.arrivee(vue, champ);
        let mut coller = false;
        ctx.input_mut(|i| {
            i.events.retain_mut(|evenement| match geste(evenement) {
                None => true,
                Some(Geste::Couper) => {
                    *evenement = Event::Cut;
                    true
                }
                Some(Geste::Copier) => {
                    *evenement = Event::Copy;
                    true
                }
                Some(Geste::Coller) => {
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
            self.demander(ctx, vue, champ);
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
