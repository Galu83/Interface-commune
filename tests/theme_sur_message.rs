//! C-127 : le thème de Windows est relu **quand Windows prévient d'un changement de réglage**
//! (`WM_SETTINGCHANGE`), plus à heure fixe. La fenêtre cachée d'une `Zone` (comme celle de
//! l'icône) est de premier niveau, pas « message-only » : elle reçoit les diffusions de Windows.
//! Elle passe le message à l'apparence, qui relit le thème et réveille les fenêtres qui le
//! suivent. Sans fenêtre qui écoute, l'ancienne relecture toutes les 2 s reste.
//!
//! Le message est envoyé à la seule fenêtre de l'essai (jamais diffusé aux autres programmes) ;
//! aucune fenêtre n'est montrée, aucune icône n'est donnée à Windows. Un seul essai dans ce
//! fichier : l'écoute et le dernier thème lu valent pour tout le programme.

#![cfg(windows)]
#![allow(unsafe_code, reason = "envoyer un message de Windows à la fenêtre de l'essai")]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use interface_commune::Rgb;
use interface_commune::apparence::{self, Apparence, RELECTURE};
use interface_commune::theme::ChoixWindows;
use interface_commune::zone::Zone;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_PARENT, GetAncestor, GetDesktopWindow, IsWindowVisible, SendMessageW, WM_SETTINGCHANGE,
};

/// Un contexte egui qui compte les images qu'on lui demande, et le délai de la dernière.
fn contexte() -> (
    egui::Context,
    Arc<AtomicU32>,
    Arc<std::sync::Mutex<Option<Duration>>>,
) {
    let ctx = egui::Context::default();
    let demandes = Arc::new(AtomicU32::new(0));
    let delai = Arc::new(std::sync::Mutex::new(None));
    let (d2, l2) = (demandes.clone(), delai.clone());
    ctx.set_request_repaint_callback(move |info| {
        d2.fetch_add(1, Ordering::AcqRel);
        if let Ok(mut l) = l2.lock() {
            *l = Some(info.delay);
        }
    });
    (ctx, demandes, delai)
}

/// `WM_SETTINGCHANGE` « ImmersiveColorSet » (clair ou sombre, accent), envoyé à `fenetre`
/// seule ; traité tout de suite par sa procédure (même fil).
fn changement_de_reglage(fenetre: isize) {
    let zone: Vec<u16> = "ImmersiveColorSet\0".encode_utf16().collect();
    // SAFETY: fenêtre de ce fil ; la chaîne vit pendant l'appel, qui est synchrone.
    unsafe {
        SendMessageW(
            HWND(fenetre as *mut core::ffi::c_void),
            WM_SETTINGCHANGE,
            Some(WPARAM(0)),
            Some(LPARAM(zone.as_ptr() as isize)),
        )
    };
}

/// La fenêtre cachée de la zone est de premier niveau (son parent est le bureau, pas la fenêtre
/// des « message-only ») et n'est pas montrée.
fn verifier_la_fenetre(zone: &Zone) {
    let h = HWND(zone.fenetre() as *mut core::ffi::c_void);
    // SAFETY: simples lectures sur une fenêtre de ce fil.
    let (parent, bureau, visible) = unsafe {
        (
            GetAncestor(h, GA_PARENT),
            GetDesktopWindow(),
            IsWindowVisible(h).as_bool(),
        )
    };
    assert_eq!(
        parent, bureau,
        "la fenêtre de la zone ne reçoit pas les diffusions"
    );
    assert!(!visible, "la fenêtre de la zone est montrée");
}

/// Attend qu'une image soit demandée, au plus 5 s.
fn attendre_le_reveil(demandes: &AtomicU32) {
    let debut = Instant::now();
    while demandes.load(Ordering::Acquire) == 0 {
        assert!(
            debut.elapsed() < Duration::from_secs(5),
            "la fenêtre qui suit le thème n'a pas été réveillée en 5 s"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn un_changement_de_reglage_fait_relire_le_theme() {
    let windows = apparence::choix_windows();
    let autre = ChoixWindows {
        accent: Some(Rgb(1, 2, 3)),
        sombre: !windows.sombre,
        ..windows.clone()
    };

    // 1. Personne n'écoute Windows : l'ancienne façon, une image demandée dans 2 s pour relire.
    assert!(!apparence::windows_ecoute());
    let (ctx, demandes, delai) = contexte();
    let mut sans_ecoute = Apparence::de(autre.clone(), None);
    assert!(!sans_ecoute.suivre(&ctx), "relu avant 2 s");
    assert_eq!(demandes.load(Ordering::Acquire), 1);
    assert_eq!(*delai.lock().expect("délai"), Some(RELECTURE));
    drop(sans_ecoute);

    // 2. La fenêtre cachée d'une zone écoute.
    let zone = Zone::creer("EssaiThemeSurMessage", "Essai").expect("zone");
    assert!(apparence::windows_ecoute());
    verifier_la_fenetre(&zone);

    // 3. Sans message : rien n'est relu, aucune image n'est demandée, même après le délai de
    //    l'ancienne relecture (2 s, attendues ici exprès : c'est l'absence qu'on vérifie).
    let (ctx, demandes, _) = contexte();
    let mut a = Apparence::de(autre.clone(), None);
    assert!(!a.suivre(&ctx));
    std::thread::sleep(RELECTURE + Duration::from_millis(200));
    assert!(!a.suivre(&ctx), "relu à heure fixe");
    assert_eq!(a.choix, autre);
    assert_eq!(
        demandes.load(Ordering::Acquire),
        0,
        "une image demandée sans changement"
    );

    // 4. Windows prévient : le thème est relu (le premier message compte toujours, rien n'ayant
    //    encore été lu), la fenêtre qui le suit est réveillée, et l'image suivante l'applique.
    changement_de_reglage(zone.fenetre());
    attendre_le_reveil(&demandes);
    assert!(a.suivre(&ctx), "le thème n'a pas été relu après le message");
    assert_eq!(a.choix, windows);
    assert_eq!(a.palette.sombre, windows.sombre);
    assert_eq!(ctx.global_style().visuals.dark_mode, windows.sombre);
    assert!(!a.suivre(&ctx), "relu deux fois pour un seul changement");

    // 5. Un autre changement de réglage, sans changement du thème : rien n'est relu par les
    //    fenêtres, aucune n'est réveillée (le thème est lu une fois, par la fenêtre qui écoute).
    a.choix = autre.clone();
    let avant = demandes.load(Ordering::Acquire);
    changement_de_reglage(zone.fenetre());
    assert!(!a.suivre(&ctx), "relu sans changement du thème");
    assert_eq!(a.choix, autre);
    assert_eq!(demandes.load(Ordering::Acquire), avant);

    // 6. La zone fermée, plus personne n'écoute : l'ancienne façon revient.
    drop(zone);
    assert!(!apparence::windows_ecoute());
}
