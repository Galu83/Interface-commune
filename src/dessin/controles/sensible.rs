//! Le bouton sensible (C-145) : aucun autre programme ne le clique à la place de l'utilisateur.
//!
//! Par le pont des lecteurs d'écran (AccessKit, puis UI Automation), tout programme de la session
//! peut demander « clique ce bouton » sans souris ni clavier : les gardes contre les clics
//! fabriqués n'en voient rien. egui change cette demande en clic **au moment où il crée le
//! bouton** ; [`sensible`] la retire donc juste avant, et la rend ensuite aux autres boutons.
//!
//! Un autre programme peut aussi poser le **focus** (un lecteur d'écran en a besoin) et compter
//! sur l'Entrée de l'utilisateur : juste après, Entrée et Espace ne font rien ici ([`focus`]).
//!
//! Rien à brancher : la garde tient dès la première image, dans toute fenêtre. Seule la ligne du
//! journal a besoin d'être branchée ([`noter_les_refus`], par `Apparence::appliquer`).

use std::collections::HashMap;

use egui::accesskit::{Action, NodeId};
use egui::{Context, Event, Id, LayerId, Ui};
use ic_coeur::gestes::refus::ligne_du_journal;

mod focus;

pub(crate) use focus::entree_valide;

/// Dessine `contenu` ; tout ce qui s'y clique est **sensible** : la souris et le clavier
/// marchent comme d'habitude, mais un clic demandé par un autre programme (lecteur d'écran, UI
/// Automation) ne fait rien, et le journal le note sans dire quel bouton. Ces actions refusées ne
/// sont pas annoncées non plus. Quand un autre programme y pose le focus, Entrée et Espace n'y
/// font rien pendant une demi-seconde (`ic_coeur::gestes::refus::DELAI_DU_FOCUS`).
///
/// Pour un bouton qu'un autre programme ne doit jamais pouvoir choisir : installer, effacer,
/// confirmer, donner un accès. Un bouton ordinaire reste ordinaire : marqué, un lecteur d'écran ne
/// peut plus que l'atteindre (le focus), et l'utilisateur appuie lui-même sur Entrée.
///
/// ```
/// # use interface_commune::{Palette, dessin::{self, Genre}};
/// # fn page(ui: &mut egui::Ui, p: &Palette) {
/// let r = dessin::sensible(ui, |ui| dessin::bouton(ui, p, None, "Effacer", Genre::Danger));
/// if r.clicked() { /* l'utilisateur lui-même */ }
/// # }
/// ```
pub fn sensible<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    let ctx = ui.ctx().clone();
    focus::brancher(&ctx);
    let mut retenus = retenir_les_demandes(&ctx);
    retenus.extend(focus::retenir_les_touches(&ctx));
    // Ce qui vise un contrôle déjà dessiné ne vise pas ce contenu.
    let (mut a_rendre, restants): (Vec<_>, Vec<_>) =
        retenus.into_iter().partition(|(but, _)| est_dessine(&ctx, *but));
    let avant = deja_dessines(&ctx);
    let rendu = contenu(ui);
    taire_les_actions(&ctx, &avant);
    let (refuses, pour_la_suite): (Vec<_>, Vec<_>) =
        restants.into_iter().partition(|(but, _)| est_dessine(&ctx, *but));
    a_rendre.extend(pour_la_suite);
    if !a_rendre.is_empty() {
        ctx.input_mut(|i| i.events.extend(a_rendre.into_iter().map(|(_, e)| e)));
    }
    // Une touche de l'utilisateur, arrivée trop tôt, n'est pas la demande d'un programme.
    let demandes = refuses
        .iter()
        .filter(|(_, e)| matches!(e, Event::AccessKitActionRequest(_)));
    noter(&ctx, demandes.count() as u64);
    rendu
}

/// Retire de cette image les demandes d'un autre programme qui valent un clic, et les rend avec
/// le contrôle que chacune vise.
fn retenir_les_demandes(ctx: &Context) -> Vec<(NodeId, Event)> {
    let mut retenues = Vec::new();
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            if let Event::AccessKitActionRequest(d) = e
                && vaut_un_clic(d.action)
            {
                retenues.push((d.target_node, e.clone()));
                return false;
            }
            true
        });
    });
    retenues
}

/// Combien de contrôles chaque couche a déjà, si l'arbre des lecteurs d'écran se construit ;
/// vide, et rien à taire, quand personne ne le demande.
fn deja_dessines(ctx: &Context) -> Option<HashMap<LayerId, usize>> {
    ctx.has_accesskit_node(egui::accesskit_root_id()).then(|| {
        ctx.viewport(|v| {
            let couches = v.this_pass.widgets.layers();
            couches.map(|(couche, c)| (*couche, c.len())).collect()
        })
    })
}

