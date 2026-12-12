//! Les essais du second lancement, sans fenêtre ni verrou : le codage, la lecture et les
//! décisions. Le vrai verrou et la lecture d'un vrai `WM_COPYDATA` s'essaient dans la
//! bibliothèque (`src/bords/unique/essais.rs`).

use proptest::prelude::*;

use super::*;

/// Les arguments d'un second lancement font l'aller-retour ; tout ce qui ne vient pas de
/// `coder_arguments` est refusé.
#[test]
fn arguments_du_second_lancement() {
    let args: Vec<String> = ["--choisir=2", "un deux", "é"].map(String::from).into();
    let octets = coder_arguments(&args).unwrap();
    assert_eq!(decoder_arguments(&octets), Some(args));
    assert_eq!(coder_arguments(&[]).as_deref(), Some(&[][..]));
    assert_eq!(decoder_arguments(&[]), Some(vec![]));
    // Trop, trop gros, un zéro dedans.
    let trop: Vec<String> = (0..=ARGUMENTS_MAX).map(|i| i.to_string()).collect();
    assert_eq!(coder_arguments(&trop), None);
    assert_eq!(coder_arguments(&["x".repeat(ARGUMENTS_OCTETS_MAX)]), None);
    assert_eq!(coder_arguments(&["a\0b".into()]), None);
    // Reçu : pas de zéro final, UTF-8 invalide, trop long, trop d'arguments.
    assert_eq!(decoder_arguments(b"abc"), None);
    assert_eq!(decoder_arguments(&[0xFF, 0]), None);
    assert_eq!(decoder_arguments(&vec![b'a'; ARGUMENTS_OCTETS_MAX + 1]), None);
    assert_eq!(decoder_arguments(&[0u8; ARGUMENTS_MAX + 1]), None);
}

/// Les bornes exactes passent : 16 arguments, 4 096 octets en tout (zéros compris) ; un
/// argument vide reste un argument.
#[test]
fn bornes_exactes() {
    assert_eq!((ARGUMENTS_MAX, ARGUMENTS_OCTETS_MAX), (16, 4096));
    let seize: Vec<String> = (0..ARGUMENTS_MAX).map(|i| format!("--a{i}")).collect();
    let octets = coder_arguments(&seize).unwrap();
    assert_eq!(decoder_arguments(&octets), Some(seize));
    // Seize arguments vides reçus : la borne, acceptée.
    assert_eq!(
        decoder_arguments(&[0u8; ARGUMENTS_MAX]).map(|a| a.len()),
        Some(ARGUMENTS_MAX)
    );
    // Un seul argument de 4 095 octets + son zéro : 4 096, la borne.
    let plein = vec!["y".repeat(ARGUMENTS_OCTETS_MAX - 1)];
    let octets = coder_arguments(&plein).unwrap();
    assert_eq!(octets.len(), ARGUMENTS_OCTETS_MAX);
    assert_eq!(decoder_arguments(&octets), Some(plein));
    let vides = vec![String::new(), "x".into(), String::new()];
    assert_eq!(coder_arguments(&vides).as_deref(), Some(&b"\0x\0\0"[..]));
    assert_eq!(decoder_arguments(b"\0x\0\0"), Some(vides));
}

/// Les noms du rendez-vous entre deux copies sont des promesses (C-18) : le verrou dans
/// `Local\`, la fenêtre cachée `<nom>-principal` ; la marque des arguments, « ICAR ».
#[test]
fn noms_du_rendez_vous() {
    assert_eq!(nom_du_verrou("Fictif"), "Local\\Fictif-une-seule");
    assert_eq!(nom_de_la_fenetre("Fictif"), "Fictif-principal");
    assert_eq!(MARQUE_ARGUMENTS.to_be_bytes()[4..], *b"ICAR");
    assert_eq!(ATTENTE_TRANSMISSION_MS, 3000);
}

/// Ce que dit un second lancement, selon son réveil.
#[test]
fn decisions_du_second_lancement() {
    assert_eq!(que_dire(&Reveil::Rien), Decision::SArreter);
    assert_eq!(que_dire(&Reveil::Parametres), Decision::Ouvrir);
    assert_eq!(que_dire(&Reveil::default()), Decision::Ouvrir);
    let args = vec!["--choisir=2".to_string()];
    assert_eq!(
        que_dire(&Reveil::Arguments(args.clone())),
        Decision::Transmettre(coder_arguments(&args).unwrap())
    );
    // Hors des bornes : rien ne part.
    let trop: Vec<String> = (0..=ARGUMENTS_MAX).map(|i| i.to_string()).collect();
    assert_eq!(
        que_dire(&Reveil::Arguments(trop)),
        Decision::Refuser(ErreurUnique::ArgumentsRefuses)
    );
}

