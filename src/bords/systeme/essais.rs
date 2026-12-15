//! Les essais du système Windows : ils parlent à Windows pour de vrai, sur ce PC. Aucune
//! fenêtre n'est jamais montrée : toutes viennent de la fabrique de fenêtre cachée, et sont
//! détruites à la fin de chaque essai.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetWindowLongPtrW, IsWindowVisible, SWP_NOACTIVATE,
    SWP_NOZORDER, SendMessageW, SetWindowLongPtrW, SetWindowPos, WM_APP, WM_DPICHANGED, WM_SETTINGCHANGE,
};
use windows::core::HSTRING;

use super::cachee::{ClasseDejaLa, fenetre_cachee};
use super::dossier::{disque_local, dossier_de_depart, racine_de_lecteur};
use super::echelle::suivre_windows;
use super::fenetre::{CLASSE_WINIT, fenetre_du_fil, hwnd, rect_fenetre};
use super::theme_winit::sans_theme_de_winit;
use crate::bords::garde::sans_panique;
use crate::bords::ignorer::ignorer;

/// La procédure par défaut, sous la garde commune comme toute procédure de `src/`.
extern "system" fn par_defaut(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    sans_panique("essai, procédure par défaut", LRESULT(0), || {
        // SAFETY: les paramètres viennent de Windows et sont rendus tels quels à la procédure
        // par défaut.
        unsafe { DefWindowProcW(h, m, w, l) }
    })
}

/// Une fenêtre jamais montrée, de cette classe, avec ce titre, sur le fil qui appelle.
fn cachee(classe: &str, titre: &str) -> isize {
    fenetre_cachee(
        &HSTRING::from(classe),
        &HSTRING::from(titre),
        par_defaut,
        ClasseDejaLa::Reprendre,
    )
    .expect("fenêtre cachée")
    .0 as isize
}

fn detruire(fenetres: &[isize]) {
    for &h in fenetres {
        // SAFETY: fenêtres créées par l'essai, sur ce fil.
        ignorer(unsafe { DestroyWindow(hwnd(h)) }, "fenêtre déjà détruite");
    }
}

/// `fenetre_du_fil` ne rend jamais une fenêtre d'une autre classe que celle de winit (ex. « NVOGLDC
/// invisible », créée cachée par le pilote OpenGL de NVIDIA dans chaque programme), même au
/// même titre ; deux fenêtres de winit du même titre ne se confondent pas (`prises`).
#[test]
fn fenetre_du_fil_ne_rend_que_les_fenetres_de_winit_pas_prises() {
    let titre = "Titre d'essai de la fenetre du fil";
    // L'étrangère est créée la première, puis deux fenêtres de winit au même titre.
    let etrangere = cachee("STATIC", titre);
    let premiere = cachee(CLASSE_WINIT, titre);
    let deuxieme = cachee(CLASSE_WINIT, titre);
    assert!(etrangere != 0 && premiere != 0 && deuxieme != 0);
    let a = fenetre_du_fil(titre, &[]).expect("une fenêtre de winit");
    assert_ne!(a, etrangere, "jamais la fenêtre étrangère");
    assert!(a == premiere || a == deuxieme);
    let b = fenetre_du_fil(titre, &[a]).expect("l'autre fenêtre de winit");
    assert_ne!(b, etrangere, "jamais la fenêtre étrangère");
    assert!(b != a && (b == premiere || b == deuxieme));
    assert_eq!(fenetre_du_fil(titre, &[a, b]), None, "les deux prises : rien");
    assert_eq!(fenetre_du_fil("Un autre titre", &[]), None);
    detruire(&[etrangere, premiere, deuxieme]);
}

/// La fabrique refuse une deuxième fenêtre de la même classe quand elle doit être la seule
/// (l'icône unique), et la reprend sinon (une deuxième zone d'icônes).
#[test]
fn la_fabrique_refuse_ou_reprend_une_classe_deja_la() {
    let classe = HSTRING::from(format!("essai-fabrique-{}", std::process::id()));
    let titre = HSTRING::from("Essai de la fabrique");
    let premiere = fenetre_cachee(&classe, &titre, par_defaut, ClasseDejaLa::Refuser).expect("la première");
    assert_eq!(
        fenetre_cachee(&classe, &titre, par_defaut, ClasseDejaLa::Refuser),
        Err("classe de fenêtre refusée".to_string())
    );
    let reprise = fenetre_cachee(&classe, &titre, par_defaut, ClasseDejaLa::Reprendre).expect("reprise");
    assert_ne!(premiere, reprise);
    // Une fenêtre cachée n'est jamais montrée.
    for h in [premiere, reprise] {
        // SAFETY: fenêtre créée par l'essai, sur ce fil.
        assert!(!unsafe { IsWindowVisible(h) }.as_bool());
    }
    detruire(&[premiere.0 as isize, reprise.0 as isize]);
}

