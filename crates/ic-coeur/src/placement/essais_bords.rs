//! Les essais des cas limites du placement : côtés de la barre loin de l'icône, icônes à
//! cheval sur le bord de la zone de travail, zones vides ou inversées, débordements des
//! entiers sur 32 bits. Chaque valeur attendue est calculée à la main dans le commentaire.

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

/// Un écran de 2560 × 1440.
const ECRAN: Limites = lim([0, 0, 2560, 1440]);
/// Une zone de travail réduite à un point, tout au bout des entiers.
const BOUT: Limites = lim([i32::MAX, i32::MAX, i32::MAX, i32::MAX]);

/// Le côté de la barre vient de la zone de travail, même quand l'icône est près d'un autre
/// bord ; barre masquée : le bord le plus proche du centre de l'icône, sur des écrans qui ne
/// commencent pas en (0, 0).
#[test]
fn cote_de_la_barre_loin_de_l_icone() {
    let a_gauche = lim([0, 700, 20, 730]);
    assert_eq!(
        cote_de_la_barre(a_gauche, ECRAN, lim([0, 0, 2560, 1380])),
        Cote::Bas
    );
    assert_eq!(
        cote_de_la_barre(a_gauche, ECRAN, lim([0, 60, 2560, 1440])),
        Cote::Haut
    );
    assert_eq!(
        cote_de_la_barre(a_gauche, ECRAN, lim([0, 0, 2490, 1440])),
        Cote::Droite
    );
    let en_bas = lim([1200, 1420, 1230, 1440]);
    assert_eq!(
        cote_de_la_barre(en_bas, ECRAN, lim([70, 0, 2560, 1440])),
        Cote::Gauche
    );
    // Barre masquée, icône près du bord droit : centre (2420, 715), à 140 px de la droite.
    assert_eq!(
        cote_de_la_barre(lim([2400, 700, 2440, 730]), ECRAN, ECRAN),
        Cote::Droite
    );
    // Un écran sous le principal : icône à 10 px de son haut (1440).
    let dessous = lim([0, 1440, 2560, 2880]);
    assert_eq!(
        cote_de_la_barre(lim([1260, 1442, 1300, 1458]), dessous, dessous),
        Cote::Haut
    );
    // Un écran à droite du principal : icône à 10 px de son bord gauche (2560).
    let a_droite = lim([2560, 0, 5120, 1440]);
    assert_eq!(
        cote_de_la_barre(lim([2562, 700, 2578, 740]), a_droite, a_droite),
        Cote::Gauche
    );
}

/// Contre la barre : la place entière sur chaque côté, et les bornes de la zone.
#[test]
fn placer_tous_les_cotes_en_entier() {
    // Barre en haut : centré sur l'icône (2216 − 180), sous la barre.
    let haut = lim([0, 60, 2560, 1440]);
    assert_eq!(
        placer(lim([2200, 10, 2232, 50]), [360, 420], ECRAN, haut, 10),
        place([2036, 70, 360, 420])
    );
    // Barre à droite : bas aligné sur le bas de l'icône (1330 − 420).
    let droite = lim([0, 0, 2490, 1440]);
    assert_eq!(
        placer(lim([2510, 1300, 2540, 1330]), [360, 420], ECRAN, droite, 10),
        place([2120, 910, 360, 420])
    );
    let gauche = lim([70, 0, 2560, 1440]);
    // Icône tout en haut : le haut de la fenêtre reste à la marge (10), pas au-dessus.
    assert_eq!(
        placer(lim([20, 0, 50, 30]), [360, 420], ECRAN, gauche, 10),
        place([80, 10, 360, 420])
    );
    // Icône tout en bas : le bas reste à la marge (1440 − 10 − 420 = 1010).
    assert_eq!(
        placer(lim([20, 1420, 50, 1440]), [360, 420], ECRAN, gauche, 10),
        place([80, 1010, 360, 420])
    );
    // Une zone tout au bout des entiers : la marge déborde, ramenée au plus grand entier.
    assert_eq!(
        placer(lim([0, 0, 0, 0]), [100, 100], BOUT, BOUT, 48),
        place([i32::MAX, i32::MAX, 1, 1])
    );
}

