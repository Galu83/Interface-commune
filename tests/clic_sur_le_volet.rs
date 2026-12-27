//! C-146, sur la vraie fenêtre du volet (voilée) : ce que le clic sur l'icône et la surveillance
//! de la mise en place lisent de Windows. Les essais sans fenêtre n'y mettent qu'une poignée
//! absente ou inventée : une lecture inversée, ou une surveillance que la logique n'appelle plus,
//! leur échappait (A14-2).
//!
//! - le volet montré : un second clic le ferme ; une demande en double est notée, il reste ;
//! - le volet montré, puis vu réduit : le clic le remontre au lieu de le « fermer » sans effet ;
//! - la fenêtre vue réduite en pleine mise en place : la logique d'eframe, seule appelée,
//!   la débloque, et le volet finit de s'ouvrir ;
//! - le volet vu réduit, et le réveil immédiat sans effet (comme sans opacité, A14-1) : la demande
//!   seule le rouvre.
//!
//! « Vue réduite » : le style `WS_MINIMIZE`, posé seul, comme le relevé chez un utilisateur (la
//! fenêtre réduite, à sa place sur l'écran). Un seul essai dans ce fichier : winit n'accepte
//! qu'une boucle de fenêtres par programme.

#![cfg(windows)]
#![allow(
    unsafe_code,
    reason = "le style de la fenêtre se change par Windows, comme il l'a fait chez un utilisateur"
)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use interface_commune::fenetres::{Aiguillage, Liens, Ouvert, envoyer_le_clic};
use interface_commune::systeme;
use interface_commune::theme::Surface;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{GWL_STYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_MINIMIZE};

mod fenetre_voilee;
#[path = "clic_sur_le_volet/sourde.rs"]
mod sourde;

use fenetre_voilee::Montage;

const VOLET: Ouvert = Ouvert::Surface(Surface::Volet);

fn poignee(h: isize) -> HWND {
    HWND(h as *mut core::ffi::c_void)
}

/// Pose le style « réduite », seul : la fenêtre reste où elle est.
fn reduire(h: isize) {
    // SAFETY: lecture puis écriture du style d'une fenêtre de ce programme.
    unsafe {
        let style = GetWindowLongPtrW(poignee(h), GWL_STYLE);
        SetWindowLongPtrW(poignee(h), GWL_STYLE, style | WS_MINIMIZE.0 as isize);
    }
    assert!(systeme::vue_reduite(h), "la marque « réduite » n'est pas posée");
}

/// Donne à la fenêtre une taille qui n'est pas la sienne : la mise en place demande une image de
/// plus.
fn derouter(h: isize) {
    let r = systeme::rect_fenetre(h);
    assert!(r.is_some(), "la fenêtre du volet n'est plus là");
    let r = r.unwrap_or_default();
    systeme::poser(h, [r[0], r[1], 90, 70]);
}

/// Un clic gauche sur l'icône, par le chemin public de la bibliothèque ; la demande partie, la
/// fenêtre prête est réveillée, comme le fait l'icône.
fn clic(m: &Montage) -> Aiguillage {
    let a = clic_sans_reveil(m);
    if a == Aiguillage::Envoye {
        systeme::reveiller(m.fenetre);
    }
    a
}

/// Le même, sans ce réveil.
fn clic_sans_reveil(m: &Montage) -> Aiguillage {
    let ecran = systeme::ecran_autour(0, 0).map(|(e, _)| e);
    assert!(ecran.is_some(), "aucun écran");
    let e = ecran.unwrap_or_default();
    let icone = [e[2] - 80, e[3] - 40, e[2] - 56, e[3] - 16];
    envoyer_le_clic(&m.liens, &m.demandes, Surface::Volet, icone, None, Instant::now())
}

/// Le clic ouvre le volet, jusqu'au bout de son animation.
fn ouvrir(m: &Montage) {
    if let Ok(mut v) = m.vues.lock() {
        v.clear();
    }
    assert_eq!(clic(m), Aiguillage::Envoye);
    m.attendre("le volet ouvert jusqu'au bout", || {
        m.vues.lock().is_ok_and(|v| v.iter().any(|i| i.finie))
    });
    assert_eq!(m.liens.ouvert(), VOLET);
}

