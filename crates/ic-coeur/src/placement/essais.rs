//! Les essais du placement (venus de `interface_commune::place`, bloc D).

use super::*;
use proptest::prelude::*;

/// Des limites écrites en tableau (gauche, haut, droite, bas).
const fn lim(r: [i32; 4]) -> Limites {
    Limites::du_rect(r)
}

/// Une place écrite en tableau (gauche, haut, largeur, hauteur).
const fn place(p: [i32; 4]) -> Emplacement {
    Emplacement::de_la_place(p)
}

/// Une place retenue sur un écran débranché revient en entier sur l'écran qui reste ;
/// une fenêtre réduite n'est pas retenue.
#[test]
fn place_des_parametres() {
    let travail = lim([0, 0, 1920, 1040]);
    assert_eq!(
        garder_visible(place([2600, 300, 940, 660]), travail, [760, 480]),
        place([980, 300, 940, 660])
    );
    assert_eq!(
        garder_visible(place([-500, -80, 940, 660]), travail, [760, 480]),
        place([0, 0, 940, 660])
    );
    // Plus grande que l'écran : rapetissée.
    assert_eq!(
        garder_visible(place([10, 10, 4000, 3000]), travail, [760, 480]),
        place([0, 0, 1920, 1040])
    );
    // Plus petite que le minimum : agrandie.
    assert_eq!(
        garder_visible(place([10, 10, 300, 200]), travail, [760, 480]),
        place([10, 10, 760, 480])
    );
    assert_eq!(place_valable(place([-32_000, -32_000, 160, 28])), None);
    assert_eq!(
        place_valable(place([100, 80, 940, 660])),
        Some(place([100, 80, 940, 660]))
    );
}

/// Le petit menu : au-dessus du clic quand la barre est en bas, vers la droite, et
/// retourné vers la gauche contre le bord de l'écran.
#[test]
fn petit_menu_au_point() {
    let travail = lim([0, 0, 2560, 1380]);
    let icone = lim([2200, 1392, 2232, 1428]);
    let r = placer_au_point([2210, 1410], icone, [240, 200], ECRAN, travail, 8);
    assert_eq!(r, place([2210, 1380 - 8 - 200, 240, 200]));
    let r = placer_au_point([2500, 1410], icone, [240, 200], ECRAN, travail, 8);
    assert_eq!(r.gauche + r.largeur, 2500);
    // Barre en haut : sous le clic.
    let haut = lim([0, 60, 2560, 1440]);
    let r = placer_au_point([2210, 30], lim([2200, 10, 2232, 50]), [240, 200], ECRAN, haut, 8);
    assert_eq!(r.haut, 68);
}

/// Un écran de 2560 × 1440 avec une barre de 60 px.
const ECRAN: Limites = lim([0, 0, 2560, 1440]);

fn dedans(r: Emplacement, t: Limites) -> bool {
    r.gauche >= t.gauche
        && r.haut >= t.haut
        && r.gauche + r.largeur <= t.droite
        && r.haut + r.hauteur <= t.bas
}

#[test]
fn barre_en_bas() {
    let travail = lim([0, 0, 2560, 1380]);
    let r = placer(lim([2200, 1392, 2232, 1428]), [360, 420], ECRAN, travail, 10);
    assert_eq!(r, place([2216 - 180, 1380 - 10 - 420, 360, 420]));
    // Icône tout à droite : la fenêtre reste entière.
    let r = placer(lim([2530, 1392, 2556, 1428]), [360, 420], ECRAN, travail, 10);
    assert_eq!(r.gauche + r.largeur, 2560 - 10);
}

