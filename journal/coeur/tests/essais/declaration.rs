//! La déclaration : ce qu'elle contient, quand elle existe, et l'essai croisé avec le lecteur
//! strict de KVMSoft.

use journal_commun_coeur::tenue::declaration::{
    DECLARATION_MAX, Decision, Presente, Situation, contenu, decider, journal_declare,
};
use proptest::prelude::*;

use super::lecteur_kvmsoft::lire_declaration;

const CHEMIN: &str = r"C:\Users\exemple\AppData\Local\Invente\a.log";
const ICI: &str = r#"{"version":1,"journal":"C:\\Users\\exemple\\AppData\\Local\\Invente\\a.log"}"#;

#[test]
fn le_contrat_tel_quel() {
    assert_eq!(contenu(CHEMIN).as_deref(), Some(ICI));
    // Seuls les signes de commande s'échappent, pas l'espace.
    assert_eq!(
        contenu("C:/Mon journal\u{1}").as_deref(),
        Some(r#"{"version":1,"journal":"C:/Mon journal\u0001"}"#)
    );
    for chemin in [
        CHEMIN,
        r"C:\été 😀\a.log",
        "C:\\a \"b\"\\c\td\u{1}\\a.log",
        r"C:/a/b.log",
    ] {
        let texte = contenu(chemin).unwrap();
        assert_eq!(
            lire_declaration(texte.as_bytes()).as_deref(),
            Some(chemin),
            "le lecteur de KVMSoft"
        );
        assert_eq!(journal_declare(&texte).as_deref(), Some(chemin));
    }
    // 4 Ko au plus, échappements compris.
    let autour = contenu("").unwrap().len();
    let long = |n: usize| contenu(&"a".repeat(n));
    assert!(long(DECLARATION_MAX - autour).is_some_and(|t| t.len() == DECLARATION_MAX));
    assert_eq!(long(DECLARATION_MAX - autour + 1), None);
    assert_eq!(contenu(&r"\".repeat(DECLARATION_MAX / 2)), None);
}

const POSER: Situation<'static> = Situation {
    voulue: true,
    principal: true,
    installe: true,
    detaille: false,
    a_nous: true,
    chemin: Some(CHEMIN),
    presente: Presente::Non,
};

/// Le même journal, déclaré par une version d'avant (les champs dans l'autre ordre, la casse).
const ICI_AUTREMENT: &str =
    r#"{ "journal" : "c:\\users\\EXEMPLE/AppData\\Local\\Invente\\a.log", "version": 1 }"#;
const AILLEURS: &str = r#"{"version":1,"journal":"D:\\Essai\\Invente\\a.log"}"#;

#[test]
fn la_declaration_se_pose_quand_le_journal_est_sur() {
    let pose = Decision::Poser(ICI.to_string());
    for (presente, attendu) in [
        (Presente::Non, pose.clone()),
        (Presente::Illisible, pose.clone()),
        (Presente::Oui(AILLEURS), pose.clone()),
        (Presente::Oui("n'importe quoi"), pose.clone()),
        (Presente::Oui(ICI_AUTREMENT), pose),
        (Presente::Oui(ICI), Decision::Laisser),
    ] {
        assert_eq!(decider(Situation { presente, ..POSER }), attendu, "{presente:?}");
    }
}

#[test]
fn la_declaration_se_retire_au_moindre_doute_mais_jamais_celle_d_un_autre() {
    let long = "a".repeat(DECLARATION_MAX);
    for refus in [
        Situation {
            voulue: false,
            ..POSER
        },
        Situation {
            installe: false,
            ..POSER
        },
        Situation {
            detaille: true,
            ..POSER
        },
        Situation {
            a_nous: false,
            ..POSER
        },
    ] {
        for (presente, attendu) in [
            (Presente::Non, Decision::Laisser),
            (Presente::Illisible, Decision::Retirer),
            (Presente::Oui("n'importe quoi"), Decision::Retirer),
            (Presente::Oui(ICI), Decision::Retirer),
            (Presente::Oui(ICI_AUTREMENT), Decision::Retirer),
            (Presente::Oui(AILLEURS), Decision::Laisser),
        ] {
            assert_eq!(
                decider(Situation { presente, ..refus }),
                attendu,
                "{refus:?} {presente:?}"
            );
        }
    }
    // Un chemin qui ne peut pas s'écrire.
    for chemin in [None, Some(long.as_str())] {
        assert_eq!(decider(Situation { chemin, ..POSER }), Decision::Laisser);
        assert_eq!(
            decider(Situation {
                chemin,
                presente: Presente::Oui(AILLEURS),
                ..POSER
            }),
            Decision::Laisser
        );
    }
}

#[test]
fn un_second_lancement_n_y_touche_pas() {
    for presente in [Presente::Non, Presente::Illisible, Presente::Oui(ICI)] {
        for detaille in [false, true] {
            let s = Situation {
                principal: false,
                presente,
                detaille,
                ..POSER
            };
            assert_eq!(decider(s), Decision::Laisser, "{s:?}");
        }
    }
}

proptest! {
    /// Tout chemin déclaré se relit à l'identique par le lecteur strict de KVMSoft.
    #[test]
    fn tout_chemin_se_relit(chemin in "(?s).{0,120}") {
        let texte = contenu(&chemin).unwrap();
        prop_assert_eq!(lire_declaration(texte.as_bytes()), Some(chemin.clone()));
        prop_assert_eq!(journal_declare(&texte), Some(chemin));
    }

    /// Aucune déclaration déjà là ne fait planter.
    #[test]
    fn aucune_declaration_ne_fait_planter(texte in "\\PC{0,80}", suite in "[\\\\u0-9a-fxn\"]{0,12}") {
        let _ = journal_declare(&texte);
        let _ = journal_declare(&format!("{{\"journal\":\"{suite}"));
    }
}