/// Les contrôles dessinés depuis `avant` n'annoncent plus les actions qui y sont refusées.
fn taire_les_actions(ctx: &Context, avant: &Option<HashMap<LayerId, usize>>) {
    let Some(avant) = avant else {
        return;
    };
    let nouveaux: Vec<Id> = ctx.viewport(|v| {
        let couches = v.this_pass.widgets.layers();
        couches
            .flat_map(|(couche, c)| c.iter().skip(avant.get(couche).copied().unwrap_or(0)))
            .map(|c| c.id)
            .collect()
    });
    for id in nouveaux {
        // Sans cette question, egui créerait un nœud à un contrôle qui n'en a pas.
        if ctx.has_accesskit_node(id) {
            ctx.accesskit_node_builder(id, |n| {
                ACTIONS_REFUSEES.iter().for_each(|a| n.remove_action(*a));
            });
        }
    }
}

/// Les actions qui valent un clic : les mêmes que [`vaut_un_clic`] (un essai les compare).
const ACTIONS_REFUSEES: [Action; 9] = [
    Action::Click,
    Action::Collapse,
    Action::Expand,
    Action::CustomAction,
    Action::Decrement,
    Action::Increment,
    Action::ReplaceSelectedText,
    Action::SetValue,
    Action::ShowContextMenu,
];

/// Cette action agit-elle à la place de l'utilisateur ? Sans `_` : une action nouvelle d'AccessKit
/// ne compile pas tant qu'on n'a pas décidé d'elle.
fn vaut_un_clic(action: Action) -> bool {
    match action {
        Action::Click
        | Action::Collapse
        | Action::Expand
        | Action::CustomAction
        | Action::Decrement
        | Action::Increment
        | Action::ReplaceSelectedText
        | Action::SetValue
        | Action::ShowContextMenu => true,
        // Aller au bouton, le montrer, le lire : le lecteur d'écran en a besoin. (Le focus, egui
        // l'a de toute façon déjà donné au début de l'image : voir `focus`.)
        Action::Focus
        | Action::Blur
        | Action::HideTooltip
        | Action::ShowTooltip
        | Action::ScrollDown
        | Action::ScrollLeft
        | Action::ScrollRight
        | Action::ScrollUp
        | Action::ScrollIntoView
        | Action::ScrollToPoint
        | Action::SetScrollOffset
        | Action::SetTextSelection
        | Action::SetSequentialFocusNavigationStartingPoint => false,
    }
}

/// Un contrôle de ce numéro est-il déjà dessiné dans l'image en cours ?
fn est_dessine(ctx: &Context, numero: NodeId) -> bool {
    ctx.viewport(|v| {
        v.this_pass
            .widgets
            .layers()
            .any(|(_, controles)| controles.iter().any(|c| c.id.accesskit_id() == numero))
    })
}

/// Où vont les lignes des refus : la fonction de journal de la sonde.
#[derive(Clone, Copy)]
struct Journal(fn(String));

/// Ce que ce contexte retient des refus (leur nombre, leur journal).
fn id_des_refus() -> Id {
    Id::unique("interface_commune::refus des boutons sensibles")
}

/// Les refus de ce contexte s'écrivent par `journal` (posé par les bords, qui ont le journal).
pub(crate) fn noter_les_refus(ctx: &Context, journal: fn(String)) {
    ctx.data_mut(|d| d.insert_temp(id_des_refus(), Journal(journal)));
}

/// Compte ces refus, et les note quand le cœur le dit.
fn noter(ctx: &Context, nouveaux: u64) {
    let (deja, journal) = ctx.data_mut(|d| {
        let total = d.get_temp_mut_or_default::<u64>(id_des_refus());
        let deja = *total;
        *total = deja.saturating_add(nouveaux);
        (deja, d.get_temp::<Journal>(id_des_refus()))
    });
    if let (Some(Journal(journal)), Some(ligne)) = (journal, ligne_du_journal(deja, nouveaux)) {
        journal(ligne);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Ce qui n'est plus annoncé est exactement ce qui est refusé. Une action nouvelle d'AccessKit
    /// ne compile pas dans `vaut_un_clic` : l'ajouter ici aussi.
    #[test]
    fn on_n_annonce_plus_que_ce_qui_marche() {
        let toutes = [
            Action::Click,
            Action::Focus,
            Action::Blur,
            Action::Collapse,
            Action::Expand,
            Action::CustomAction,
            Action::Decrement,
            Action::Increment,
            Action::HideTooltip,
            Action::ShowTooltip,
            Action::ReplaceSelectedText,
            Action::ScrollDown,
            Action::ScrollLeft,
            Action::ScrollRight,
            Action::ScrollUp,
            Action::ScrollIntoView,
            Action::ScrollToPoint,
            Action::SetScrollOffset,
            Action::SetTextSelection,
            Action::SetSequentialFocusNavigationStartingPoint,
            Action::SetValue,
            Action::ShowContextMenu,
        ];
        for action in toutes {
            let tue = ACTIONS_REFUSEES.contains(&action);
            assert_eq!(tue, vaut_un_clic(action), "{action:?}");
        }
    }
}