#[test]
fn les_autres_cotes() {
    let haut = lim([0, 60, 2560, 1440]);
    let icone = lim([2200, 10, 2232, 50]);
    assert_eq!(cote_de_la_barre(icone, ECRAN, haut), Cote::Haut);
    assert_eq!(placer(icone, [360, 420], ECRAN, haut, 10).haut, 70);
    let gauche = lim([70, 0, 2560, 1440]);
    let r = placer(lim([20, 1300, 50, 1330]), [360, 420], ECRAN, gauche, 10);
    assert_eq!((r.gauche, r.haut + r.hauteur), (80, 1330));
    let droite = lim([0, 0, 2490, 1440]);
    let r = placer(lim([2510, 1300, 2540, 1330]), [360, 420], ECRAN, droite, 10);
    assert_eq!(r.gauche + r.largeur, 2480);
}

/// Barre masquée : le côté vient de la place de l'icône.
#[test]
fn barre_masquee() {
    assert_eq!(
        cote_de_la_barre(lim([1200, 1420, 1230, 1440]), ECRAN, ECRAN),
        Cote::Bas
    );
    assert_eq!(
        cote_de_la_barre(lim([0, 700, 20, 730]), ECRAN, ECRAN),
        Cote::Gauche
    );
}

/// Un écran à gauche de l'écran principal (coordonnées négatives), en 4K.
#[test]
fn ecran_a_gauche_en_4k() {
    let ecran = lim([-3840, -200, 0, 1960]);
    let travail = lim([-3840, -200, 0, 1880]);
    let r = placer(lim([-400, 1890, -360, 1950]), [720, 840], ecran, travail, 20);
    assert!(dedans(r, travail));
    assert_eq!(r.haut + r.hauteur, 1860);
}

#[test]
fn trop_grand_rapetisse() {
    let travail = lim([0, 0, 1024, 728]);
    let r = placer(
        lim([900, 735, 930, 765]),
        [360, 5000],
        lim([0, 0, 1024, 768]),
        travail,
        10,
    );
    assert_eq!(r.hauteur, 708);
    assert!(dedans(r, travail));
}

proptest! {
    #[test]
    fn toujours_dans_la_zone(icone in any::<[i32; 4]>(), taille in any::<[i32; 2]>(),
                             g in -50_000..50_000i32, h in -50_000..50_000i32,
                             l in 300..8_000i32, ht in 300..8_000i32, barre in 0..80i32, marge in any::<i32>()) {
        let ecran = lim([g, h, g + l, h + ht]);
        let travail = lim([g, h, g + l, h + ht - barre]);
        let r = placer(lim(icone), taille, ecran, travail, marge);
        prop_assert!(r.largeur >= 1 && r.hauteur >= 1);
        prop_assert!(dedans(r, travail));
    }

    #[test]
    fn petit_menu_toujours_dans_la_zone(point in any::<[i32; 2]>(), icone in any::<[i32; 4]>(),
                                        taille in any::<[i32; 2]>(),
                                        g in -50_000..50_000i32, h in -50_000..50_000i32,
                                        l in 300..8_000i32, ht in 300..8_000i32, barre in 0..80i32, marge in any::<i32>()) {
        let ecran = lim([g, h, g + l, h + ht]);
        let travail = lim([g, h, g + l, h + ht - barre]);
        let r = placer_au_point(point, lim(icone), taille, ecran, travail, marge);
        prop_assert!(r.largeur >= 1 && r.hauteur >= 1);
        prop_assert!(dedans(r, travail));
    }

    #[test]
    fn valeurs_absurdes(icone in any::<[i32; 4]>(), taille in any::<[i32; 2]>(),
                        e in any::<[i32; 4]>(), t in any::<[i32; 4]>(), marge in any::<i32>()) {
        let _ = placer(lim(icone), taille, lim(e), lim(t), marge);
    }
}

proptest! {
    #[test]
    fn place_retenue_toujours_visible(p in any::<[i32; 4]>(), minimum in any::<[i32; 2]>(),
                                      g in -50_000..50_000i32, h in -50_000..50_000i32,
                                      l in 300..8_000i32, ht in 300..8_000i32) {
        let travail = lim([g, h, g + l, h + ht]);
        let r = garder_visible(place(p), travail, minimum);
        prop_assert!(r.largeur >= 1 && r.hauteur >= 1);
        prop_assert!(dedans(r, travail));
    }
}