/// Où la procédure « comme winit » pose la fenêtre quand son échelle change : ailleurs que là
/// où Windows le suggère.
const POSE_PAR_WINIT: [i32; 4] = [900, 700, 400, 250];

/// Une procédure qui répond à `WM_DPICHANGED` comme winit 0.30 : en posant la fenêtre à un
/// endroit qu'elle calcule elle-même.
extern "system" fn comme_winit(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    sans_panique("essai, procédure comme winit", LRESULT(0), || {
        if m == WM_DPICHANGED {
            let [x, y, cx, cy] = POSE_PAR_WINIT;
            // SAFETY: fenêtre de ce fil, jamais montrée ; rien n'est activé.
            ignorer(
                unsafe { SetWindowPos(h, None, x, y, cx, cy, SWP_NOZORDER | SWP_NOACTIVATE) },
                "l'essai regarde ensuite où elle est",
            );
            return LRESULT(0);
        }
        par_defaut(h, m, w, l)
    })
}

/// Le changement d'échelle (C-113) : une fenêtre suivie prend le rectangle que Windows
/// suggère, quoi que winit demande ; une fenêtre non suivie va où winit la pose ; hors d'un
/// changement d'échelle, rien n'est corrigé.
#[test]
fn le_changement_d_echelle_suit_windows() {
    // Deux fenêtres de la même classe, à la procédure « comme winit » : l'une suivie, l'autre
    // témoin.
    let classe = HSTRING::from(format!("essai-echelle-winit-{}", std::process::id()));
    let titre = HSTRING::from("Essai d'échelle");
    let nouvelle = || {
        fenetre_cachee(&classe, &titre, comme_winit, ClasseDejaLa::Reprendre)
            .expect("fenêtre cachée")
            .0 as isize
    };
    let (suivie, temoin) = (nouvelle(), nouvelle());
    assert!(suivre_windows(suivie));
    assert!(suivre_windows(suivie), "sans effet de plus la deuxième fois");
    let suggere = RECT {
        left: 100,
        top: 120,
        right: 400,
        bottom: 320,
    };
    let changer = |h: isize| {
        // SAFETY: fenêtre de ce fil ; le RECT suggéré vit pendant l'appel (envoi synchrone).
        unsafe {
            SendMessageW(
                hwnd(h),
                WM_DPICHANGED,
                Some(WPARAM(0x0090_0090)),
                Some(LPARAM((&raw const suggere) as isize)),
            )
        };
    };
    changer(suivie);
    changer(temoin);
    assert_eq!(
        rect_fenetre(suivie),
        Some([100, 120, 400, 320]),
        "le rectangle de Windows"
    );
    let [x, y, cx, cy] = POSE_PAR_WINIT;
    assert_eq!(
        rect_fenetre(temoin),
        Some([x, y, x + cx, y + cy]),
        "la place de winit"
    );
    // Hors d'un changement d'échelle, la fenêtre suivie va où on la pose.
    // SAFETY: fenêtre de ce fil, jamais montrée.
    ignorer(
        unsafe {
            SetWindowPos(
                hwnd(suivie),
                None,
                10,
                20,
                300,
                200,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
        },
        "l'essai regarde ensuite où elle est",
    );
    assert_eq!(rect_fenetre(suivie), Some([10, 20, 310, 220]));
    detruire(&[suivie, temoin]);
}

/// Une procédure qui compte, comme le ferait winit, les messages qu'elle reçoit, dans les données
/// de sa fenêtre (`GWLP_USERDATA`) : +1 par `WM_SETTINGCHANGE`, +0x1_0000 par `WM_APP`.
extern "system" fn compte_comme_winit(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    sans_panique("essai, procédure qui compte", LRESULT(0), || {
        let pas = match m {
            WM_SETTINGCHANGE => 1,
            WM_APP => 0x1_0000,
            _ => return par_defaut(h, m, w, l),
        };
        // SAFETY: fenêtre de ce fil, créée par l'essai ; ses données sont un simple nombre.
        unsafe { SetWindowLongPtrW(h, GWLP_USERDATA, GetWindowLongPtrW(h, GWLP_USERDATA) + pas) };
        LRESULT(0)
    })
}

/// C-127 : un `WM_SETTINGCHANGE` n'arrive jamais à winit d'une fenêtre où il est coupé (winit
/// le changerait en une image par fenêtre) ; les autres messages lui arrivent toujours ; une
/// fenêtre témoin, sans la coupure, le reçoit.
#[test]
fn le_theme_n_arrive_jamais_a_winit() {
    let classe = HSTRING::from(format!("essai-theme-winit-{}", std::process::id()));
    let titre = HSTRING::from("Essai du thème sans winit");
    let nouvelle = || {
        fenetre_cachee(&classe, &titre, compte_comme_winit, ClasseDejaLa::Reprendre)
            .expect("fenêtre cachée")
            .0 as isize
    };
    let (coupee, temoin) = (nouvelle(), nouvelle());
    assert!(sans_theme_de_winit(coupee));
    assert!(sans_theme_de_winit(coupee), "sans effet de plus la deuxième fois");
    let zone: Vec<u16> = "ImmersiveColorSet\0".encode_utf16().collect();
    for h in [coupee, temoin] {
        for m in [WM_SETTINGCHANGE, WM_APP, WM_SETTINGCHANGE] {
            // SAFETY: fenêtre de ce fil ; le texte vit pendant l'envoi (synchrone).
            unsafe { SendMessageW(hwnd(h), m, Some(WPARAM(0)), Some(LPARAM(zone.as_ptr() as isize))) };
        }
    }
    // SAFETY: fenêtres de ce fil, créées par l'essai.
    let recus = |h: isize| unsafe { GetWindowLongPtrW(hwnd(h), GWLP_USERDATA) };
    assert_eq!(recus(coupee), 0x1_0000, "seul WM_APP arrive à winit");
    assert_eq!(recus(temoin), 0x1_0002, "le témoin reçoit tout");
    detruire(&[coupee, temoin]);
}

/// Le sélecteur ne regarde jamais un chemin réseau depuis le fil des fenêtres : seulement
/// un disque fixe de ce PC.
#[test]
fn chemins_reseau_reconnus() {
    for reseau in [
        r"\\serveur\partage",
        r"\\?\C:\x",
        r"\\.\C:\x",
        "//serveur/partage",
        r"Installateurs\x",
        "C:",
        "",
    ] {
        assert_eq!(racine_de_lecteur(Path::new(reseau)), None, "{reseau}");
        assert!(!disque_local(Path::new(reseau)), "{reseau}");
    }
    assert_eq!(
        racine_de_lecteur(Path::new(r"Z:\Installateurs")).as_deref(),
        Some(r"Z:\")
    );
    assert_eq!(
        racine_de_lecteur(Path::new("d:/Installateurs")).as_deref(),
        Some(r"d:\")
    );
    // Le disque du système est un disque fixe.
    let systeme = std::env::var("SystemRoot").expect("SystemRoot");
    assert!(disque_local(Path::new(&systeme)), "{systeme}");
}

/// Un chemin qui passe par un lien ou une jonction n'est pas regardé comme local : il peut
/// mener à un partage réseau. Aucune fenêtre ne s'ouvre pendant l'essai.
#[test]
fn redirection_jamais_locale() {
    use std::os::windows::process::CommandExt;
    /// `CREATE_NO_WINDOW` : aucune fenêtre ne s'ouvre.
    const SANS_FENETRE: u32 = 0x0800_0000;
    // Effacé à la fin, même en échec.
    let garde = crate::bords::dossier_d_essai::DossierDEssai::nouveau("jonction");
    let d = garde.chemin();
    let cible = d.join("cible");
    std::fs::create_dir_all(cible.join("dedans")).expect("dossier");
    let jonction = d.join("jonction");
    let fait = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(&jonction)
        .arg(&cible)
        .creation_flags(SANS_FENETRE)
        .output()
        .expect("mklink");
    assert!(fait.status.success(), "{fait:?}");
    assert!(disque_local(&cible.join("dedans")), "un vrai dossier");
    assert!(disque_local(&d.join("pas-encore-cree")), "pas encore créé");
    assert!(!disque_local(&jonction), "la jonction elle-même");
    assert!(
        !disque_local(&jonction.join("dedans")),
        "au travers de la jonction"
    );
    // Le sélecteur part alors du profil de l'utilisateur.
    let profil = PathBuf::from(std::env::var("USERPROFILE").expect("profil"));
    assert_eq!(dossier_de_depart(Some(&jonction)), Some(profil.clone()));
    assert_eq!(
        dossier_de_depart(Some(Path::new(r"\\serveur\partage"))),
        Some(profil.clone())
    );
    assert_eq!(dossier_de_depart(None), Some(profil));
    assert_eq!(dossier_de_depart(Some(&cible)), Some(cible.clone()));
    // Retirer la jonction ne touche pas à sa cible.
    std::fs::remove_dir(&jonction).expect("jonction retirée");
    assert!(cible.join("dedans").is_dir());
}

/// Savoir si un lecteur est un disque fixe n'attend pas le réseau : toutes les lettres,
/// lecteurs réseau compris (même injoignables), en bien moins d'une seconde.
#[test]
fn disque_local_repond_vite() {
    let debut = Instant::now();
    for lettre in 'A'..='Z' {
        let _ = disque_local(Path::new(&format!(r"{lettre}:\Installateurs")));
    }
    let duree = debut.elapsed();
    assert!(duree < Duration::from_secs(1), "{duree:?}");
}

/// La taille d'ouverture de « Signaler un problème », de la zone de travail de l'écran de la
/// souris, lue à Windows, jusqu'au choix de `ouvrir`. Lue : dans l'écran, pas vide, une échelle
/// de Windows (100 % à 500 %), et la taille choisie est celle que borne le cœur. Pas lue (un PC
/// sans session ni écran) : la taille choisie est la taille voulue. Le cas qui n'a pas eu lieu
/// sur ce PC est vérifié aussi, par le choix seul (sans Windows).
#[test]
fn la_zone_de_travail_de_la_souris_se_lit() {
    use crate::bords::fenetres::signaler::{TAILLE, TAILLE_MIN, taille_choisie};
    use ic_coeur::gestes::signaler::taille_d_ouverture;

    match super::ecran::zone_de_travail_de_la_souris() {
        Some((zone, echelle)) => {
            let [x, y] = super::ecran::position_souris().expect("la souris, lue juste avant");
            let ([g, h, d, b], _) = super::ecran::ecran_autour(x, y).expect("l'écran, lu juste avant");
            assert!(zone[0] > 0 && zone[1] > 0, "{zone:?}");
            assert!(zone[0] <= d - g && zone[1] <= b - h, "{zone:?}");
            assert!((1.0..=5.0).contains(&echelle), "{echelle}");
            let t = taille_choisie(Some((zone, echelle)));
            assert_eq!(t, taille_d_ouverture(zone, echelle));
            assert!(
                (0..2).all(|i| TAILLE_MIN[i] <= t[i] && t[i] <= TAILLE[i]),
                "{t:?}"
            );
        }
        None => assert_eq!(taille_choisie(None), TAILLE),
    }
    // Les deux cas, quel que soit ce PC : sans lecture, la taille voulue ; avec une petite zone
    // inventée (1366 × 768 à 150 %, barre des tâches ôtée), la taille bornée.
    assert_eq!(taille_choisie(None), TAILLE);
    let petite = ([1366, 768 - 72], 1.5);
    assert_eq!(
        taille_choisie(Some(petite)),
        taille_d_ouverture(petite.0, petite.1)
    );
}

proptest::proptest! {
    /// Un dossier de départ quelconque (il vient des réglages du logiciel, modifiables à la
    /// main) : jamais de panique ; une racine de lecteur seulement pour `X:\…` ou `X:/…`, jamais
    /// pour un chemin réseau ou de périphérique.
    #[test]
    fn un_chemin_quelconque_ne_donne_une_racine_que_s_il_en_a_une(
        texte in "(?s).{0,40}",
        lettre in "[A-Za-z]",
        separateur in "[\\\\/]",
        reste in "(?s).{0,20}",
    ) {
        if let Some(racine) = racine_de_lecteur(Path::new(&texte)) {
            let o = texte.as_bytes();
            proptest::prop_assert!(o.len() >= 3 && o[0].is_ascii_alphabetic() && o[1] == b':');
            proptest::prop_assert!(o[2] == b'\\' || o[2] == b'/');
            proptest::prop_assert_eq!(racine, format!("{}:\\", char::from(o[0])));
        }
        let lecteur = format!("{lettre}:{separateur}{reste}");
        proptest::prop_assert_eq!(racine_de_lecteur(Path::new(&lecteur)), Some(format!("{lettre}:\\")));
        for ailleurs in [format!("\\\\{reste}"), format!("//{reste}"), format!("\\\\?\\{lecteur}")] {
            proptest::prop_assert_eq!(racine_de_lecteur(Path::new(&ailleurs)), None);
        }
    }
}
