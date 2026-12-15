//! Les actions refusées sur un bouton sensible (C-145) : quand un refus mérite une ligne au
//! journal, et ce qu'elle dit. Le refus lui-même est dans le dessin
//! (`interface_commune::dessin::sensible`).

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

    /// Plusieurs refus d'un coup : une seule ligne, avec le total.
    #[test]
    fn plusieurs_refus_une_ligne() {
        let ligne = ligne_du_journal(3, 10).expect("le total a doublé");
        assert!(ligne.ends_with("; 13 en tout"), "{ligne}");
        assert_eq!(ligne_du_journal(8, 7), None);
        assert!(ligne_du_journal(1, u64::MAX).is_some());
    }
}