/// Un portable (écran principal, 1920 × 1200 à 150 %) sous un écran plus large
/// (2560 × 1440 à 100 %), décalé vers la gauche : l'écran du haut a un y négatif.
const BAS: Limites = lim([0, 0, 1920, 1200]);
const HAUT: Limites = lim([-320, -1440, 2240, 0]);
const ECRANS: [Limites; 2] = [BAS, HAUT];
/// La zone de travail de l'écran du haut (barre des tâches de 48 px en bas).
const TRAVAIL_HAUT: Limites = lim([-320, -1440, 2240, -48]);

#[test]
fn ecran_d_un_rectangle() {
    assert_eq!(ecran_de(lim([100, -700, 1100, 0]), ECRANS), Some(1));
    assert_eq!(ecran_de(lim([100, -300, 1100, 500]), ECRANS), Some(0));
    assert_eq!(ecran_de(lim([5000, 5000, 5100, 5100]), ECRANS), None);
    assert_eq!(ecran_de(BAS, []), None);
}

/// Le défaut : les Paramètres glissés du portable (150 %) vers l'écran du haut (100 %),
/// tenus par leur barre de titre. Fenêtre de 1425 × 1005 px, curseur à (700, 15) dans la
/// fenêtre. Windows change l'échelle quand la fenêtre passe surtout sur l'écran du haut :
/// le curseur est en (1000, −488), la fenêtre encore surtout en bas
/// ([300, −495, 1725, 510] : `MonitorFromWindow` répond « en bas »). Windows suggère
/// 950 × 670 px (2/3), le curseur toujours à la même place relative. winit 0.30 prend ce
/// coin avec sa propre taille (952 × 668), voit que ce n'est pas l'écran que donne
/// `MonitorFromWindow` et descend la fenêtre pixel par pixel jusqu'à ce qu'elle soit surtout
/// en bas : 165 px sous le curseur, sur le portable mais à l'échelle de l'écran du haut ;
/// Windows rechange l'échelle, et la fenêtre saute.
#[test]
fn glisser_vers_l_ecran_du_haut() {
    let suggere = lim([533, -498, 1483, 172]);
    assert_eq!(ecran_de(suggere, ECRANS), Some(1), "Windows annonce le haut");
    let propose = place([533, -333, 952, 668]);
    assert_eq!(
        ecran_de(propose.limites(), ECRANS),
        Some(0),
        "la bibliothèque de fenêtres 0.30 ramenait la fenêtre sur le portable"
    );
    let r = place_au_changement_d_echelle(propose, false, false, suggere);
    assert_eq!(r, place([533, -498, 950, 670]));
    assert_eq!(ecran_de(r.limites(), ECRANS), Some(1), "elle reste en haut");
    // Le curseur reste dans la barre de titre, à la même place relative.
    let curseur = [1000, -488];
    assert!(r.haut <= curseur[1] && curseur[1] < r.haut + 20);
}

/// Et le retour : de l'écran du haut (100 %, 950 × 670) vers le portable (150 %). Le
/// curseur, à (466, 10) dans la fenêtre, est en (1000, −324) quand la fenêtre passe
/// surtout sur le portable (elle était encore surtout en haut, en [534, −342, 1484, 328]).
/// Windows suggère 1425 × 1005, surtout sur le portable ; winit 0.30 la remontait pixel
/// par pixel jusqu'à ce qu'elle soit surtout en haut, à l'échelle du portable.
#[test]
fn glisser_vers_le_portable() {
    let suggere = lim([301, -339, 1726, 666]);
    assert_eq!(ecran_de(suggere, ECRANS), Some(0));
    let propose = place([301, -502, 1428, 1002]);
    assert_eq!(ecran_de(propose.limites(), ECRANS), Some(1));
    let r = place_au_changement_d_echelle(propose, false, false, suggere);
    assert_eq!(ecran_de(r.limites(), ECRANS), Some(0));
    assert_eq!(r, place([301, -339, 1425, 1005]));
}