/// Le petit menu, barre en bas : au-dessus du clic, retourné vers la gauche quand il ne tient
/// pas à droite, toujours à la marge des bords.
#[test]
fn petit_menu_barre_en_bas() {
    let travail = lim([0, 0, 2560, 1380]);
    let icone = lim([2200, 1392, 2232, 1428]);
    let menu = |point| placer_au_point(point, icone, [240, 200], ECRAN, travail, 8);
    // Au milieu : le coin bas gauche sur le clic.
    assert_eq!(menu([1000, 700]), place([1000, 500, 240, 200]));
    // 2320 + 240 = 2560 dépasse 2552 : retourné vers la gauche (2320 − 240).
    assert_eq!(menu([2320, 700]), place([2080, 500, 240, 200]));
    // Sur le bord droit : retourné, puis ramené à la marge (2560 − 8 − 240).
    assert_eq!(menu([2560, 700]), place([2312, 500, 240, 200]));
    // Sur le bord gauche : ramené à la marge.
    assert_eq!(menu([0, 700]), place([8, 500, 240, 200]));
}

/// Le petit menu, barre sur le côté : au-dessus du clic s'il y a la place sous la marge du
/// haut, sinon dessous.
#[test]
fn petit_menu_barre_sur_le_cote() {
    let gauche = lim([70, 0, 2560, 1440]);
    let icone = lim([20, 1300, 50, 1330]);
    let menu = |point, marge| placer_au_point(point, icone, [240, 200], ECRAN, gauche, marge);
    // Le clic sur la barre (x = 40) est ramené au bord de la zone (70), puis à la marge.
    assert_eq!(menu([40, 800], 8), place([78, 600, 240, 200]));
    // 100 − 200 est au-dessus de la zone : sous le clic.
    assert_eq!(menu([40, 100], 8), place([78, 100, 240, 200]));
    assert_eq!(menu([40, 100], 0), place([70, 100, 240, 200]));
    // 204 − 200 = 4 : dans la zone, mais pas à la marge (8) : sous le clic.
    assert_eq!(menu([40, 204], 8), place([78, 204, 240, 200]));
}

/// Le petit menu dans des zones absurdes : trop petite pour la marge, inversée, tout au bout
/// des entiers. Rien ne plante, la place reste à la marge.
#[test]
fn petit_menu_zones_absurdes() {
    let menu = |travail, marge| placer_au_point([5, 5], lim([0; 4]), [240, 200], ECRAN, lim(travail), marge);
    assert_eq!(menu([0, 0, 10, 10], 8), place([8, 8, 1, 1]));
    assert_eq!(menu([100, 100, 50, 50], 0), place([100, 100, 1, 1]));
    assert_eq!(
        placer_au_point([0, 0], lim([0; 4]), [10, 10], BOUT, BOUT, 48),
        place([i32::MAX, i32::MAX, 1, 1])
    );
}

proptest! {
    #[test]
    fn petit_menu_valeurs_absurdes(point in any::<[i32; 2]>(), icone in any::<[i32; 4]>(),
                                   taille in any::<[i32; 2]>(), e in any::<[i32; 4]>(),
                                   t in any::<[i32; 4]>(), marge in any::<i32>()) {
        let r = placer_au_point(point, lim(icone), taille, lim(e), lim(t), marge);
        prop_assert!(r.largeur >= 1 && r.hauteur >= 1);
    }
}

/// Contre l'icône, quand l'icône est à cheval sur le bord de la zone de travail : la place
/// suit l'icône, sans être ramenée au bord.
#[test]
fn contre_l_icone_a_cheval_sur_le_bord() {
    let travail = [0, 0, 1920, 1032];
    let fenetre = |icone, zone| placer_contre_l_icone(lim(icone), [360, 400], lim(zone), 8);
    // Centre (1712, 1032) : barre en bas ; au-dessus de l'icône (1020 − 8 − 400).
    assert_eq!(
        fenetre([1700, 1020, 1724, 1044], travail),
        place([1532, 612, 360, 400])
    );
    // Centre (1712, 45) au-dessus de la zone (48) : dessous (60 + 8), centré sur l'icône.
    assert_eq!(
        fenetre([1700, 30, 1724, 60], [0, 48, 1920, 1080]),
        place([1532, 68, 360, 400])
    );
    // Centre (46, 916) à gauche de la zone (48) : à sa droite (56 + 8), bas aligné.
    let gauche = [48, 0, 1920, 1080];
    assert_eq!(fenetre([36, 900, 56, 932], gauche), place([64, 532, 360, 400]));
    // Centre (48, 512) sur le bord gauche : dans la zone, donc au-dessus (500 − 408).
    assert_eq!(fenetre([36, 500, 60, 524], gauche), place([56, 92, 360, 400]));
    // Centre (1872, 916) sur le bord droit : à sa gauche (1860 − 8 − 360).
    assert_eq!(
        fenetre([1860, 900, 1884, 932], [0, 0, 1872, 1080]),
        place([1492, 532, 360, 400])
    );
    // Centre (24, 48) dans le coin : à gauche de la zone, pas au-dessus.
    assert_eq!(
        fenetre([8, 36, 40, 60], [48, 48, 1920, 1080]),
        place([56, 56, 360, 400])
    );
}

