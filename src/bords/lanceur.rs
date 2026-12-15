//! Le seul lanceur de fils de la bibliothèque (ORGANIGRAMME.md, §6) : chaque fil y prend son
//! nom, et un lancement refusé par le système y est noté au journal, de la même façon partout.
//! `tests/etages.rs` refuse tout autre lancement dans `src/`.

use std::thread::{Builder, JoinHandle};

/// Lance le fil `nom`, qui fait `travail`. `None` si le système refuse de le lancer (mémoire,
/// nombre de fils) : l'échec est **déjà noté** au journal de la sonde ; l'appelant ne garde que
/// sa réaction (un repli, une valeur rendue), sans le noter une seconde fois. Le fil rendu peut
/// être lâché : il continue seul, personne ne l'attend.
pub(crate) fn lancer<T: Send + 'static>(
    nom: &str,
    travail: impl FnOnce() -> T + Send + 'static,
) -> Option<JoinHandle<T>> {
    lancer_avec(Builder::new(), nom, travail, crate::bords::sonde::noter)
}

/// [`lancer`], avec le `Builder` et le journal donnés (les essais font échouer le lancement).
fn lancer_avec<T: Send + 'static>(
    fil: Builder,
    nom: &str,
    travail: impl FnOnce() -> T + Send + 'static,
    noter: impl FnOnce(String),
) -> Option<JoinHandle<T>> {
    match fil.name(nom.to_string()).spawn(travail) {
        Ok(lance) => Some(lance),
        Err(e) => {
            noter(format!(
                "Interface : le fil « {nom} » n'a pas pu être lancé ({e})."
            ));
            None
        }
    }
}

#[cfg(test)]
mod essais {
    use std::cell::RefCell;

    use super::*;

    /// Le fil lancé porte son nom et rend son résultat ; rien n'est noté.
    #[test]
    fn le_fil_lance_porte_son_nom() {
        let notes = RefCell::new(Vec::new());
        let fil = lancer_avec(
            Builder::new(),
            "essai du lanceur",
            || std::thread::current().name().map(str::to_string),
            |l| notes.borrow_mut().push(l),
        );
        let nom = fil.map(|f| f.join().unwrap());
        assert_eq!(nom, Some(Some("essai du lanceur".to_string())));
        assert!(notes.borrow().is_empty());
    }

    /// Un lancement refusé (une pile que le système ne peut pas réserver) : `None`, et une
    /// seule ligne au journal, avec le nom du fil.
    #[test]
    fn un_lancement_refuse_est_note() {
        let notes = RefCell::new(Vec::new());
        let fil = lancer_avec(
            Builder::new().stack_size(usize::MAX / 2),
            "essai refusé",
            || (),
            |l| notes.borrow_mut().push(l),
        );
        assert!(fil.is_none());
        let notes = notes.into_inner();
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(
            notes[0].starts_with("Interface : le fil « essai refusé » n'a pas pu être lancé ("),
            "{notes:?}"
        );
    }
}