/// Les drapeaux du déplacement sont respectés, et un rectangle vide ne change rien.
#[test]
fn changement_d_echelle_drapeaux() {
    let suggere = lim([533, -498, 1483, 172]);
    let demande = place([10, 20, 300, 400]);
    assert_eq!(
        place_au_changement_d_echelle(demande, true, false, suggere),
        place([10, 20, 950, 670])
    );
    assert_eq!(
        place_au_changement_d_echelle(demande, false, true, suggere),
        place([533, -498, 300, 400])
    );
    assert_eq!(
        place_au_changement_d_echelle(demande, true, true, suggere),
        demande
    );
    for vide in [[5, 5, 5, 90], [5, 5, 90, 5], [90, 5, 5, 90]] {
        assert_eq!(
            place_au_changement_d_echelle(demande, false, false, lim(vide)),
            demande,
            "{vide:?}"
        );
    }
}

/// La place retenue sur l'écran du haut (y négatif) est gardée telle quelle à la
/// réouverture : valable, sur cet écran, et déjà en entier dans sa zone de travail.
#[test]
fn place_retenue_sur_l_ecran_du_haut() {
    let fermee = place([533, -1200, 950, 670]);
    let p = place_valable(fermee).expect("place valable");
    assert_eq!(p, fermee);
    let centre = p.limites().centre();
    assert!(centre[1] < 0, "le centre est sur l'écran du haut");
    assert_eq!(ecran_de(p.limites(), ECRANS), Some(1));
    assert_eq!(garder_visible(p, TRAVAIL_HAUT, [760, 480]), fermee);
    // Collée en haut de l'écran du haut : rien ne bouge non plus.
    let collee = place([-320, -1440, 950, 670]);
    assert_eq!(garder_visible(collee, TRAVAIL_HAUT, [760, 480]), collee);
}

proptest! {
    /// Le rectangle suggéré est toujours suivi, sauf ce que les drapeaux interdisent.
    #[test]
    fn changement_d_echelle_suit_windows(demande in any::<[i32; 4]>(),
                                         g in -40_000..40_000i32, h in -40_000..40_000i32,
                                         l in 1..10_000i32, ht in 1..10_000i32,
                                         sans_place in any::<bool>(), sans_taille in any::<bool>()) {
        let suggere = lim([g, h, g + l, h + ht]);
        let r = place_au_changement_d_echelle(place(demande), sans_place, sans_taille, suggere);
        let coin = if sans_place { [demande[0], demande[1]] } else { [g, h] };
        let taille = if sans_taille { [demande[2], demande[3]] } else { [l, ht] };
        prop_assert_eq!(r, place([coin[0], coin[1], taille[0], taille[1]]));
    }

    #[test]
    fn changement_d_echelle_valeurs_absurdes(demande in any::<[i32; 4]>(), suggere in any::<[i32; 4]>(),
                                             a in any::<bool>(), b in any::<bool>()) {
        let _ = place_au_changement_d_echelle(place(demande), a, b, lim(suggere));
        let _ = ecran_de(lim(suggere), ECRANS);
        let _ = lim(suggere).centre();
    }
}

#[test]
fn centrer_dans_la_zone() {
    assert_eq!(centrer([200, 100], lim([0, 0, 1000, 500])), [400, 200]);
    assert_eq!(centrer([200, 100], lim([-1920, 0, -920, 500])), [-1520, 200]);
    assert_eq!(centrer([3000, 900], lim([0, 0, 1000, 500])), [0, 0]);
}

