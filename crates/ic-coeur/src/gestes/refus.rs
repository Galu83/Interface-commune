//! Ce qu'un bouton sensible refuse (C-145) : quand une demande refusée mérite une ligne au
//! journal, et ce qu'elle dit ; quelles touches ne comptent pas. Le refus lui-même est dans
//! le dessin (`interface_commune::dessin::sensible`).

/// Entrée et Espace ne font rien sur un bouton sensible pendant ce temps (secondes), après un
/// focus posé par un autre programme, un contrôle qui devient sensible sous le focus, ou le retour
/// de la fenêtre au premier plan.
///
/// **Un choix raisonné, pas une mesure** : assez long pour qu'une touche déjà partie vers autre
/// chose ne compte pas, assez court pour que l'utilisateur d'un lecteur d'écran, qui entend
/// d'abord le nom du bouton, ne le remarque pas.
pub const DELAI_DU_FOCUS: f64 = 0.5;

/// Un appui sur Entrée ou Espace est-il refusé, `depuis` secondes après ce départ ? `repetee` : la
/// touche était déjà enfoncée (Windows la répète) ; il faut la relâcher, puis appuyer de nouveau.
/// Un temps qui recule, ou qui n'est pas un nombre, refuse.
pub fn touche_refusee(depuis: f64, repetee: bool) -> bool {
    let assez = depuis >= DELAI_DU_FOCUS;
    repetee || !assez
}

/// La ligne du journal pour `nouveaux` refus de plus, après `deja` refus dans la même boucle de
/// fenêtres ; `None` : rien à écrire.
///
/// Le premier refus se note tout de suite, puis seulement quand le total double (2, 4, 8…) : un
/// programme qui insiste ne remplit pas le journal. La ligne ne dit ni le bouton, ni son texte,
/// ni le programme : le texte d'un bouton peut être une donnée privée.
pub fn ligne_du_journal(deja: u64, nouveaux: u64) -> Option<String> {
    let total = deja.saturating_add(nouveaux);
    (total.checked_ilog2() > deja.checked_ilog2()).then(|| {
        format!(
            "bouton sensible : action demandée par un autre programme (lecteur d'écran, \
             automatisation) refusée ; {total} en tout"
        )
    })
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Le premier refus se note, puis chaque doublement ; jamais rien sans refus.
    #[test]
    fn le_premier_refus_puis_chaque_doublement() {
        let notes: Vec<u64> = (0..1000)
            .filter(|&deja| ligne_du_journal(deja, 1).is_some())
            .map(|deja| deja + 1)
            .collect();
        assert_eq!(notes, [1, 2, 4, 8, 16, 32, 64, 128, 256, 512]);
        for deja in [0, 1, 7, u64::MAX] {
            assert_eq!(ligne_du_journal(deja, 0), None, "{deja}");
        }
    }

    /// Refusée avant le délai, acceptée dès qu'il est passé ; une répétition ne compte jamais.
    #[test]
    fn une_touche_attend_le_delai() {
        for depuis in [-1.0, 0.0, 0.1, 0.499, f64::NAN] {
            assert!(touche_refusee(depuis, false), "{depuis}");
        }
        for depuis in [0.5, 0.6, 3600.0] {
            assert!(!touche_refusee(depuis, false), "{depuis}");
            assert!(touche_refusee(depuis, true), "{depuis}, touche répétée");
        }
    }

    /// Plusieurs refus d'un coup : une seule ligne, avec le total.
    #[test]
    fn plusieurs_refus_une_ligne() {
        let ligne = ligne_du_journal(3, 10).expect("le total a doublé");
        assert!(ligne.ends_with("; 13 en tout"), "{ligne}");
        assert_eq!(ligne_du_journal(8, 7), None);
        assert!(ligne_du_journal(1, u64::MAX).is_some());
    }
}