/// Contre une icône dans la zone de travail : au-dessus s'il reste la marge du haut, sinon
/// dessous ; toujours centré sur l'icône.
#[test]
fn contre_l_icone_dans_la_zone() {
    let travail = lim([0, 0, 1920, 1032]);
    let fenetre = |icone| placer_contre_l_icone(lim(icone), [360, 400], travail, 8);
    // 600 − 8 − 400 = 192 : au-dessus, centré (912 − 180).
    assert_eq!(fenetre([900, 600, 924, 624]), place([732, 192, 360, 400]));
    // 410 − 8 − 400 = 2, moins que la marge : dessous (434 + 8).
    assert_eq!(fenetre([900, 410, 924, 434]), place([732, 442, 360, 400]));
}

/// Contre l'icône dans des zones limites : trop petite (la fenêtre rapetisse à la zone moins
/// les marges), sans largeur, tout au bout des entiers.
#[test]
fn contre_l_icone_zones_limites() {
    assert_eq!(
        placer_contre_l_icone(
            lim([500, 950, 524, 980]),
            [5000, 5000],
            lim([100, 100, 1100, 900]),
            8
        ),
        place([108, 108, 984, 784])
    );
    // Une zone sans largeur : l'icône en son milieu n'est pas « à droite » de la zone.
    assert_eq!(
        placer_contre_l_icone(lim([90, 500, 110, 524]), [50, 200], lim([100, 0, 100, 1000]), 8),
        place([108, 292, 1, 200])
    );
    assert_eq!(
        placer_contre_l_icone(lim([0; 4]), [10, 10], BOUT, 48),
        place([i32::MAX, i32::MAX, 1, 1])
    );
}

/// L'échelle, l'écart et la hauteur maximale : échelles nulles ou négatives ramenées à 1, zone
/// de travail qui ne commence pas en haut de l'écran.
#[test]
fn volet_echelles_et_zones() {
    let pp = PlacementVolet {
        contre_l_icone: true,
        ecart: Some(8.0),
        hauteur_max: Some(600.0),
    };
    assert_eq!(ecart_px(&pp, 0.0), 8);
    assert_eq!(ecart_px(&pp, -2.0), 8);
    assert_eq!(ecart_px(&pp, f32::INFINITY), 8);
    // Zone de 728 px de haut à partir de y = 100 : (728 − 2 × 12) / 1,5.
    assert_eq!(
        hauteur_max_points(&pp, lim([0, 100, 1366, 828]), 1.5),
        Some(704.0 / 1.5)
    );
}

/// Une place n'est pas valable dès qu'un seul de ses critères manque ; les tailles juste
/// suffisantes le sont.
#[test]
fn place_valable_critere_par_critere() {
    assert_eq!(place_valable(place([-32_000, 80, 940, 660])), None);
    assert_eq!(place_valable(place([100, -32_000, 940, 660])), None);
    assert_eq!(place_valable(place([100, 80, 199, 660])), None);
    assert_eq!(place_valable(place([100, 80, 940, 149])), None);
    assert_eq!(
        place_valable(place([100, 80, 200, 150])),
        Some(place([100, 80, 200, 150]))
    );
}

/// Une zone de travail vide ou inversée : la place tient en un pixel, sans plantage.
#[test]
fn garder_visible_zone_vide() {
    assert_eq!(
        garder_visible(place([10, 10, 900, 600]), lim([100, 100, 100, 100]), [760, 480]),
        place([100, 100, 1, 1])
    );
    assert_eq!(
        garder_visible(place([10, 10, 900, 600]), lim([100, 100, 50, 50]), [760, 480]),
        place([100, 100, 1, 1])
    );
}

