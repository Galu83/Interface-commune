//! Le délai d'un bouton sensible (C-145) : depuis quand le focus y est, et d'où il vient.
//!
//! Un lecteur d'écran a besoin de poser le focus ; un programme qui le pose sur « Effacer » compte
//! sur l'Entrée que l'utilisateur destinait à autre chose. Ce greffon dit donc, par fenêtre, depuis
//! quand les touches peuvent compter ([`super::sensible`] les retient d'ici là ; la règle :
//! `ic_coeur::gestes::refus::touche_refusee`). Le délai part quand :
//! - un autre programme pose le focus ;
//! - le contrôle qui a le focus **devient** sensible sous lui ;
//! - la fenêtre revient au premier plan : egui n'a pas vu l'appui d'une touche déjà tenue ailleurs,
//!   et prendrait sa répétition pour un appui neuf.
//!
//! Il regarde **où egui a mis le focus**, jamais ce qu'un programme a demandé : une demande
//! écartée par egui n'efface pas le délai (si elle vise le contrôle qui a déjà le focus, elle le fait
//! repartir). Un focus venu de Tab ou d'un clic n'a aucun délai.

use std::collections::HashMap;

use egui::accesskit::{Action, NodeId};
use egui::{Context, Event, Key, Plugin, Ui, ViewportId};
use ic_coeur::gestes::refus::touche_refusee;

/// Un délai ouvert sur un contrôle.
#[derive(Debug, Clone, Copy)]
struct Attente {
    /// Le contrôle qui avait le focus.
    but: NodeId,
    /// L'instant du départ (l'horloge d'egui, en secondes).
    quand: f64,
    /// Le focus y est encore ; faux dès qu'il est ailleurs, et pour de bon.
    en_place: bool,
}

/// Ce qu'une fenêtre montrait à la fin d'une image.
#[derive(Debug, Clone, Copy)]
struct Vue {
    focus: Option<NodeId>,
    /// Le contrôle qui a le focus était dessiné dans [`super::sensible`].
    sensible: bool,
}

/// Ce que le greffon retient d'une fenêtre.
#[derive(Debug, Default)]
struct Fenetre {
    /// Le dernier délai ouvert.
    attente: Option<Attente>,
    /// Quand la fenêtre est revenue au premier plan.
    retour: Option<f64>,
    /// La fin de l'image d'avant ; `None` : aucune image vue.
    avant: Option<Vue>,
    /// Les contrôles sensibles dessinés dans l'image en cours.
    sensibles: Vec<NodeId>,
}

impl Fenetre {
    /// Depuis combien de secondes les touches peuvent compter. `de_loin` : pour une touche qui
    /// agit sans le focus, un délai compte même si le focus a quitté son contrôle.
    fn depuis(&self, maintenant: f64, de_loin: bool) -> f64 {
        let attente = self.attente.filter(|a| de_loin || a.en_place).map(|a| a.quand);
        let depart = attente.into_iter().chain(self.retour).reduce(f64::max);
        depart.map_or(f64::INFINITY, |d| maintenant - d)
    }

    /// Ce contrôle, qui a le focus, l'avait-il déjà à l'image d'avant sans être sensible ? S'il
    /// l'est à celle-ci, il le devient. Sans image d'avant, on ne sait pas : oui.
    fn peut_devenir_sensible(&self, focus: NodeId) -> bool {
        self.avant.is_none_or(|v| v.focus == Some(focus) && !v.sensible)
    }
}

/// Le greffon d'egui : chaque fenêtre, par son numéro.
#[derive(Default)]
pub(super) struct Delais(HashMap<ViewportId, Fenetre>);

impl Plugin for Delais {
    fn debug_name(&self) -> &'static str {
        "interface_commune : délai des boutons sensibles"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let fenetre = self.0.entry(ui.ctx().viewport_id()).or_default();
        fenetre.sensibles.clear();
        // egui a déjà suivi, ou écarté, les demandes de cette image.
        let focus = focus(ui.ctx());
        let (maintenant, pose, revenue) = ui.input(|i| {
            let mut evenements = i.events.iter();
            let pose = focus.filter(|f| evenements.clone().any(|e| vise(e, *f)));
            let revenue = evenements.any(|e| matches!(e, Event::WindowFocused(true)));
            (i.time, pose, revenue)
        });
        if let Some(but) = pose {
            fenetre.attente = Some(Attente {
                but,
                quand: maintenant,
                en_place: true,
            });
        }
        if revenue {
            fenetre.retour = Some(maintenant);
        }
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let fenetre = self.0.entry(ui.ctx().viewport_id()).or_default();
        let focus = focus(ui.ctx());
        if let Some(a) = &mut fenetre.attente {
            a.en_place &= focus == Some(a.but);
        }
        fenetre.avant = Some(Vue {
            focus,
            sensible: focus.is_some_and(|f| fenetre.sensibles.contains(&f)),
        });
    }
}

