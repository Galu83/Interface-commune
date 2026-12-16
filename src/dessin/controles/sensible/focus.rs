//! Le focus posé par un autre programme (C-145) : d'où vient celui d'un bouton sensible, et
//! depuis quand.
//!
//! Un lecteur d'écran a besoin de poser le focus ; un programme qui le pose sur « Effacer » compte
//! sur l'Entrée que l'utilisateur destinait à autre chose. Ce greffon retient donc, par fenêtre, le
//! focus venu du pont ; [`super::sensible`] lui demande quelles touches retenir (la règle :
//! `ic_coeur::gestes::refus::touche_refusee`).
//!
//! Il note la demande **au début de l'image**, même si aucun bouton sensible n'y est dessiné, et
//! voit quand le focus est ailleurs : un focus venu de Tab ou d'un clic n'a aucun délai.

use std::collections::HashMap;

use egui::accesskit::{Action, NodeId, TreeId};
use egui::{Context, Event, Key, Plugin, Ui, ViewportId};
use ic_coeur::gestes::refus::touche_refusee;

/// Le dernier focus posé par un autre programme dans une fenêtre.
#[derive(Debug, Clone, Copy)]
struct Pose {
    /// Le contrôle visé.
    but: NodeId,
    /// L'instant de la demande (l'horloge d'egui, en secondes).
    quand: f64,
    /// Le focus y est encore ; faux dès qu'il est ailleurs.
    en_place: bool,
}

/// Le greffon d'egui : le dernier focus venu du pont, dans chaque fenêtre.
#[derive(Default)]
pub(super) struct FocusDuPont(HashMap<ViewportId, Pose>);

impl Plugin for FocusDuPont {
    fn debug_name(&self) -> &'static str {
        "interface_commune : focus posé par un autre programme"
    }

    fn on_begin_pass(&mut self, ui: &mut Ui) {
        let pose = ui.input(|i| {
            let but = i.events.iter().rev().find_map(but_du_focus)?;
            Some(Pose {
                but,
                quand: i.time,
                en_place: true,
            })
        });
        if let Some(pose) = pose {
            self.0.insert(ui.ctx().viewport_id(), pose);
        }
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let fenetre = ui.ctx().viewport_id();
        let focus = ui.memory(|m| m.focused()).map(|id| id.accesskit_id());
        if let Some(pose) = self.0.get_mut(&fenetre) {
            pose.en_place &= focus == Some(pose.but);
        }
    }
}

/// Le contrôle sur lequel cet événement pose le focus, si c'est une demande du pont.
fn but_du_focus(e: &Event) -> Option<NodeId> {
    if let Event::AccessKitActionRequest(d) = e
        && d.action == Action::Focus
        && d.target_tree == TreeId::ROOT
    {
        Some(d.target_node)
    } else {
        None
    }
}

/// Branche le greffon, une fois par contexte. Au premier bouton sensible : un focus ne se pose
/// que sur un contrôle déjà dessiné, aucune demande ne peut donc venir avant.
pub(super) fn brancher(ctx: &Context) {
    ctx.add_plugin(FocusDuPont::default());
}

/// Le dernier focus posé par un autre programme dans cette fenêtre, et depuis combien de secondes.
fn derniere_pose(ctx: &Context) -> Option<(Pose, f64)> {
    let fenetre = ctx.viewport_id();
    let pose = ctx.with_plugin(|f: &mut FocusDuPont| f.0.get(&fenetre).copied())??;
    Some((pose, ctx.input(|i| i.time) - pose.quand))
}

/// Retire de cette image les appuis sur Entrée et Espace qui arrivent trop tôt après un focus posé
/// par un autre programme, et les rend avec le contrôle qu'ils activeraient.
pub(super) fn retenir_les_touches(ctx: &Context) -> Vec<(NodeId, Event)> {
    let Some((
        Pose {
            but, en_place: true, ..
        },
        depuis,
    )) = derniere_pose(ctx)
    else {
        return Vec::new();
    };
    let mut retenues = Vec::new();
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            let refusee = appui_trop_tot(e, depuis);
            if refusee {
                retenues.push((but, e.clone()));
            }
            !refusee
        });
    });
    retenues
}

/// L'Entrée de cette image valide-t-elle un bouton sensible **de partout** dans la fenêtre (le
/// bouton d'accent) ? Non juste après un focus posé par un autre programme, où qu'il soit passé
/// depuis (un champ le perd au premier Entrée), ni pour une touche tenue.
pub(crate) fn entree_valide(ctx: &Context) -> bool {
    let depuis = derniere_pose(ctx).map_or(f64::INFINITY, |(_, depuis)| depuis);
    ctx.input(|i| {
        let entree = |e: &&Event| {
            matches!(
                e,
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                }
            )
        };
        i.events.iter().filter(entree).any(|e| !appui_trop_tot(e, depuis))
    })
}

/// Cet événement est-il un appui qui activerait un bouton, trop tôt après le focus ?
fn appui_trop_tot(e: &Event, depuis: f64) -> bool {
    matches!(e, Event::Key { key: Key::Enter | Key::Space, pressed: true, repeat, .. }
        if touche_refusee(depuis, *repeat))
}