/// L'écran d'un rectangle : rien quand il est à côté de l'écran ; la plus grande aire, pas le
/// plus grand périmètre.
#[test]
fn ecran_de_aire_et_voisins() {
    let r = lim([3000, 100, 3100, 200]);
    assert_eq!(ecran_de(r, [lim([0, 0, 1920, 1200])]), None);
    // 40 × 40 = 1600 sur le premier, 10 × 100 = 1000 sur le second.
    let ecrans = [lim([0, 0, 40, 40]), lim([40, 0, 1000, 1000])];
    assert_eq!(ecran_de(lim([0, 0, 50, 100]), ecrans), Some(0));
    // À aire égale (50 × 100 sur chacun), le premier.
    let egaux = [lim([0, 0, 50, 100]), lim([50, 0, 100, 100])];
    assert_eq!(ecran_de(lim([0, 0, 100, 100]), egaux), Some(0));
}

/// Un rectangle suggéré d'un pixel est suivi ; un rectangle immense donne la plus grande
/// taille possible.
#[test]
fn changement_d_echelle_limites() {
    let demande = place([10, 20, 300, 400]);
    assert_eq!(
        place_au_changement_d_echelle(demande, false, false, lim([5, 5, 6, 6])),
        place([5, 5, 1, 1])
    );
    assert_eq!(
        place_au_changement_d_echelle(demande, false, false, lim([i32::MIN, 0, i32::MAX, 10])),
        place([i32::MIN, 0, i32::MAX, 10])
    );
}

/// Centrer dans une zone qui ne commence pas en haut ; une taille négative absurde pousse le
/// coin au-delà des entiers : ramené au plus grand.
#[test]
fn centrer_limites() {
    assert_eq!(centrer([200, 100], lim([0, 100, 1000, 600])), [400, 300]);
    assert_eq!(centrer([i32::MIN, i32::MIN], BOUT), [i32::MAX, i32::MAX]);
}

/// Loin d'un point, quand ni le dessus ni le dessous ne tiennent : à gauche du point, sinon à
/// sa droite ; la place exacte, pas seulement « loin et dans la zone ».
#[test]
fn loin_de_sur_les_cotes() {
    // Centrée en (760, 70) ; à gauche : 960 − 24 − 400.
    assert_eq!(
        loin_de([400, 900], lim([0, 0, 1920, 1040]), [960, 520]),
        [536, 70]
    );
    // Centrée en (300, 70) ; la gauche sort de la zone : à droite (300 + 24 + 1).
    assert_eq!(
        loin_de([400, 900], lim([0, 0, 1000, 1040]), [300, 520]),
        [325, 70]
    );
    // Écran à gauche du principal : ni la gauche (−824) ni la droite (−375 + 400 > 0) ne
    // tiennent, et toutes, ramenées, couvrent le point : le dessus ramené.
    assert_eq!(
        loin_de([400, 900], lim([-800, 0, 0, 1040]), [-400, 520]),
        [-600, 0]
    );
    // Écran au-dessus du principal : le dessous (−375 + 400 > 0) ne tient pas ; à gauche.
    assert_eq!(
        loin_de([900, 400], lim([0, -800, 1920, 0]), [960, -400]),
        [36, -600]
    );
}

/// Loin d'un point, une fenêtre plus large que la zone : aucune place ne tient ; la première
/// qui, ramenée dans la zone, ne couvre pas le point (le dessus : 600 − 24 − 300).
#[test]
fn loin_de_trop_large() {
    assert_eq!(
        loin_de([1200, 300], lim([0, 0, 1000, 1040]), [500, 600]),
        [0, 276]
    );
}

