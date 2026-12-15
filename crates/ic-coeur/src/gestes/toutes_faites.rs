//! Les fenêtres toutes faites (la fenêtre simple et la fenêtre de lecture), en calcul pur : ce
//! que fait Échap dans l'une et l'autre, et la ligne du journal d'un changement perdu. La
//! largeur et les boutons de la fenêtre simple : [`super::simple`] ; la marge de la barre de la
//! lecture : [`crate::theme::mesures::LECTURE_BARRE_MARGES`]. Les fenêtres elles-mêmes vivent
//! dans `interface_commune::toutes_faites`.

/// Ce que fait Échap dans une fenêtre toute faite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Echap {
    /// Une confirmation attend (le premier clic d'un bouton qui demande « Êtes-vous sûr ? ») :
    /// elle est abandonnée, la fenêtre reste ouverte.
    AbandonnerLaConfirmation,
    /// Rien n'attend : la fenêtre se ferme, comme par sa croix.
    Fermer,
}

/// Ce que fait Échap, selon qu'une confirmation attend dans la fenêtre : il l'abandonne d'abord ;
/// un second Échap ferme la fenêtre. La fenêtre de lecture n'a jamais de confirmation : Échap la
/// ferme toujours.
pub fn apres_echap(confirmation_en_attente: bool) -> Echap {
    if confirmation_en_attente {
        Echap::AbandonnerLaConfirmation
    } else {
        Echap::Fermer
    }
}

/// La ligne du journal quand un changement d'une fenêtre toute faite en remplace un autre, fait
/// pendant lui (dans la fonction du changement elle-même, ou depuis un autre fil) : le dernier
/// fini l'emporte, l'autre est perdu. La fenêtre est nommée par sa clé.
pub fn phrase_changement_remplace(cle: &str) -> String {
    format!("Fenêtre « {cle} » : un changement fait pendant un autre est perdu ; le dernier fini l'emporte.")
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Échap abandonne la confirmation qui attend, sans fermer ; sans confirmation, il ferme.
    #[test]
    fn echap_abandonne_la_confirmation_puis_ferme() {
        assert_eq!(apres_echap(true), Echap::AbandonnerLaConfirmation);
        assert_eq!(apres_echap(false), Echap::Fermer);
    }

    /// La ligne du journal nomme la fenêtre par sa clé et dit la perte.
    #[test]
    fn la_perte_d_un_changement_est_dite() {
        let l = phrase_changement_remplace("fenetre-essai");
        assert!(l.starts_with("Fenêtre « fenetre-essai »"), "{l}");
        assert!(l.contains("perdu"), "{l}");
    }
}