/// La traduction pour l'API d'aujourd'hui, et la ligne du journal d'une demande perdue.
#[test]
fn traduction_pour_l_api() {
    assert_eq!(traduire(Issue::Seul(())), Ok(()));
    assert_eq!(traduire(Issue::<()>::Prevenue), Err(true));
    assert_eq!(traduire(Issue::<()>::RienADemander), Err(true));
    for e in [
        ErreurUnique::FenetreIntrouvable,
        ErreurUnique::MessageNonParti,
        ErreurUnique::PasDeReponse,
        ErreurUnique::ArgumentsNonPris,
        ErreurUnique::ArgumentsRefuses,
    ] {
        assert_eq!(traduire(Issue::<()>::Perdue(e)), Err(false));
        let ligne = ligne_du_journal(&Issue::<()>::Perdue(e)).unwrap();
        assert!(
            ligne.starts_with("Second lancement : demande perdue ("),
            "{ligne}"
        );
        assert!(ligne.contains(&e.to_string()), "{ligne}");
    }
    assert_eq!(ligne_du_journal(&Issue::Seul(())), None);
    assert_eq!(ligne_du_journal(&Issue::<()>::Prevenue), None);
    assert_eq!(ligne_du_journal(&Issue::<()>::RienADemander), None);
}

/// Chaque erreur se dit autrement, et en français.
#[test]
fn les_erreurs_se_disent() {
    let textes = [
        ErreurUnique::FenetreIntrouvable,
        ErreurUnique::MessageNonParti,
        ErreurUnique::PasDeReponse,
        ErreurUnique::ArgumentsNonPris,
        ErreurUnique::ArgumentsRefuses,
    ]
    .map(|e| e.to_string());
    assert_eq!(textes[0], "la fenêtre de la copie déjà lancée est introuvable");
    assert!(textes[4].contains("(16, 4 Ko)"), "{}", textes[4]);
    for (i, a) in textes.iter().enumerate() {
        assert!(!a.is_empty());
        assert!(textes[i + 1..].iter().all(|b| b != a), "{a}");
    }
}

/// La vérification avant lecture d'un `WM_COPYDATA` : la marque, une adresse, la borne.
#[test]
fn copie_a_lire_avec_prudence() {
    assert!(copie_a_lire(MARQUE_ARGUMENTS, ARGUMENTS_OCTETS_MAX, false));
    assert!(copie_a_lire(MARQUE_ARGUMENTS, 0, false));
    assert!(!copie_a_lire(MARQUE_ARGUMENTS, ARGUMENTS_OCTETS_MAX + 1, false));
    assert!(!copie_a_lire(MARQUE_ARGUMENTS, 0, true));
    assert!(!copie_a_lire(0, 0, false));
}

/// Des octets faits surtout de zéros, de lettres et de morceaux d'UTF-8 : ce qui passe le plus
/// près de ce que le codage accepte.
fn octets_presque_bons() -> impl Strategy<Value = Vec<u8>> {
    let pieces = prop::sample::select(vec![0u8, b'a', b'-', 0xC3, 0xA9, 0xF0, 0x9F, 0xFF]);
    prop::collection::vec(pieces, 0..64)
}

proptest! {
    /// Des octets reçus d'un autre programme, quels qu'ils soient : jamais de panique ; ce qui est
    /// accepté tient dans les bornes et se recode à l'identique (rien d'inventé, rien de perdu).
    #[test]
    fn des_octets_quelconques_ne_font_rien_de_mal(
        octets in prop_oneof![
            prop::collection::vec(any::<u8>(), 0..=ARGUMENTS_OCTETS_MAX + 64),
            octets_presque_bons(),
        ]
    ) {
        if let Some(args) = decoder_arguments(&octets) {
            prop_assert!(args.len() <= ARGUMENTS_MAX);
            prop_assert_eq!(coder_arguments(&args), Some(octets));
        }
    }

    /// Des arguments quelconques : dans les bornes, ils font l'aller-retour ; sinon (trop, trop
    /// gros, un zéro dedans), rien ne part.
    #[test]
    fn tout_argument_fait_l_aller_retour_ou_ne_part_pas(
        args in prop::collection::vec("(?s).{0,300}", 0..=ARGUMENTS_MAX + 2)
    ) {
        let octets_en_tout: usize = args.iter().map(|a| a.len() + 1).sum();
        let hors_bornes = args.len() > ARGUMENTS_MAX
            || octets_en_tout > ARGUMENTS_OCTETS_MAX
            || args.iter().any(|a| a.contains('\0'));
        match coder_arguments(&args) {
            Some(octets) => {
                prop_assert!(!hors_bornes);
                prop_assert_eq!(decoder_arguments(&octets), Some(args));
            }
            None => prop_assert!(hors_bornes),
        }
    }
}
