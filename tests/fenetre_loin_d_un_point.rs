//! C-124 : une fenêtre ouverte « loin de » un point (`Ouverture::loin_de`) est vraiment posée, par
//! Windows, à la place calculée (`place::loin_de`, essayée dans le cœur) : jamais sur ce point ; et
//! loin de lui, au milieu de son écran, la place d'avant.
//!
//! Rien n'est vu : la fenêtre est créée, posée et dessinée, mais voilée et jamais montrée
//! (`tests/fuite`). Un seul essai dans ce fichier : winit n'accepte qu'une boucle de fenêtres par
//! programme.

#![cfg(windows)]

mod fuite;

use fuite::{Boucle, ouverture_vide};
use interface_commune::place::{MARGE_LOIN, Rect, centrer, loin_de};
use interface_commune::systeme;

/// Ouvre une fenêtre loin de `point`, sur l'écran de zone de travail `travail`, et attend qu'elle
/// soit à la place calculée ; rend son rectangle.
fn ouvrir_loin_de(boucle: &Boucle, cle: &str, point: [i32; 2], travail: Rect) -> Rect {
    let h = boucle.ouvrir_vide(cle, ouverture_vide().loin_de(Some(point)));
    // Amenée sur un écran d'une autre échelle, elle change de taille : sa place se recalcule.
    let a_sa_place =
        |r: &Rect| [r[0], r[1]] == loin_de([r[2] - r[0], r[3] - r[1]], travail, point) && !couvre(r, point);
    let vue = systeme::rect_fenetre(h);
    let quoi = format!("« {cle} » posée loin de {point:?} dans {travail:?} (d'abord en {vue:?})");
    boucle.attendre(&quoi, || {
        systeme::rect_fenetre(h).as_ref().is_some_and(a_sa_place)
    });
    let r = systeme::rect_fenetre(h).unwrap_or_default();
    boucle.fermer(cle);
    r
}

/// Le point est-il dans ce rectangle, ou à moins de [`MARGE_LOIN`] pixels de lui ?
fn couvre(r: &Rect, [x, y]: [i32; 2]) -> bool {
    let m = MARGE_LOIN;
    (r[0] - m..r[2] + m).contains(&x) && (r[1] - m..r[3] + m).contains(&y)
}

#[test]
fn une_fenetre_loin_d_un_point_ne_le_couvre_pas() {
    let boucle = Boucle::lancer();
    let ecran = systeme::ecran_autour(0, 0);
    assert!(ecran.is_some(), "aucun écran");
    let travail = ecran.unwrap_or_default().1;

    // 1. Le milieu de l'écran : centrée, elle le couvrirait ; elle est posée à côté.
    let milieu = [(travail[0] + travail[2]) / 2, (travail[1] + travail[3]) / 2];
    let pres = ouvrir_loin_de(&boucle, "pres", milieu, travail);

    // 2. Un coin de l'écran, loin du milieu : centrée sur cet écran, comme d'habitude.
    let coin = [travail[0], travail[1]];
    let loin = ouvrir_loin_de(&boucle, "loin", coin, travail);

    let journal = boucle.quitter();
    let centre = |r: Rect| centrer([r[2] - r[0], r[3] - r[1]], travail);
    assert_ne!(
        [pres[0], pres[1]],
        centre(pres),
        "centrée sur le point : {pres:?} ; {journal:#?}"
    );
    assert!(
        pres[0] >= travail[0] && pres[1] >= travail[1] && pres[2] <= travail[2] && pres[3] <= travail[3],
        "sortie de la zone de travail {travail:?} : {pres:?}"
    );
    assert_eq!(
        [loin[0], loin[1]],
        centre(loin),
        "pas à la place d'avant : {loin:?} dans {travail:?}"
    );
}