/// Contre l'icône : au-dessus d'elle quand la barre est en bas, centré sur elle ; à sa
/// droite quand la barre est à gauche ; au-dessus ou dessous une icône cachée sous la
/// flèche (dans la zone de travail) ; toujours en entier dans la zone.
#[test]
fn contre_l_icone() {
    // Barre en bas (zone de travail jusqu'à 1032), icône à droite.
    let travail = lim([0, 0, 1920, 1032]);
    let icone = lim([1700, 1040, 1724, 1072]);
    assert_eq!(
        placer_contre_l_icone(icone, [360, 400], travail, 8),
        place([1712 - 180, 1032 - 8 - 400, 360, 400])
    );
    // Contre le bord droit : ramené dans la zone.
    let r = placer_contre_l_icone(lim([1900, 1040, 1916, 1072]), [360, 400], travail, 8);
    assert_eq!(r.gauche, 1920 - 8 - 360);
    // Barre à gauche (zone de travail à partir de 48) : à droite de l'icône, bas aligné.
    let gauche = lim([48, 0, 1920, 1080]);
    assert_eq!(
        placer_contre_l_icone(lim([8, 900, 40, 932]), [360, 400], gauche, 8),
        place([48 + 8, 932 - 400, 360, 400])
    );
    // Barre à droite : à gauche de l'icône.
    let droite = lim([0, 0, 1872, 1080]);
    assert_eq!(
        placer_contre_l_icone(lim([1880, 900, 1912, 932]), [360, 400], droite, 8),
        place([1872 - 8 - 360, 932 - 400, 360, 400])
    );
    // Barre en haut : dessous.
    let haut = lim([0, 48, 1920, 1080]);
    assert_eq!(
        placer_contre_l_icone(lim([1700, 8, 1724, 40]), [360, 400], haut, 8).haut,
        48 + 8
    );
    // Icône dans la zone de travail (sous la flèche) : au-dessus s'il y a la place…
    assert_eq!(
        placer_contre_l_icone(lim([1500, 900, 1524, 924]), [360, 400], travail, 8).haut,
        900 - 8 - 400
    );
    // … sinon dessous.
    assert_eq!(
        placer_contre_l_icone(lim([1500, 100, 1524, 124]), [360, 400], travail, 8).haut,
        132
    );
    // Plus haut que la zone : rapetissé.
    assert_eq!(
        placer_contre_l_icone(icone, [360, 5000], travail, 8).hauteur,
        1032 - 16
    );
}

/// Le placement par défaut est celui d'avant les options (collé à la barre, 12 pixels) ;
/// l'écart choisi est en points, converti à l'échelle de l'écran.
#[test]
fn placement_du_volet() {
    let travail = lim([0, 0, 2560, 1380]);
    let icone = lim([2200, 1392, 2232, 1428]);
    let defaut = PlacementVolet::default();
    assert_eq!(ecart_px(&defaut, 1.5), ECART_VOLET);
    assert_eq!(
        placer_le_volet(&defaut, icone, [480, 600], ECRAN, travail, 1.5),
        placer(icone, [480, 600], ECRAN, travail, 12)
    );
    assert_eq!(hauteur_max_points(&defaut, travail, 1.5), None);
    let pp = PlacementVolet {
        contre_l_icone: true,
        ecart: Some(8.0),
        hauteur_max: Some(600.0),
    };
    assert_eq!(ecart_px(&pp, 1.5), 12);
    assert_eq!(ecart_px(&pp, 2.0), 16);
    assert_eq!(
        placer_le_volet(&pp, icone, [480, 600], ECRAN, travail, 2.0),
        placer_contre_l_icone(icone, [480, 600], travail, 16)
    );
    // 600 points tiennent sur un écran de 1380 pixels à l'échelle 1,5 (≈ 900 points)…
    assert_eq!(hauteur_max_points(&pp, travail, 1.5), Some(600.0));
    // … pas sur un petit écran : bornés à la zone moins les écarts.
    let petit = lim([0, 0, 1366, 728]);
    assert_eq!(hauteur_max_points(&pp, petit, 1.5), Some((728.0 - 24.0) / 1.5));
    // Valeurs absurdes : rien ne casse.
    let absurde = PlacementVolet {
        contre_l_icone: false,
        ecart: Some(f32::NAN),
        hauteur_max: Some(f32::INFINITY),
    };
    assert_eq!(ecart_px(&absurde, f32::NAN), ECART_VOLET);
    assert_eq!(hauteur_max_points(&absurde, travail, 0.0), None);
    let enorme = PlacementVolet {
        ecart: Some(1e9),
        hauteur_max: Some(-5.0),
        ..Default::default()
    };
    assert_eq!(ecart_px(&enorme, 1.0), 48);
    assert_eq!(hauteur_max_points(&enorme, travail, 1.0), Some(1.0));
}

