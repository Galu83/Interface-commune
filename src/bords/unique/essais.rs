//! Les essais de l'instance unique, sans fenêtre : la lecture prudente d'un `WM_COPYDATA`
//! fabriqué à la main ; le vrai verrou dans `Local\`, avec des noms inventés propres à ce
//! processus (le codage et les décisions, purs, s'essaient dans le cœur :
//! `ic_coeur::gestes::lancement`). Aucun essai n'ouvre de fenêtre ni
//! n'en cherche une qui existerait vraiment.

use proptest::prelude::*;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};

use super::*;
use crate::bords::ignorer::ignorer;
use ic_coeur::gestes::lancement::{ARGUMENTS_OCTETS_MAX, MARQUE_ARGUMENTS, coder_arguments};

/// Un nom de logiciel inventé, propre à cet essai et à ce processus.
fn nom_d_essai(quoi: &str) -> String {
    format!("Essai-bloc-n-{quoi}-{}", std::process::id())
}

/// Le verrou `<espace>\<nom>-une-seule` existe-t-il ? (La poignée ouverte est refermée.)
fn verrou_present(espace: &str, nom: &str) -> bool {
    let n = HSTRING::from(format!("{espace}\\{nom}-une-seule"));
    // SAFETY: nom vivant pendant l'appel ; la poignée rendue est fermée aussitôt.
    unsafe { OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, &n) }
        .map(|h| {
            // SAFETY: poignée ouverte juste au-dessus, fermée une fois.
            ignorer(unsafe { CloseHandle(h) }, "poignée déjà fermée");
        })
        .is_ok()
}

/// La classe de la fenêtre cachée, en chaîne de Windows : le nom du rendez-vous du cœur (C-18).
#[test]
fn classe_du_rendez_vous() {
    assert_eq!(classe("Fictif"), HSTRING::from("Fictif-principal"));
}

/// Un `WM_COPYDATA` sans la marque, vide ou mal fait n'est pas lu ; avec elle, il l'est.
#[test]
fn copie_de_donnees_lue_avec_prudence() {
    let octets = coder_arguments(&["--choisir=3".to_string()]).unwrap();
    let mut copie = COPYDATASTRUCT {
        dwData: MARQUE_ARGUMENTS,
        cbData: octets.len() as u32,
        lpData: octets.as_ptr().cast_mut().cast(),
    };
    assert_eq!(
        lire_arguments(&raw const copie as isize),
        Some(vec!["--choisir=3".to_string()])
    );
    copie.dwData = 7;
    assert_eq!(lire_arguments(&raw const copie as isize), None);
    copie.dwData = MARQUE_ARGUMENTS;
    copie.cbData = (ARGUMENTS_OCTETS_MAX + 1) as u32;
    assert_eq!(lire_arguments(&raw const copie as isize), None);
    copie.cbData = 1;
    copie.lpData = std::ptr::null_mut();
    assert_eq!(lire_arguments(&raw const copie as isize), None);
    assert_eq!(lire_arguments(0), None);
}

/// Un second lancement ne fait rien quand c'est ce qu'on lui a dit, et un seul logiciel à la
/// fois tient le verrou.
#[test]
fn second_lancement_sans_rien_dire() {
    let nom = nom_d_essai("rien");
    let premier = instance_unique_avec(&nom, &Reveil::Rien).unwrap();
    // Le verrou est pris : le second est prévenu qu'il n'a rien à faire (sans fenêtre à
    // chercher, donc sans rien dire à personne).
    assert!(matches!(instance_unique_avec(&nom, &Reveil::Rien), Err(true)));
    // Sans fenêtre cachée à l'autre bout, les arguments ne partent pas, ni la demande
    // d'ouverture.
    assert!(matches!(
        instance_unique_avec(&nom, &Reveil::Arguments(vec!["--x".into()])),
        Err(false)
    ));
    assert!(matches!(instance_unique(&nom), Err(false)));
    // Des arguments hors des bornes : perdus aussi, sans rien chercher.
    let trop = vec!["z".repeat(ARGUMENTS_OCTETS_MAX)];
    assert!(matches!(
        instance_unique_avec(&nom, &Reveil::Arguments(trop)),
        Err(false)
    ));
    drop(premier);
    assert!(instance_unique_avec(&nom, &Reveil::Rien).is_ok());
}

/// Le vrai verrou vit dans `Local\` (la session), jamais dans `Global\` ; un second lancement
/// ne le garde pas vivant après lui ; la fin de la première copie le libère (C-18).
#[test]
fn verrou_dans_la_session() {
    let nom = nom_d_essai("local");
    assert!(!verrou_present("Local", &nom), "verrou déjà là avant l'essai");
    let premiere = prendre_le_verrou(&nom).unwrap();
    assert!(verrou_present("Local", &nom));
    assert!(!verrou_present("Global", &nom));
    // Le second essai ne l'obtient pas, et referme aussitôt sa poignée.
    assert!(prendre_le_verrou(&nom).is_none());
    drop(premiere);
    // Plus aucune poignée : le verrou a disparu de la session.
    assert!(!verrou_present("Local", &nom));
    let encore = prendre_le_verrou(&nom).unwrap();
    assert!(verrou_present("Local", &nom));
    drop(encore);
}

/// Des octets faits surtout de zéros, de lettres et de morceaux d'UTF-8 : ce qui passe le plus
/// près de ce que le codage accepte.
fn octets_presque_bons() -> impl Strategy<Value = Vec<u8>> {
    let pieces = prop::sample::select(vec![0u8, b'a', b'-', 0xC3, 0xA9, 0xF0, 0x9F, 0xFF]);
    prop::collection::vec(pieces, 0..64)
}

proptest! {
    /// Un `WM_COPYDATA` quelconque (marque, taille, octets) : jamais de panique, jamais lu sans la
    /// marque, et lu exactement comme le décodage le dit.
    #[test]
    fn une_copie_quelconque_est_lue_avec_prudence(
        marque in prop_oneof![Just(MARQUE_ARGUMENTS), any::<usize>()],
        octets in prop_oneof![
            prop::collection::vec(any::<u8>(), 0..=ARGUMENTS_OCTETS_MAX + 64),
            octets_presque_bons(),
        ]
    ) {
        let copie = COPYDATASTRUCT {
            dwData: marque,
            cbData: octets.len() as u32,
            lpData: octets.as_ptr().cast_mut().cast(),
        };
        let attendu = (marque == MARQUE_ARGUMENTS).then(|| decoder_arguments(&octets)).flatten();
        prop_assert_eq!(lire_arguments(&raw const copie as isize), attendu);
    }
}