/// Le contrôle qui a le focus dans cette fenêtre.
pub(super) fn focus(ctx: &Context) -> Option<NodeId> {
    ctx.memory(|m| m.focused()).map(|id| id.accesskit_id())
}

/// Un autre programme demande-t-il ici le focus pour ce contrôle ?
fn vise(e: &Event, but: NodeId) -> bool {
    matches!(e, Event::AccessKitActionRequest(d) if d.action == Action::Focus && d.target_node == but)
}

/// Branche le greffon, une fois par contexte : à la création de toute fenêtre
/// (`Apparence::appliquer`), pour qu'il voie un focus posé avant le premier bouton sensible.
pub(crate) fn brancher(ctx: &Context) {
    ctx.add_plugin(Delais::default());
}

/// Ce que dit le greffon de la fenêtre en cours.
fn lire<R>(ctx: &Context, f: impl FnOnce(&mut Fenetre) -> R) -> Option<R> {
    let fenetre = ctx.viewport_id();
    ctx.with_plugin(|d: &mut Delais| f(d.0.entry(fenetre).or_default()))
}

/// Les touches à retenir pendant qu'un contenu sensible se dessine.
#[derive(Debug, Clone, Copy)]
pub(super) struct Touches {
    depuis: f64,
    /// Le contrôle qui a le focus, s'il peut devenir sensible à cette image.
    pub(super) devient: Option<NodeId>,
}

/// Ce qu'il faut retenir maintenant. `deja_dessine` : ce contrôle l'est-il dans cette image ? Alors
/// il ne sera pas dans le contenu qui vient.
pub(super) fn touches(ctx: &Context, deja_dessine: impl FnOnce(NodeId) -> bool) -> Touches {
    let (maintenant, focus) = (ctx.input(|i| i.time), focus(ctx));
    let (depuis, devient) = lire(ctx, |f| {
        let devient = focus.filter(|n| f.peut_devenir_sensible(*n));
        (f.depuis(maintenant, false), devient)
    })
    .unwrap_or((f64::INFINITY, None));
    Touches {
        depuis,
        devient: devient.filter(|n| !deja_dessine(*n)),
    }
}

impl Touches {
    /// Cet événement est-il un appui qui ne doit activer aucun bouton sensible ? Une touche tenue,
    /// jamais, d'où que vienne le focus.
    pub(super) fn retient(&self, e: &Event) -> bool {
        appui(e).is_some_and(|(_, repetee)| self.devient.is_some() || touche_refusee(self.depuis, repetee))
    }
}

/// Ces contrôles viennent d'être dessinés sensibles. Celui qui le devient sous le focus
/// (`devient`) ouvre un délai.
pub(super) fn noter_les_sensibles(ctx: &Context, nouveaux: &[NodeId], devient: Option<NodeId>) {
    let quand = ctx.input(|i| i.time);
    lire(ctx, |f| {
        f.sensibles.extend(nouveaux);
        if let Some(but) = devient.filter(|n| nouveaux.contains(n)) {
            f.attente = Some(Attente {
                but,
                quand,
                en_place: true,
            });
        }
    });
}

/// L'Entrée de cette image valide-t-elle un bouton sensible **de partout** dans la fenêtre (le
/// bouton d'accent) ? `montre_depuis` : depuis combien de secondes ce bouton est là. Non dans les
/// premiers instants, ni juste après un focus posé par un autre programme, où qu'il soit passé
/// depuis (un champ le perd au premier Entrée), ni pour une touche tenue.
pub(crate) fn entree_valide(ctx: &Context, montre_depuis: f64) -> bool {
    let maintenant = ctx.input(|i| i.time);
    let depuis = lire(ctx, |f| f.depuis(maintenant, true)).unwrap_or(f64::INFINITY);
    let depuis = depuis.min(montre_depuis);
    ctx.input(|i| {
        let mut appuis = i.events.iter().filter_map(appui);
        appuis.any(|(touche, repetee)| touche == Key::Enter && !touche_refusee(depuis, repetee))
    })
}

/// L'appui sur Entrée ou Espace que porte cet événement, et s'il est répété.
fn appui(e: &Event) -> Option<(Key, bool)> {
    let Event::Key {
        key: key @ (Key::Enter | Key::Space),
        pressed: true,
        repeat,
        ..
    } = e
    else {
        return None;
    };
    Some((*key, *repeat))
}
