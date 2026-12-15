//! Le bouton sensible (C-145) : aucun autre programme ne le clique à la place de l'utilisateur.
//!
//! Par le pont des lecteurs d'écran (AccessKit, puis UI Automation), tout programme de la session
//! peut demander « clique ce bouton » sans souris ni clavier : les gardes contre les clics
//! fabriqués n'en voient rien. egui change cette demande en clic **au moment où il crée le
//! bouton** ; [`sensible`] la retire donc juste avant, et la rend ensuite aux autres boutons.
//!
//! Aucune marque gardée d'une image à l'autre, rien à brancher : la garde tient dès la première
//! image, dans toute fenêtre. Seule la ligne du journal a besoin d'être branchée
//! ([`noter_les_refus`], par `Apparence::appliquer`).

use egui::accesskit::{Action, ActionRequest, NodeId};
use egui::{Context, Event, Id, Ui};
use ic_coeur::gestes::refus::ligne_du_journal;

/// Dessine `contenu` ; tout ce qui s'y clique est **sensible** : la souris et le clavier
/// marchent comme d'habitude, mais un clic demandé par un autre programme (lecteur d'écran, UI
/// Automation) ne fait rien, et le journal le note sans dire quel bouton.
///
/// Pour un bouton qu'un autre programme ne doit jamais pouvoir choisir : installer, effacer,
/// confirmer. Un bouton ordinaire reste ordinaire : marqué, un lecteur d'écran ne peut plus que
/// l'atteindre (le focus), et l'utilisateur appuie lui-même sur Entrée.
///
/// ```
/// # use interface_commune::{Palette, dessin::{self, Genre}};
/// # fn page(ui: &mut egui::Ui, p: &Palette) {
/// let r = dessin::sensible(ui, |ui| dessin::bouton(ui, p, None, "Effacer", Genre::Danger));
/// if r.clicked() { /* l'utilisateur lui-même */ }
/// # }
/// ```
pub fn sensible<R>(ui: &mut Ui, contenu: impl FnOnce(&mut Ui) -> R) -> R {
    let retenues = retenir(ui.ctx());
    if retenues.is_empty() {
        return contenu(ui);
    }
    let ctx = ui.ctx().clone();
    // Une demande pour un contrôle déjà dessiné ne vise pas ce contenu.
    let (mut a_rendre, restantes): (Vec<_>, Vec<_>) = retenues
        .into_iter()
        .partition(|d| est_dessine(&ctx, d.target_node));
    let rendu = contenu(ui);
    let (refusees, pour_la_suite): (Vec<_>, Vec<_>) = restantes
        .into_iter()
        .partition(|d| est_dessine(&ctx, d.target_node));
    a_rendre.extend(pour_la_suite);
    ctx.input_mut(|i| {
        i.events
            .extend(a_rendre.into_iter().map(Event::AccessKitActionRequest));
    });
    noter(&ctx, refusees.len() as u64);
    rendu
}

/// Retire de cette image les demandes d'un autre programme qui valent un clic, et les rend.
fn retenir(ctx: &Context) -> Vec<ActionRequest> {
    let mut retenues = Vec::new();
    ctx.input_mut(|i| {
        i.events.retain(|e| {
            if let Event::AccessKitActionRequest(d) = e
                && vaut_un_clic(d.action)
            {
                retenues.push(d.clone());
                return false;
            }
            true
        });
    });
    retenues
}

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
        // l'a de toute façon déjà donné au début de l'image.)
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