/// La place est retenue 1 s après le dernier mouvement, pas pendant ; la première place vue
/// n'est pas un mouvement ; une place inconnue ne change rien.
#[test]
fn place_retenue_apres_un_deplacement() {
    let t0 = std::time::Duration::from_secs(1_000);
    let ms = |n: u64| t0 + std::time::Duration::from_millis(n);
    let mut s = SuiviDePlace::<std::time::Duration>::default();
    assert_eq!(s.voir(None, t0), Retenue::Rien);
    assert_eq!(s.voir(Some(place([10, 10, 900, 600])), ms(10)), Retenue::Rien);
    assert_eq!(s.voir(Some(place([10, 10, 900, 600])), ms(500)), Retenue::Rien);
    // Elle bouge, puis encore : l'attente repart du dernier mouvement.
    assert_eq!(
        s.voir(Some(place([20, 10, 900, 600])), ms(600)),
        Retenue::Attendre(RETENIR_APRES)
    );
    assert_eq!(
        s.voir(Some(place([40, 12, 900, 600])), ms(900)),
        Retenue::Attendre(RETENIR_APRES)
    );
    assert_eq!(
        s.voir(None, ms(1_400)),
        Retenue::Attendre(std::time::Duration::from_millis(500))
    );
    assert_eq!(
        s.voir(Some(place([40, 12, 900, 600])), ms(1_900)),
        Retenue::Retenir
    );
    // Retenue une seule fois.
    assert_eq!(s.voir(Some(place([40, 12, 900, 600])), ms(3_000)), Retenue::Rien);
}

proptest! {
    /// Contre l'icône : toujours en entier dans la zone de travail (s'il y tient), quelles
    /// que soient l'icône et la taille.
    #[test]
    fn contre_l_icone_toujours_dans_la_zone(ig in -5_000..5_000i32, ih in -5_000..5_000i32,
                                            l in 1..3_000i32, h in 1..3_000i32, m in 0..48i32) {
        let travail = lim([0, 0, 1920, 1032]);
        let r = placer_contre_l_icone(lim([ig, ih, ig + 24, ih + 24]), [l, h], travail, m);
        prop_assert!(r.gauche >= m && r.haut >= m);
        prop_assert!(r.gauche + r.largeur <= 1920 - m && r.haut + r.hauteur <= 1032 - m);
    }

    #[test]
    fn contre_l_icone_valeurs_absurdes(icone in any::<[i32; 4]>(), taille in any::<[i32; 2]>(),
                                       travail in any::<[i32; 4]>(), m in any::<i32>()) {
        let _ = placer_contre_l_icone(lim(icone), taille, lim(travail), m);
    }
}

/// Le rectangle (gauche, haut, droite, bas) d'une fenêtre posée en `coin`.
fn rect_pose(coin: [i32; 2], taille: [i32; 2]) -> [i32; 4] {
    [coin[0], coin[1], coin[0] + taille[0], coin[1] + taille[1]]
}

