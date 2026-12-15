//! Les essais du décodage de l'icône, ceux de l'ancien `zone.rs` (bloc M) : les messages de
//! Windows, le GUID stable, les lignes du menu gris, la fin de session.

use super::*;

/// Chaque message de Windows qui compte, et lui seul.
#[test]
fn messages_de_l_icone() {
    assert_eq!(Message::de(0x0201), Some(Message::Appui(BoutonSouris::Gauche)));
    assert_eq!(Message::de(0x0205), Some(Message::Relache(BoutonSouris::Droit)));
    assert_eq!(
        Message::de(0x0203),
        Some(Message::DoubleClic(BoutonSouris::Gauche))
    );
    assert_eq!(Message::de(0x0400), Some(Message::Selection));
    assert_eq!(Message::de(0x0401), Some(Message::Clavier));
    assert_eq!(Message::de(0x007B), Some(Message::MenuContextuel));
    assert_eq!(Message::de(0x0405), Some(Message::Notification));
    // Survol, ouverture d'info-bulle : rien.
    assert_eq!(Message::de(0x0200), None);
    assert_eq!(Message::de(0x0406), None);
}

/// Les gestes du volet et du petit menu (`clics`) se tirent des messages.
#[test]
fn gestes_pour_les_clics_communs() {
    assert_eq!(Message::Selection.geste(), Some(clics::EvenementIcone::Selection));
    assert_eq!(
        Message::Relache(BoutonSouris::Gauche).geste(),
        Some(clics::EvenementIcone::Relache)
    );
    assert_eq!(
        Message::DoubleClic(BoutonSouris::Gauche).geste(),
        Some(clics::EvenementIcone::DoubleClic)
    );
    assert_eq!(Message::Clavier.geste(), Some(clics::EvenementIcone::Clavier));
    assert_eq!(
        Message::MenuContextuel.geste(),
        Some(clics::EvenementIcone::MenuContextuel)
    );
    assert_eq!(Message::Relache(BoutonSouris::Droit).geste(), None);
    // Le clic du milieu ne fait rien.
    assert_eq!(Message::Relache(BoutonSouris::Milieu).geste(), None);
    assert_eq!(Message::DoubleClic(BoutonSouris::Milieu).geste(), None);
    assert_eq!(Message::Notification.geste(), None);
}

/// Le GUID ne change ni d'un lancement à l'autre ni avec la casse du chemin ; il change
/// avec l'icône, le chemin et la graine ; c'est un GUID de version 4.
#[test]
fn guid_stable_et_unique() {
    let a = guid_stable("Essai", r"C:\Programmes\Essai\essai.exe", "souris");
    assert_eq!(
        a,
        guid_stable("Essai", r"c:\programmes\essai\ESSAI.exe", "souris")
    );
    assert_ne!(
        a,
        guid_stable("Essai", r"C:\Programmes\Essai\essai.exe", "clavier")
    );
    assert_ne!(a, guid_stable("Essai", r"D:\Essai\essai.exe", "souris"));
    assert_ne!(
        a,
        guid_stable("Autre", r"C:\Programmes\Essai\essai.exe", "souris")
    );
    assert_eq!((a >> 76) & 0xF, 4, "version 4");
    assert_eq!((a >> 62) & 0x3, 2, "variante");
    // Figé : un changement ferait oublier à Windows les icônes montrées.
    assert_eq!(a, 0xc70b_4318_db8d_4747_8c46_ffab_623b_aed8);
}

/// Les numéros donnés à Windows suivent l'ordre des lignes, sous-menus compris ; les
/// « & » sont doublés.
#[test]
fn menu_windows_numerote_les_choix() {
    let lignes = vec![
        LigneMenu::etat("Souris — 80 %"),
        LigneMenu::Trait,
        LigneMenu::Sous {
            texte: "Styles".into(),
            actif: true,
            lignes: vec![
                LigneMenu::Choix {
                    cle: "style:pixel".into(),
                    texte: "Pixel".into(),
                    coche: true,
                    actif: true,
                },
                LigneMenu::choix("style:lisse", "Lisse"),
            ],
        },
        LigneMenu::choix("quitter", "Quitter"),
    ];
    let mut c = Vec::new();
    cles(&lignes, &mut c);
    assert_eq!(c, ["", "style:pixel", "style:lisse", "quitter"]);
    assert_eq!(texte_menu("Ventes & achats"), "Ventes && achats");
}