/// Loin d'un point à côté de la place centrée, de chaque côté : à `MARGE_LOIN` près ou plus
/// loin, la place centrée reste ; un pixel plus près, elle s'en va. Centrée en (710, 370),
/// 500 × 300 : avec la marge, de 686 à 1234 (exclu) en largeur, de 346 à 694 (exclu) en
/// hauteur.
#[test]
fn loin_de_juste_a_cote_du_centre() {
    let (taille, travail) = ([500, 300], lim([0, 0, 1920, 1040]));
    let centre = centrer(taille, travail);
    assert_eq!(centre, [710, 370]);
    // À droite.
    assert_eq!(loin_de(taille, travail, [1234, 520]), centre);
    assert_eq!(loin_de(taille, travail, [1900, 520]), centre);
    assert_ne!(loin_de(taille, travail, [1233, 520]), centre);
    // Dessous : la place centrée reste à 694, monte au-dessus du point à 693.
    assert_eq!(loin_de(taille, travail, [960, 694]), centre);
    assert_eq!(loin_de(taille, travail, [960, 693]), [710, 369]);
    // Dessus et à gauche : la marge compte aussi.
    assert_eq!(loin_de(taille, travail, [960, 345]), centre);
    assert_ne!(loin_de(taille, travail, [960, 346]), centre);
    assert_eq!(loin_de(taille, travail, [685, 520]), centre);
    assert_ne!(loin_de(taille, travail, [686, 520]), centre);
}

/// L'icône supposée quand Windows ne dit pas où est l'icône : un carré centré sur la souris,
/// contre lequel le volet s'ouvre comme contre une vraie icône ; aux bouts des entiers, le carré
/// est rogné, jamais faux.
#[test]
fn icone_de_repli_autour_de_la_souris() {
    let r = icone_de_repli([500, -300]);
    assert_eq!(r.centre(), [500, -300]);
    assert_eq!(r.largeur(), 2 * i64::from(DEMI_ICONE_DE_REPLI));
    assert_eq!(r.hauteur(), r.largeur());
    assert!(r.contient([500, -300]));
    let bout = icone_de_repli([i32::MAX, i32::MIN]);
    assert_eq!((bout.droite, bout.haut), (i32::MAX, i32::MIN));
    assert!(bout.aire() > 0);
    // Le volet posé contre ce carré, barre en bas : au-dessus de la souris, centré sur elle.
    let travail = lim([0, 0, 1920, 1032]);
    let v = placer_contre_l_icone(icone_de_repli([960, 1050]), [360, 400], travail, 8);
    assert_eq!(v.limites().centre()[0], 960);
    assert!(v.limites().bas <= 1050 - DEMI_ICONE_DE_REPLI);
}

/// Le petit menu reste à `ECART_MENU` des bords de la zone de travail, même cliqué tout au bord.
#[test]
fn petit_menu_a_son_ecart_des_bords() {
    let travail = lim([0, 0, 2560, 1380]);
    let icone = lim([2530, 1392, 2556, 1428]);
    let r = placer_au_point([2559, 1410], icone, [240, 200], ECRAN, travail, ECART_MENU);
    assert_eq!(r.limites().droite, 2560 - ECART_MENU);
    assert_eq!(r.limites().bas, 1380 - ECART_MENU);
    let r = placer_au_point([2559, 1410], icone, [2700, 200], ECRAN, travail, ECART_MENU);
    assert_eq!((r.gauche, r.limites().droite), (ECART_MENU, 2560 - ECART_MENU));
}

/// Une fenêtre encore invisible est emmenée sur l'écran de l'icône : son coin tombe dans la
/// zone de travail de cet écran, même un écran aux coordonnées négatives.
#[test]
fn coin_d_arrivee_sur_l_ecran() {
    for travail in [
        lim([0, 0, 1920, 1040]),
        lim([-3840, -200, 0, 1880]),
        lim([2560, -1440, 5120, -40]),
    ] {
        let coin = coin_d_arrivee(travail);
        assert!(travail.contient(coin), "{travail:?} {coin:?}");
        assert_eq!(
            coin,
            [travail.gauche + ECART_D_ARRIVEE, travail.haut + ECART_D_ARRIVEE]
        );
    }
    assert_eq!(coin_d_arrivee(BOUT), [i32::MAX, i32::MAX]);
}

/// La taille est atteinte à `ECART_DE_TAILLE_TOLERE` près sur chaque côté, pas au-delà.
#[test]
fn taille_atteinte_au_pixel_pres() {
    let e = ECART_DE_TAILLE_TOLERE;
    assert!(a_sa_taille([480, 600], [480, 600]));
    assert!(a_sa_taille([480 + e, 600 - e], [480, 600]));
    assert!(!a_sa_taille([480 + e + 1, 600], [480, 600]));
    assert!(!a_sa_taille([480, 600 - e - 1], [480, 600]));
    assert!(!a_sa_taille([i32::MIN, 0], [i32::MAX, 0]));
}
