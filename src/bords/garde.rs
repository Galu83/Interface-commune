//! La garde des procédures que Windows appelle (`extern "system"`) : une panique ne les
//! traverse jamais, car sortie d'une telle fonction elle arrêterait tout le processus. Elle est
//! notée au journal de la sonde, et Windows reçoit une réponse sûre. Toutes les procédures de
//! `src/` passent par elle (`tests/etages.rs` le vérifie), la fenêtre cachée de l'icône
//! (`icone/zone.rs`) comprise, et le code du logiciel qu'elle appelle.

use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::bords::fenetres::supervision::cause_de_panique;

/// Fait `f` et rend son résultat ; s'il panique, une ligne au journal (`ou` et la cause), et
/// `sure` est rendue à la place. `ou` n'est écrit qu'en cas de panique : un `format_args!` ne
/// coûte rien au message ordinaire.
pub(crate) fn sans_panique<R>(ou: impl std::fmt::Display, sure: R, f: impl FnOnce() -> R) -> R {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|p| {
        crate::bords::sonde::noter(format!(
            "Interface, {ou} : {} ; réponse sûre rendue à Windows.",
            cause_de_panique(&*p)
        ));
        sure
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Sans panique, le résultat passe ; une panique s'arrête là, et la réponse sûre est rendue.
    #[test]
    fn une_panique_ne_traverse_pas_la_garde() {
        assert_eq!(sans_panique("essai", 0, || 7), 7);
        let r = sans_panique("essai", 0, || -> i32 { panic!("panique d'essai") });
        assert_eq!(r, 0);
    }
}