/// L'ajout d'une icône : `NIM_ADD` seul s'il réussit ; sinon `NIM_MODIFY` (icône déjà là) ;
/// la version 4 est redemandée après l'un ou l'autre, jamais si les deux échouent.
#[test]
fn ajout_avec_repli_sur_la_modification() {
    use std::cell::Cell;
    let essai = |ajout: bool, modif: bool| {
        let (a, m, v) = (Cell::new(0), Cell::new(0), Cell::new(0));
        let ok = ajouter_avec_repli(
            || {
                a.set(a.get() + 1);
                ajout
            },
            || {
                m.set(m.get() + 1);
                modif
            },
            || v.set(v.get() + 1),
        );
        (ok, a.get(), m.get(), v.get())
    };
    // Ajout réussi : pas de modification.
    assert_eq!(essai(true, false), (true, 1, 0, 1));
    // L'icône existe déjà : la modification la remet, puis la version 4.
    assert_eq!(essai(false, true), (true, 1, 1, 1));
    // Windows refuse tout : faux, et pas de version à redemander.
    assert_eq!(essai(false, false), (false, 1, 1, 0));
}

/// `WM_ENDSESSION` n'est une fin de session que si `wparam` est vrai ; les options de
/// `lparam` sont décodées, tout autre message est ignoré.
#[test]
fn fin_de_session_decodee() {
    const WM_QUERYENDSESSION: u32 = 0x0011;
    assert_eq!(
        FinDeSession::de(WM_ENDSESSION, 1, 0),
        Some(FinDeSession::default())
    );
    // Fermeture annulée par un autre logiciel : rien à enregistrer.
    assert_eq!(FinDeSession::de(WM_ENDSESSION, 0, 0), None);
    assert_eq!(FinDeSession::de(WM_QUERYENDSESSION, 1, 0), None);
    assert_eq!(FinDeSession::de(WM_DISPLAYCHANGE, 1, 0), None);
    let deconnexion = FinDeSession::de(WM_ENDSESSION, 1, 0x8000_0000_u32 as isize).unwrap();
    assert_eq!(
        deconnexion,
        FinDeSession {
            deconnexion: true,
            ..Default::default()
        }
    );
    let tout = FinDeSession::de(WM_ENDSESSION, 1, 0xC000_0001_u32 as isize).unwrap();
    assert!(tout.deconnexion && tout.critique && tout.application);
    // Les bits hauts d'un `lparam` de 64 bits ne comptent pas.
    let large = (1isize << 40) | 0x4000_0000;
    let c = FinDeSession::de(WM_ENDSESSION, 1, large).unwrap();
    assert!(c.critique && !c.deconnexion && !c.application);
}

/// Les messages internes de la fenêtre cachée (une commande du logiciel, le menu de secours) ne
/// passent qu'avec le jeton de ce processus : posté par un autre programme, ils sont ignorés.
/// Ceux qui viennent d'ailleurs par nature (un second lancement, le rappel de l'icône, la
/// fermeture) passent sans jeton, et sont lus avec prudence plus loin.
#[test]
fn un_message_interne_sans_le_jeton_est_ignore() {
    let j = jeton();
    assert_eq!(j, jeton(), "le même pour tout le processus");
    assert_eq!(j & 1, 1, "jamais zéro");
    for msg in [WM_COMMANDE, WM_MENU_DE_SECOURS] {
        assert!(message_permis(msg, j));
        for faux in [0, 1, j ^ 1, j ^ (1 << 20), j.wrapping_add(2), usize::MAX]
            .into_iter()
            .filter(|f| *f != j)
        {
            assert!(!message_permis(msg, faux), "{msg:#x} {faux:#x}");
        }
    }
    for msg in [WM_COPYDATA, WM_OUVRIR_PARAMETRES, WM_ICONE, WM_CLOSE] {
        assert!(message_permis(msg, 0), "{msg:#x}");
    }
}

proptest::proptest! {
    /// Un autre programme qui devine au hasard : son message interne est ignoré.
    #[test]
    fn un_jeton_au_hasard_ne_passe_pas(wp in proptest::prelude::any::<usize>()) {
        proptest::prop_assume!(wp != jeton());
        proptest::prop_assert!(!message_permis(WM_COMMANDE, wp));
        proptest::prop_assert!(!message_permis(WM_MENU_DE_SECOURS, wp));
    }
}
