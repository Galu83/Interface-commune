//! C-131 : la fenêtre fermée, gardée cachée et reprise. Combien en garder, laquelle reprendre :
//! `ic_coeur::gestes::garage` ; en vraies fenêtres : `tests/fuite_autres_fenetres.rs`.

use std::sync::atomic::Ordering;

use super::super::garage::Gardee;
use super::*;

/// Une fenêtre gardée n'est reprise que par une ouverture de la même forme (C-131) : le
/// titre, la taille et la place peuvent changer ; le cadre, le focus, la barre des tâches,
/// « toujours devant », le redimensionnement, la taille minimale et l'icône, non.
#[test]
fn fenetre_gardee_reprise_seulement_de_la_meme_forme() {
    let base = Ouverture::new("Lecture", [300.0, 200.0]);
    let pareilles = [
        Ouverture::new("Autre titre", [640.0, 480.0]),
        base.clone().place(Some([10, 20, 300, 200])),
        base.clone().loin_de(Some([5, 5])),
        base.clone().pose_par_le_contenu(),
    ];
    for o in &pareilles {
        assert!(base.meme_forme(o), "{o:?}");
    }
    let icone = egui::IconData {
        rgba: vec![255; 16 * 16 * 4],
        width: 16,
        height: 16,
    };
    let autres = [
        base.clone().sans_cadre(),
        base.clone().sans_focus(),
        base.clone().hors_barre_des_taches(),
        base.clone().toujours_devant(),
        base.clone().fixe(),
        base.clone().taille_min([100.0, 100.0]),
        base.clone().icone(icone),
    ];
    for o in &autres {
        assert!(!base.meme_forme(o), "{o:?}");
    }
    // Sans fenêtre de Windows (faux moteur), rien n'est gardé : egui détruit.
    let ctx = contexte();
    let f = AutresFenetres::default();
    f.ouvrir("g", base.clone(), Vide);
    let _ = image(&ctx, &f);
    f.fermer("g");
    let (_, g) = image(&ctx, &f);
    assert!(g.is_empty(), "{g:?}");
    assert_eq!(f.gardees(), 0);
}

/// Au garage, une fenêtre de Windows inventée, façonnée par `ouverture`, sous la clé « x ».
pub(super) fn garer(f: &AutresFenetres, ouverture: Ouverture) {
    let gardee = Gardee {
        hwnd: 1,
        ouverture,
        titre: "Avant".into(),
    };
    assert!(verrou(&f.garage).garder("x", gardee).is_empty());
}

/// C-133 : la même clé rouverte pendant que la fenêtre d'avant se ferme : sa fenêtre de
/// Windows, gardée (C-131) après cette ouverture, est reprise quand même (les deux ont le
/// même nom pour egui) ; d'une autre forme, elle est détruite et la neuve attend.
#[test]
fn la_fenetre_gardee_pendant_l_ouverture_est_reprise() {
    let o = Ouverture::new("X", [100.0, 100.0]);
    for (forme, reprise) in [(o.clone(), true), (o.clone().fixe(), false)] {
        let f = AutresFenetres::default();
        f.ouvrir("x", o.clone(), Vide);
        let partagee = verrou(&f.registre).fenetres.get("x").cloned().unwrap();
        f.raccorder("x", &partagee);
        assert_eq!(partagee.avec(|g| g.hwnd), Some(None), "rien au garage");
        garer(&f, forme);
        f.raccorder("x", &partagee);
        assert_eq!(f.gardees(), 0);
        assert_eq!(partagee.avec(|g| g.hwnd), Some(reprise.then_some(1)));
        assert_eq!(partagee.avec(|g| g.reprise), Some(reprise));
        assert_eq!(
            partagee.marques.a_reprendre.load(Ordering::Acquire),
            reprise,
            "à montrer à egui avant sa première image"
        );
        assert_eq!(
            f.attente_destruction().is_some(),
            !reprise,
            "attend la destruction"
        );
    }
}

/// C-131 : une fenêtre gardée, montrée à egui à chaque image : il ne la détruit pas. L'ouverture
/// de sa clé la sort du garage, dessinée tout de suite, sous le titre demandé.
#[test]
fn une_fenetre_gardee_est_montree_a_chaque_image_puis_reprise() {
    let ctx = contexte();
    let f = AutresFenetres::default();
    let o = Ouverture::new("X", [100.0, 100.0]);
    garer(&f, o.clone());
    for _ in 0..3 {
        let (dessinees, gardees) = image(&ctx, &f);
        assert_eq!(dessinees, vec![id_de("x")], "montrée une fois, vide");
        assert_eq!(gardees, vec![id_de("x")], "pas détruite");
    }
    assert!(f.ouvrir("x", o, Vide), "neuve pour le logiciel");
    assert_eq!(f.gardees(), 0, "sortie du garage");
    let (dessinees, _) = image(&ctx, &f);
    assert_eq!(dessinees, vec![id_de("x")], "dessinée une fois, sans attendre");
    let f = verrou(&f.registre).fenetres.get("x").cloned().unwrap();
    assert_eq!(f.avec(|g| g.titre.clone()).as_deref(), Some("X"));
    let titres = crate::bords::fenetres::faux_moteur::ORDRES.with(|o| {
        let o = o.borrow();
        o.iter()
            .filter(|(i, c)| *i == id_de("x") && *c == ViewportCommand::Title("X".into()))
            .count()
    });
    assert_eq!(titres, 1, "elle portait « Avant »");
}
