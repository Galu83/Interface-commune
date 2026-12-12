//! Ce que l'écrivain retient du journal après l'ouverture ou « Effacer » : à nous (déclarable),
//! à rouvrir (il ne tourne pas d'ici là), l'adoption à noter, le détaillé à effacer encore.

use journal_commun_coeur::tenue::{ApresOuverture, Contenu, EtatDuJournal, Ouverture, efface, ouvert};

/// Un lancement principal, à sa première ouverture depuis l'adoption, sans journal de côté ni mode
/// détaillé.
const PRINCIPAL: Ouverture = Ouverture {
    principal: true,
    journal: Contenu::ANous,
    premiere: false,
    ancien: None,
    detaille: false,
};

const AJOUT_SEUL: Ouverture = Ouverture {
    principal: false,
    ..PRINCIPAL
};

fn etat(a_nous: bool, a_rouvrir: bool) -> EtatDuJournal {
    EtatDuJournal { a_nous, a_rouvrir }
}

/// Le journal est à nous s'il l'était, s'il n'y en avait pas, ou si celui d'un autre vient d'être
/// mis de côté ; jamais s'il n'a pas pu être lu.
#[test]
fn a_qui_est_le_journal() {
    for (journal, principal, fait, a_nous) in [
        (Contenu::Rien, true, true, true),
        (Contenu::Rien, false, false, true),
        (Contenu::ANous, true, false, true),
        (Contenu::ANous, false, true, true),
        (Contenu::Inconnu, true, true, true),
        // La mise de côté a échoué : ses lignes ne sont pas nettoyées.
        (Contenu::Inconnu, true, false, false),
        // L'ajout seul ne met rien de côté.
        (Contenu::Inconnu, false, true, false),
        (Contenu::Illisible, true, true, false),
        (Contenu::Illisible, false, true, false),
    ] {
        let o = Ouverture {
            journal,
            principal,
            ..PRINCIPAL
        };
        assert_eq!(
            ouvert(o, fait).journal.a_nous,
            a_nous,
            "{journal:?} {principal} {fait}"
        );
    }
}

/// Un journal qui n'a pas pu être lu est rouvert par le principal, et ne tourne pas d'ici là.
#[test]
fn un_journal_illisible_est_a_rouvrir() {
    let illisible = Ouverture {
        journal: Contenu::Illisible,
        ..PRINCIPAL
    };
    let apres = ouvert(illisible, true).journal;
    assert_eq!(apres, etat(false, true));
    assert!(!apres.peut_tourner(true));
    // L'ajout seul n'y revient pas : il n'a rien à y décider.
    let ajout = Ouverture {
        journal: Contenu::Illisible,
        ..AJOUT_SEUL
    };
    assert_eq!(ouvert(ajout, true).journal, etat(false, false));
    for journal in [Contenu::Rien, Contenu::ANous, Contenu::Inconnu] {
        let o = Ouverture { journal, ..PRINCIPAL };
        assert!(!ouvert(o, false).journal.a_rouvrir, "{journal:?}");
    }
}

/// Seul le principal tourne, et jamais un journal à rouvrir.
#[test]
fn qui_peut_tourner() {
    assert!(etat(true, false).peut_tourner(true));
    assert!(etat(false, false).peut_tourner(true));
    assert!(!etat(true, false).peut_tourner(false));
    assert!(!etat(true, true).peut_tourner(true));
    assert!(!etat(false, true).peut_tourner(false));
}

/// L'effacement du détaillé se refait s'il a pu échouer, et seulement si le mode est éteint.
#[test]
fn le_detaille_reste_a_effacer() {
    let detaille = |o: Ouverture, fait| ouvert(o, fait).detaille_a_effacer;
    assert!(detaille(PRINCIPAL, false));
    assert!(!detaille(PRINCIPAL, true));
    let allume = Ouverture {
        detaille: true,
        ..PRINCIPAL
    };
    assert!(!detaille(allume, false));
    assert!(!detaille(AJOUT_SEUL, false));
}

/// L'adoption se note une fois les copies d'avant effacées par le principal, et jamais d'un journal
/// à rouvrir : ses copies restent.
#[test]
fn l_adoption_se_note_une_fois_faite() {
    let premiere = Ouverture {
        premiere: true,
        ..PRINCIPAL
    };
    assert_eq!(
        ouvert(premiere, true),
        ApresOuverture {
            journal: etat(true, false),
            detaille_a_effacer: false,
            adopter: true,
        }
    );
    assert!(!ouvert(premiere, false).adopter);
    assert!(!ouvert(PRINCIPAL, true).adopter);
    let ajout = Ouverture {
        premiere: true,
        ..AJOUT_SEUL
    };
    assert!(!ouvert(ajout, true).adopter);
    let illisible = Ouverture {
        journal: Contenu::Illisible,
        ..premiere
    };
    assert!(!ouvert(illisible, true).adopter);
}

/// « Effacer » réussi : un journal neuf, à nous, lu. Refusé : rien ne change.
#[test]
fn apres_l_effacement() {
    for avant in [
        etat(false, false),
        etat(false, true),
        etat(true, false),
        etat(true, true),
    ] {
        assert_eq!(efface(avant, true), etat(true, false), "{avant:?}");
        assert_eq!(efface(avant, false), avant, "{avant:?}");
    }
}