/// Le point est-il dans la fenêtre agrandie de la marge ?
fn couvre(coin: [i32; 2], taille: [i32; 2], point: [i32; 2]) -> bool {
    let r = rect_pose(coin, taille);
    r[0] - MARGE_LOIN <= point[0]
        && point[0] < r[2] + MARGE_LOIN
        && r[1] - MARGE_LOIN <= point[1]
        && point[1] < r[3] + MARGE_LOIN
}

fn dans(coin: [i32; 2], taille: [i32; 2], travail: [i32; 4]) -> bool {
    let r = rect_pose(coin, taille);
    r[0] >= travail[0] && r[1] >= travail[1] && r[2] <= travail[2] && r[3] <= travail[3]
}

/// Loin d'un point : centrée comme avant si le point n'est pas dessous ; sinon juste au-dessus
/// du point ; en dessous quand le dessus manque de place ; à côté quand ni l'un ni l'autre ne
/// tient ; toujours dans la zone de travail.
#[test]
fn fenetre_loin_d_un_point() {
    let travail = [0, 0, 1920, 1040];
    let taille = [500, 300];
    // Le point est loin : la place d'aujourd'hui.
    assert_eq!(
        loin_de(taille, lim(travail), [50, 50]),
        centrer(taille, lim(travail))
    );
    // Au centre (le clic qui a ouvert la fenêtre) : au-dessus, à la même abscisse.
    let c = loin_de(taille, lim(travail), [960, 520]);
    assert_eq!(c[0], centrer(taille, lim(travail))[0]);
    assert_eq!(c[1] + taille[1] + MARGE_LOIN, 520);
    assert!(!couvre(c, taille, [960, 520]) && dans(c, taille, travail));
    // Près du haut : pas de place au-dessus, donc en dessous.
    let travail_bas = [0, 0, 1920, 700];
    let point = [960, 300];
    let c = loin_de(taille, lim(travail_bas), point);
    assert!(c[1] > point[1], "{c:?}");
    assert!(!couvre(c, taille, point) && dans(c, taille, travail_bas));
    // Une fenêtre trop haute pour le dessus comme pour le dessous : à gauche ou à droite.
    let haute = [400, 900];
    let c = loin_de(haute, lim(travail), [960, 520]);
    assert!(!couvre(c, haute, [960, 520]) && dans(c, haute, travail), "{c:?}");
    // Un écran à gauche du principal (coordonnées négatives) : pareil.
    let gauche = [-1920, 0, 0, 1040];
    let c = loin_de(taille, lim(gauche), [-960, 520]);
    assert!(
        !couvre(c, taille, [-960, 520]) && dans(c, taille, gauche),
        "{c:?}"
    );
}

/// Une fenêtre plus grande que la zone : partie de son coin, comme `centrer`, sans plantage.
#[test]
fn fenetre_loin_d_un_point_trop_grande() {
    let travail = [0, 0, 800, 600];
    let c = loin_de([1000, 900], lim(travail), [400, 300]);
    assert_eq!(c, [0, 0]);
    let _ = loin_de(
        [i32::MAX, i32::MAX],
        lim([i32::MIN, i32::MIN, i32::MAX, i32::MAX]),
        [0, 0],
    );
}

proptest! {
    /// Quelle que soit la place du point dans un écran assez grand, la fenêtre ne le couvre
    /// pas et reste entière dans la zone de travail.
    #[test]
    fn loin_de_ne_couvre_jamais_le_point(
        x in 0i32..1920,
        y in 0i32..1040,
        l in 120i32..700,
        h in 80i32..440,
    ) {
        let travail = [0, 0, 1920, 1040];
        let c = loin_de([l, h], lim(travail), [x, y]);
        prop_assert!(!couvre(c, [l, h], [x, y]), "{:?}", c);
        prop_assert!(dans(c, [l, h], travail), "{:?}", c);
    }
}