/// Un clic sur le volet montré le ferme ; puis plus que l'anti-rebond passe.
fn fermer(m: &Montage) {
    assert_eq!(
        clic(m),
        Aiguillage::Rien,
        "le volet montré ne se ferme pas au clic"
    );
    m.attendre("le volet fermé", || m.liens.ouvert() == Ouvert::Rien);
    std::thread::sleep(Duration::from_millis(500));
}

/// Attend le volet remontré, visible et plus réduit, puis le ferme d'un clic.
fn remontre_puis_ferme(m: &Montage) {
    m.attendre("le volet remontré", || {
        let (visible, _) = systeme::visible_et_style(m.fenetre);
        visible && !systeme::vue_reduite(m.fenetre) && m.liens.ouvert() == VOLET
    });
    std::thread::sleep(Duration::from_millis(500));
    fermer(m);
}

#[test]
fn le_clic_lit_la_vraie_fenetre() {
    let a_reduire = Arc::new(AtomicBool::new(false));
    let arme = a_reduire.clone();
    let a_rendre_sourde = Arc::new(AtomicBool::new(false));
    let sourde = a_rendre_sourde.clone();
    // Appelé à chaque image, sur le fil de la fenêtre, avant que la mise en place avance.
    let m = Montage::lancer(move |liens: &Liens| {
        if liens.ouvert() == VOLET && arme.swap(false, Ordering::AcqRel) {
            let h = liens.surface_prete.load(Ordering::Acquire);
            derouter(h);
            reduire(h);
        }
        if sourde.swap(false, Ordering::AcqRel) {
            sourde::rendre_sourde(liens.surface_prete.load(Ordering::Acquire));
        }
    });

    // Montré : une demande en double est notée, il reste ; un second clic le ferme.
    ouvrir(&m);
    m.cliquer(Surface::Volet);
    m.attendre("la demande en double notée", || {
        m.lignes("le volet est déjà montré") == 1
    });
    assert_eq!(m.liens.ouvert(), VOLET);
    assert_eq!(m.lignes("rouvert"), 0, "{:#?}", m.tout_le_journal());
    fermer(&m);

    // Montré, puis vu réduit : plus aucune image. Le clic le remontre ; le suivant le ferme.
    m.ouvrir(Surface::Volet);
    reduire(m.fenetre);
    assert_eq!(clic(&m), Aiguillage::Envoye, "« fermé » à l'aveugle");
    remontre_puis_ferme(&m);

    // Vu réduit en pleine mise en place : débloqué, il finit de s'ouvrir sans autre clic.
    a_reduire.store(true, Ordering::Release);
    ouvrir(&m);
    assert!(!a_reduire.load(Ordering::Acquire), "jamais réduit");
    m.attendre("le déblocage noté", || {
        m.lignes("vu réduit en pleine mise en place") == 1
    });
    assert_eq!(m.lignes("abandonnée"), 0, "{:#?}", m.tout_le_journal());
    m.fermer();

    // Vu réduit, et sourd à tout réveil : la demande seule le rouvre, et le journal le dit.
    a_rendre_sourde.store(true, Ordering::Release);
    m.ouvrir(Surface::Volet);
    assert!(!a_rendre_sourde.load(Ordering::Acquire), "jamais rendue sourde");
    reduire(m.fenetre);
    systeme::reveiller(m.fenetre);
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        systeme::vue_reduite(m.fenetre),
        "pas sourde : le réveil l'a remontrée"
    );
    assert_eq!(m.lignes("rouvert"), 0, "{:#?}", m.tout_le_journal());
    assert_eq!(clic_sans_reveil(&m), Aiguillage::Envoye);
    m.attendre("le volet rouvert par la demande", || m.lignes(": rouvert") == 1);
    remontre_puis_ferme(&m);

    let _ = m.finir();
    assert!(sourde::retiree(), "procédure de l'essai pas retirée");
}
