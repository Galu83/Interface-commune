//! Le bouton sensible (C-145) : aucun autre programme ne le clique à la place de l'utilisateur.
//!
//! Par le pont des lecteurs d'écran (AccessKit, puis UI Automation), tout programme de la session
//! peut demander « clique ce bouton » sans souris ni clavier : les gardes contre les clics
//! fabriqués n'en voient rien. egui change cette demande en clic **au moment où il crée le
//! bouton** ; [`sensible`] la retire donc juste avant, et la rend ensuite aux autres boutons.
//!
//! Un autre programme peut aussi poser le **focus** (un lecteur d'écran en a besoin) et compter
//! sur l'Entrée de l'utilisateur : juste après, Entrée et Espace ne font rien ici. Une touche tenue
//! non plus, jamais ([`focus`]).
//!
//! Un contrôle sensible a aussi son propre **numéro** : « Installer maintenant » ne prend ni celui,
//! ni le focus, du bouton ordinaire dessiné à sa place l'image d'avant.
//!
//! Le refus des clics tient dès la première image, dans toute fenêtre, sans rien brancher.
//! `Apparence::appliquer` branche le délai dès la création de la fenêtre ([`brancher`]), et la
//! ligne du journal ([`noter_les_refus`]).

use std::collections::HashMap;

use egui::accesskit::{Action, NodeId};
use egui::{Context, Event, Id, LayerId, Ui};
use ic_coeur::gestes::refus::ligne_du_journal;

mod focus;

pub(crate) use focus::{brancher, entree_valide};

/// Dessine `contenu` ; tout ce qui s'y clique est **sensible** : la souris et le clavier
/// marchent comme d'habitude, mais un clic demandé par un autre programme (lecteur d'écran, UI
/// Automation) ne fait rien, et le journal le note sans dire quel bouton. Ces actions refusées ne
/// sont pas annoncées non plus. Quand un autre programme y pose le focus, que le contrôle qui a le
/// focus devient sensible, ou que la fenêtre revient au premier plan, Entrée et Espace n'y font
/// rien pendant une demi-seconde (`ic_coeur::gestes::refus::DELAI_DU_FOCUS`). Une touche **tenue**
/// n'y fait jamais rien.
///
/// Pour un bouton qu'un autre programme ne doit jamais pouvoir choisir : installer, effacer,
/// confirmer, donner un accès. Un bouton ordinaire reste ordinaire : marqué, un lecteur d'écran ne
/// peut plus que l'atteindre (le focus), et l'utilisateur appuie lui-même sur Entrée.
///
/// Deux contrôles sensibles dessinés tour à tour à la même place (« Oublier », puis « Confirmer »)
/// ont le même numéro, donc le même focus : donner à chacun le sien, par `ui.push_id`.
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
    brancher(&ctx);
    let touches = focus::touches(&ctx, |n| est_dessine(&ctx, n));
    let retenus = retenir(&ctx, |e| demande_un_clic(e) || touches.retient(e));
    let (avant, focus_avant) = (deja_dessines(&ctx), focus::focus(&ctx));
    let rendu = ui.push_id("sensible", contenu).inner;
    let nouveaux = dessines_depuis(&ctx, &avant);
    taire_les_actions(&ctx, &nouveaux);
    let numeros: Vec<NodeId> = nouveaux.iter().map(|id| id.accesskit_id()).collect();
    focus::noter_les_sensibles(&ctx, &numeros, touches.devient);
    // Le focus a pu arriver pendant le dessin (Tab et Entrée dans la même image).
    let a_le_focus = [focus_avant, focus::focus(&ctx)]
        .into_iter()
        .flatten()
        .any(|n| numeros.contains(&n));
    let refuses = rendre(&ctx, retenus, |e| {
        if let Event::AccessKitActionRequest(d) = e {
            numeros.contains(&d.target_node)
        } else {
            a_le_focus
        }
    });
    noter(&ctx, refuses);
    rendu
}

/// Les événements d'une image dont certains sont retenus : tous, dans l'ordre ; vrai : retenu.
type Retenus = Vec<(Event, bool)>;

/// Retire de cette image les événements que `retient` désigne ; rend de quoi les remettre à leur
/// place ([`rendre`]), vide s'il n'y en a aucun.
fn retenir(ctx: &Context, retient: impl Fn(&Event) -> bool) -> Retenus {
    ctx.input_mut(|i| {
        if !i.events.iter().any(&retient) {
            return Vec::new();
        }
        let tous: Retenus = i.events.drain(..).map(|e| (e.clone(), retient(&e))).collect();
        let restent = tous.iter().filter(|(_, retenu)| !retenu);
        i.events = restent.map(|(e, _)| e.clone()).collect();
        tous
    })
}

/// Remet les événements retenus **à leur place**, sauf ceux que `refuse` désigne ; ce que le dessin
/// a consommé entre-temps ne revient pas. Rend combien de demandes d'un autre programme sont
/// refusées : une touche de l'utilisateur, arrivée trop tôt, n'en est pas une.
fn rendre(ctx: &Context, retenus: Retenus, refuse: impl Fn(&Event) -> bool) -> u64 {
    if retenus.is_empty() {
        return 0;
    }
    let mut demandes = 0;
    ctx.input_mut(|i| {
        let mut restent = std::mem::take(&mut i.events).into_iter().peekable();
        for (e, retenu) in retenus {
            if !retenu {
                i.events.extend(restent.next_if_eq(&e));
            } else if refuse(&e) {
                demandes += u64::from(demande_un_clic(&e));
            } else {
                i.events.push(e);
            }
        }
        i.events.extend(restent);
    });
    demandes
}

/// Un autre programme demande-t-il ici une action qui vaut un clic ?
fn demande_un_clic(e: &Event) -> bool {
    matches!(e, Event::AccessKitActionRequest(d) if vaut_un_clic(d.action))
}

/// Combien de contrôles chaque couche a déjà dans cette image.
fn deja_dessines(ctx: &Context) -> HashMap<LayerId, usize> {
    ctx.viewport(|v| {
        let couches = v.this_pass.widgets.layers();
        couches.map(|(couche, c)| (*couche, c.len())).collect()
    })
}

/// Les contrôles dessinés depuis `avant`.
fn dessines_depuis(ctx: &Context, avant: &HashMap<LayerId, usize>) -> Vec<Id> {
    ctx.viewport(|v| {
        let couches = v.this_pass.widgets.layers();
        couches
            .flat_map(|(couche, c)| c.iter().skip(avant.get(couche).copied().unwrap_or(0)))
            .map(|c| c.id)
            .collect()
    })
}

/// Ces contrôles n'annoncent plus les actions qui y sont refusées.
fn taire_les_actions(ctx: &Context, controles: &[Id]) {
    // Personne ne demande l'arbre des lecteurs d'écran : rien à taire.
    if !ctx.has_accesskit_node(egui::accesskit_root_id()) {
        return;
    }
    for &id in controles {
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
